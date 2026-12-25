#![cfg_attr(windows, windows_subsystem = "windows")]
#[cfg(windows)]
mod gui;
#[cfg(windows)]
fn main() -> eframe::Result<()> {
    gui::run()
}
#[cfg(not(windows))]
fn main() {
    println!("NoteGhost requires Windows. Run cargo test to test the recovery engine.")
}
