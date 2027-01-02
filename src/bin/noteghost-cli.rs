use noteghost::evidence;
use std::{path::Path, process::ExitCode};
const HELP: &str = "NoteGhost CLI — read-only artifact analysis\nUsage:\n  noteghost-cli tab <copied-tab.bin> <new-output-directory>\n  noteghost-cli batch <copied-tab-folder> <new-output-directory>\n  noteghost-cli image <raw-ntfs-image> <new-output-directory> [--phrase <4-128 chars>]\n  noteghost-cli verify <evidence-directory>\n  noteghost-cli --version\n\nUse authorized copies. No live-volume access. The CLI saves evidence only to a new directory.\n";
fn main() -> ExitCode {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let result = match args.as_slice() {
        [] => {
            print!("{HELP}");
            return ExitCode::SUCCESS;
        }
        [v] if v == "--help" || v == "-h" => {
            print!("{HELP}");
            return ExitCode::SUCCESS;
        }
        [v] if v == "--version" => {
            println!("NoteGhost {}", env!("CARGO_PKG_VERSION"));
            return ExitCode::SUCCESS;
        }
        [cmd, input, dest] if cmd == "batch" => {
            evidence::batch(Path::new(input), Path::new(dest))
        }
        [cmd, input, dest] if cmd == "tab" => {
            evidence::inspect_tab(Path::new(input), Path::new(dest))
        }
        [cmd, input, dest] if cmd == "image" => {
            evidence::inspect_image(Path::new(input), Path::new(dest), "")
        }
        [cmd, input, dest, flag, key] if cmd == "image" && flag == "--phrase" => {
            evidence::inspect_image(Path::new(input), Path::new(dest), key)
        }
        [cmd, dir] if cmd == "verify" => evidence::verify(Path::new(dir))
            .map(|n| println!("Verified {n} files; unsigned integrity manifest.")),
        _ => {
            eprintln!("{HELP}");
            return ExitCode::from(2);
        }
    };
    match result {
        Ok(()) => {
            if args.first().is_some_and(|s| s != "verify" && s != "batch") {
                println!("Evidence bundle created; verify with noteghost-cli verify <directory>.");
            }
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("Error: {e}");
            ExitCode::FAILURE
        }
    }
}
