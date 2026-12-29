//! Where quizzes and results are kept.

use std::env;
use std::path::{Path, PathBuf};

/// Also the folder that switches a copy of AirQuiz to portable mode.
const FOLDER: &str = "AirQuizData";

/// `AirQuizData` next to the program if it is already there, else one in the
/// user's own application data. The folder may be one from v1: the two versions
/// use different file names, so v1's data stays as it is.
pub(crate) fn data_dir() -> Option<PathBuf> {
    choose(program_dir().as_deref(), dirs::data_local_dir())
}

fn choose(program: Option<&Path>, per_user: Option<PathBuf>) -> Option<PathBuf> {
    program
        .map(|dir| dir.join(FOLDER))
        .filter(|portable| portable.is_dir())
        .or_else(|| per_user.map(|dir| dir.join(FOLDER)))
}

/// The folder a person would call "next to the program".
fn program_dir() -> Option<PathBuf> {
    // An AppImage runs from a temporary mount; this is the file itself.
    if let Some(appimage) = env::var_os("APPIMAGE") {
        return Path::new(&appimage).parent().map(Path::to_owned);
    }
    let exe = env::current_exe().ok()?;
    // Inside a macOS bundle, look beside the `.app`, not within it.
    let bundle = exe.ancestors().find(|p| p.extension().is_some_and(|e| e == "app"));
    bundle.unwrap_or(&exe).parent().map(Path::to_owned)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch(name: &str) -> PathBuf {
        let dir = env::temp_dir().join(format!("airquiz-paths-{name}-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("temporary folder");
        dir
    }

    #[test]
    fn portable_only_when_the_folder_is_already_there() {
        let program = scratch("portable");
        let user = PathBuf::from("user");
        assert_eq!(choose(Some(&program), Some(user.clone())), Some(user.join(FOLDER)));
        std::fs::create_dir_all(program.join(FOLDER)).expect("folder");
        assert_eq!(choose(Some(&program), Some(user)), Some(program.join(FOLDER)));
        std::fs::remove_dir_all(program).expect("clean up");
    }
}
