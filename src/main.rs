#![cfg_attr(windows, windows_subsystem = "windows")]
#[cfg(windows)]
mod gui;
#[cfg(windows)]
fn main() -> eframe::Result<()> {
    gui::run().map_err(|error| {
        let message = format!(
            "Could not start the NoteGhost desktop interface.\n\n{error}\n\n\
             Check OpenGL 2.0 support or use NoteGhost-CLI.exe --help for offline analysis."
        );
        rfd::MessageDialog::new()
            .set_title("NoteGhost startup failed")
            .set_level(rfd::MessageLevel::Error)
            .set_description(message)
            .show();
        error
    })
}
#[cfg(not(windows))]
fn main() {
    println!("NoteGhost requires Windows. Run cargo test to test the recovery engine.")
}
