#![cfg_attr(windows, windows_subsystem = "windows")]
#[cfg(windows)]
mod gui;
#[cfg(windows)]
fn main() {
    if std::env::args_os().nth(1).is_some_and(|v| v == "--basic") {
        basic();
    } else if let Err(error) = gui::run() {
        let message = format!(
            "Desktop startup failed. Check OpenGL 2.0 support.\n{error}\n\n\
             Open a copied Notepad tab in basic mode?"
        );
        let choice = rfd::MessageDialog::new()
            .set_title("NoteGhost startup failed")
            .set_buttons(rfd::MessageButtons::YesNo)
            .set_description(message)
            .show();
        if choice == rfd::MessageDialogResult::Yes {
            basic();
        } else {
            std::process::exit(1);
        }
    }
}

#[cfg(windows)]
fn basic() {
    use noteghost::evidence;
    let Some(input) = rfd::FileDialog::new()
        .set_title("Choose a copied Notepad tab")
        .add_filter("TabState", &["bin"])
        .pick_file()
    else {
        return;
    };
    let Some(folder) = rfd::FileDialog::new()
        .set_title("Choose a separate destination for the evidence bundle")
        .pick_folder()
    else {
        return;
    };
    let now = chrono::Utc::now();
    let name = now.format("NoteGhost-%Y%m%d-%H%M%S-%f");
    let dest = folder.join(name.to_string());
    let result = evidence::inspect_tab(&input, &dest).and_then(|_| evidence::verify(&dest));
    let message = match result {
        Ok(n) => format!(
            "Verified {n} files. Check run.tsv for partial recovery.\n{}",
            dest.display()
        ),
        Err(e) => format!("Could not complete export. {e}"),
    };
    rfd::MessageDialog::new()
        .set_title("NoteGhost basic mode")
        .set_description(message)
        .show();
}
#[cfg(not(windows))]
fn main() {
    println!("NoteGhost requires Windows. Run cargo test to test the recovery engine.")
}
