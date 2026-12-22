#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod artwork;
mod audio;
mod spectrum;

fn main() {
    if let Err(error) = app::run() {
        eprintln!("Luma failed to start: {error}");
        std::process::exit(1);
    }
}
