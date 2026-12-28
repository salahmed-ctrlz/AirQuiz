//! AirQuiz for teachers: starts the server and shows it in one window.

// No console window behind the app on Windows.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    airquiz_desktop::run(airquiz_server::start);
}
