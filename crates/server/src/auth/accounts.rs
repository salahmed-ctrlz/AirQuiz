//! First-run accounts and the rules for new ones.

use airquiz_core::Millis;
use airquiz_core::protocol::{Issue, IssueCode, ServerMode, User, UserRole};
use airquiz_store::Store;

use super::Passwords;
use crate::error::{Failure, Result};
use crate::ids;

/// The one account of a teacher's own computer.
pub(crate) const LOCAL_USERNAME: &str = "teacher";
/// Where the generated password is left for the teacher to read.
pub(crate) const PASSWORD_FILE: &str = "teacher-password.txt";

const PASSWORD_LENGTH: std::ops::RangeInclusive<usize> = 8..=128;

/// Creates what a first start needs. Returns the hash of the setup token when a
/// hosted server has no account yet.
pub(crate) async fn bootstrap(
    store: &Store,
    passwords: &Passwords,
    mode: ServerMode,
    now: Millis,
) -> Result<Option<[u8; 32]>> {
    match mode {
        ServerMode::Local => {
            create_local_owner(store, passwords, now).await?;
            Ok(None)
        }
        ServerMode::Hosted => {
            if store.read(|db| db.has_users()).await? {
                return Ok(None);
            }
            let token = ids::new_token();
            tracing::warn!("Create the first account with this setup token: {token}");
            Ok(Some(ids::token_hash(&token)))
        }
    }
}

async fn create_local_owner(store: &Store, passwords: &Passwords, now: Millis) -> Result<()> {
    if store.read(|db| db.user_by_name(LOCAL_USERNAME)).await?.is_some() {
        return Ok(());
    }
    let password = readable_password();
    let hash = passwords.hash(password.clone()).await?;
    let user = new_user(LOCAL_USERNAME, "Teacher", UserRole::Admin, now);
    store.write(move |db| db.insert_user(&user, &hash)).await?;
    let path = store.data_dir().join(PASSWORD_FILE);
    write_private(&path, &password).map_err(Failure::internal)?;
    tracing::info!(file = %path.display(), "wrote the password for signing in from other devices");
    Ok(())
}

/// No characters that are easy to confuse when copied from a screen.
fn readable_password() -> String {
    const ALPHABET: &[u8] = b"abcdefghjkmnpqrstuvwxyz23456789";
    let mut bytes = [0u8; 10];
    rand::Rng::fill_bytes(&mut rand::rng(), &mut bytes);
    bytes.iter().map(|b| ALPHABET[usize::from(*b) % ALPHABET.len()] as char).collect()
}

fn write_private(path: &std::path::Path, content: &str) -> std::io::Result<()> {
    let mut options = std::fs::OpenOptions::new();
    options.write(true).create(true).truncate(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    std::io::Write::write_all(&mut options.open(path)?, format!("{content}\n").as_bytes())
}

pub(crate) fn new_user(username: &str, display_name: &str, role: UserRole, now: Millis) -> User {
    User {
        id: ids::new_id(),
        username: username.to_owned(),
        display_name: display_name.to_owned(),
        role,
        disabled: false,
        created_at: now,
    }
}

fn issue(path: &str, code: IssueCode) -> Issue {
    Issue { path: path.to_owned(), code }
}

pub(crate) fn check_password_rule(password: &str) -> Result<()> {
    match password.chars().count() {
        length if length < *PASSWORD_LENGTH.start() => {
            Err(Failure::invalid(vec![issue("password", IssueCode::TooFew)]))
        }
        length if length > *PASSWORD_LENGTH.end() => {
            Err(Failure::invalid(vec![issue("password", IssueCode::TooLong)]))
        }
        _ => Ok(()),
    }
}

pub(crate) fn check_account(username: &str, display_name: &str) -> Result<()> {
    let mut issues = Vec::new();
    let allowed = |c: char| c.is_ascii_alphanumeric() || "._-".contains(c);
    if !(3..=32).contains(&username.len()) || !username.chars().all(allowed) {
        issues.push(issue("username", IssueCode::OutOfRange));
    }
    match display_name.trim().chars().count() {
        0 => issues.push(issue("display_name", IssueCode::Required)),
        81.. => issues.push(issue("display_name", IssueCode::TooLong)),
        _ => {}
    }
    if issues.is_empty() { Ok(()) } else { Err(Failure::invalid(issues)) }
}
