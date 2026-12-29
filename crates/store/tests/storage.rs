//! The guarantees the server relies on: durable ordered writes, sequence rules,
//! isolation between teachers, and backups that cannot damage live data.

use std::collections::BTreeMap;
use std::time::{Duration, SystemTime};

use airquiz_core::protocol::{User, UserRole};
use airquiz_core::{
    Answer, Grade, ParticipantStatus, Quiz, Session, SessionSettings, SessionStatus, Verdict,
};
use airquiz_store::{Error, ParticipantRecord, ResponseRecord, RestoreError, SessionRecord, Store};

fn open() -> (tempfile::TempDir, Store) {
    let folder = tempfile::tempdir().unwrap();
    let store = Store::open(folder.path()).unwrap();
    (folder, store)
}

fn user(id: &str) -> User {
    User {
        id: id.into(),
        username: id.into(),
        display_name: id.into(),
        role: UserRole::Teacher,
        disabled: false,
        created_at: 1,
    }
}

fn quiz(id: &str, updated_at: i64) -> Quiz {
    Quiz {
        id: id.into(),
        title: "Capitals".into(),
        description: String::new(),
        tags: Vec::new(),
        questions: Vec::new(),
        created_at: 1,
        updated_at,
    }
}

fn session(id: &str, code: &str) -> Session {
    Session {
        id: id.into(),
        quiz_id: None,
        title: "Exam".into(),
        code: code.into(),
        status: SessionStatus::Running,
        settings: SessionSettings::default(),
        question_count: 1,
        created_at: 1,
        started_at: None,
        ends_at: None,
        ended_at: None,
        paused_remaining_ms: None,
        released: false,
        live: None,
    }
}

fn participant(id: &str) -> ParticipantRecord {
    ParticipantRecord {
        id: id.into(),
        session_id: "s".into(),
        identity: id.into(),
        name: id.into(),
        fields: BTreeMap::new(),
        status: ParticipantStatus::Working,
        auto_submitted: false,
        extra_minutes: 0,
        focus_losses: 0,
        away_ms: 0,
        joined_at: 1,
        submitted_at: None,
        max_points: 2.0,
        plan: None,
    }
}

fn response(value: bool, seq: u32) -> ResponseRecord {
    ResponseRecord {
        participant_id: "p".into(),
        question_id: "q".into(),
        answer: Some(Answer::Bool { value }),
        seq,
        grade: Grade { verdict: Verdict::Correct, points: 2.0, max_points: 2.0 },
        manual: false,
        comment: String::new(),
        answered_at: 5,
        elapsed_ms: 0,
    }
}

async fn seed_session(store: &Store) {
    store
        .write(|db| {
            db.insert_user(&user("alice"), "hash")?;
            db.insert_session(&SessionRecord {
                owner_id: "alice".into(),
                session: session("s", "123456"),
                questions: Vec::new(),
            })?;
            db.save_participant(&participant("p"))
        })
        .await
        .unwrap();
}

fn stored(store: &Store) -> ResponseRecord {
    store.read_blocking(|db| db.responses("s")).unwrap().remove(0)
}

#[tokio::test]
async fn queued_writes_all_commit_in_order_and_survive_reopening() {
    let (folder, store) = open();
    seed_session(&store).await;
    let pending: Vec<_> =
        (1..=500).map(|seq| store.submit(move |db| db.save_answer(&response(seq % 2 == 0, seq)))).collect();
    for write in pending {
        write.await.unwrap();
    }
    drop(store);
    let reopened = Store::open(folder.path()).unwrap();
    assert_eq!(stored(&reopened).seq, 500);
    assert_eq!(stored(&reopened).answer, Some(Answer::Bool { value: true }));
}

#[tokio::test]
async fn a_failing_write_does_not_undo_its_neighbours() {
    let (_folder, store) = open();
    let first = store.submit(|db| db.insert_user(&user("alice"), "hash"));
    let clash = store.submit(|db| {
        db.insert_user(&user("bob"), "hash")?;
        db.insert_user(&user("alice"), "hash")
    });
    let last = store.submit(|db| db.insert_user(&user("carol"), "hash"));
    first.await.unwrap();
    assert!(matches!(clash.await, Err(Error::Conflict)));
    last.await.unwrap();
    let names: Vec<_> =
        store.read_blocking(|db| db.users()).unwrap().into_iter().map(|user| user.id).collect();
    assert_eq!(names, ["alice", "carol"]);
}

#[tokio::test]
async fn older_answers_and_repeats_of_marked_answers_are_ignored() {
    let (_folder, store) = open();
    seed_session(&store).await;
    store.write(|db| db.save_answer(&response(true, 4))).await.unwrap();
    store.write(|db| db.save_answer(&response(false, 3))).await.unwrap();
    assert_eq!(stored(&store).answer, Some(Answer::Bool { value: true }));

    let mut marked = response(true, 4);
    marked.manual = true;
    marked.grade.points = 1.0;
    store.write(move |db| db.save_grade(&marked)).await.unwrap();
    store.write(|db| db.save_answer(&response(true, 4))).await.unwrap();
    assert!(stored(&store).manual);

    store.write(|db| db.save_answer(&response(false, 5))).await.unwrap();
    assert!(!stored(&store).manual);

    store.write(|db| db.reset_sequences("p")).await.unwrap();
    store.write(|db| db.save_answer(&response(true, 1))).await.unwrap();
    assert_eq!(stored(&store).seq, 1);
}

#[tokio::test]
async fn teachers_only_reach_their_own_quizzes_and_stale_saves_conflict() {
    let (_folder, store) = open();
    store
        .write(|db| {
            db.insert_user(&user("alice"), "hash")?;
            db.insert_user(&user("bob"), "hash")?;
            db.insert_quiz("alice", &quiz("one", 10))
        })
        .await
        .unwrap();
    assert!(store.read_blocking(|db| db.quiz("bob", "one")).unwrap().is_none());
    let stolen = store.write(|db| db.update_quiz("bob", &quiz("one", 11), 10)).await;
    assert!(matches!(stolen, Err(Error::NotFound)));
    let removed = store.write(|db| db.delete_quiz("bob", "one")).await;
    assert!(matches!(removed, Err(Error::NotFound)));

    store.write(|db| db.update_quiz("alice", &quiz("one", 11), 10)).await.unwrap();
    let stale = store.write(|db| db.update_quiz("alice", &quiz("one", 12), 10)).await;
    assert!(matches!(stale, Err(Error::Conflict)));
}

#[tokio::test]
async fn session_list_figures_skip_removed_participants() {
    let (_folder, store) = open();
    seed_session(&store).await;
    store
        .write(|db| {
            db.save_answer(&response(true, 1))?;
            let mut gone = participant("gone");
            gone.status = ParticipantStatus::Removed;
            db.save_participant(&gone)?;
            db.save_participant(&participant("idle"))
        })
        .await
        .unwrap();
    let summaries = store.read_blocking(|db| db.session_summaries("alice")).unwrap();
    assert_eq!(summaries[0].participants, 2);
    assert_eq!(summaries[0].average_percent, Some(50.0));
}

#[tokio::test]
async fn only_old_unreferenced_images_are_removed() {
    let (_folder, store) = open();
    let used = store.media().save(b"used", "png").unwrap();
    let unused = store.media().save(b"unused", "png").unwrap();
    let mut document = quiz("one", 1);
    document.description = used.clone();
    store
        .write(move |db| {
            db.insert_user(&user("alice"), "hash")?;
            db.insert_quiz("alice", &document)
        })
        .await
        .unwrap();

    assert_eq!(store.remove_unused_media(SystemTime::now()).unwrap(), 0);
    let later = SystemTime::now() + Duration::from_secs(8 * 24 * 60 * 60);
    assert_eq!(store.remove_unused_media(later).unwrap(), 1);
    assert!(store.media().exists(&used));
    assert!(!store.media().exists(&unused));
}

#[test]
fn media_ids_cannot_escape_the_media_folder() {
    let hash = "a".repeat(64);
    assert!(airquiz_store::is_media_id(&format!("{hash}.webp")));
    for bad in ["../airquiz-v2.db", "a.png", &format!("{hash}.exe"), &format!("../{hash}.png")] {
        assert!(!airquiz_store::is_media_id(bad), "{bad}");
    }
}

#[tokio::test]
async fn a_backup_restores_data_and_images() {
    let (_folder, store) = open();
    let image = store.media().save(b"picture", "png").unwrap();
    seed_session(&store).await;
    let zip = store.data_dir().join("backup.zip");
    store.backup(&zip).unwrap();

    let (_other, target) = open();
    target.write(|db| db.insert_user(&user("temporary"), "hash")).await.unwrap();
    target.restore(&zip).unwrap();
    assert!(target.media().exists(&image));
    let users = target.read_blocking(|db| db.users()).unwrap();
    assert_eq!(users.len(), 1);
    assert_eq!(users[0].id, "alice");
    // The live database keeps working after being replaced.
    target.write(|db| db.delete_session("s")).await.unwrap();
}

#[tokio::test]
async fn a_bad_backup_leaves_the_data_alone() {
    let (_folder, store) = open();
    seed_session(&store).await;
    let junk = store.data_dir().join("junk.zip");
    std::fs::write(&junk, b"not a zip").unwrap();
    assert!(matches!(store.restore(&junk), Err(RestoreError::NotABackup)));
    assert_eq!(store.read_blocking(|db| db.users()).unwrap().len(), 1);
}
