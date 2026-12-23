use clap::Parser;
use noteghost::*;
use std::path::PathBuf;
#[cfg(windows)]
mod gui;
#[derive(Parser)]
#[command(
    version,
    about = "NoteGhost | Read Windows 11 Notepad TabState buffers offline"
)]
struct Args {
    /// A .bin file or TabState directory
    input: Option<PathBuf>,
    /// Use the current Windows profile
    #[arg(long, conflicts_with = "input")]
    scan: bool,
    /// Export UTF-8 notes into a directory without overwriting files
    #[arg(short, long)]
    out: Option<PathBuf>,
    /// Print recovered text to stdout
    #[arg(long)]
    text: bool,
}
fn run() -> Result<(), String> {
    let args = Args::parse();
    #[cfg(windows)]
    if args.input.is_none() && !args.scan && !args.text && args.out.is_none() {
        return gui::run();
    }
    let path = match args.input {
        Some(p) => p,
        None => folder()?,
    };
    let files = list(&path)?;
    if let Some(d) = &args.out {
        std::fs::create_dir_all(d).map_err(|e| e.to_string())?
    }
    let mut failed = false;
    for p in files {
        let result = (|| -> Result<(), String> {
            let e = load(&p)?;
            eprintln!("{}  {}", e.hash, p.display());
            let n = e.note?;
            eprintln!(
                "  {:?} | {} edits | {} UTF-8 bytes",
                n.original,
                n.edits,
                n.text.len()
            );
            if let Some(w) = &n.warning {
                eprintln!("  PARTIAL: {w}");
                failed = true
            }
            if args.text {
                print!("{}", n.text)
            }
            if let Some(d) = &args.out {
                let suffix = if n.warning.is_some() {
                    "partial.txt"
                } else {
                    "txt"
                };
                let name = format!(
                    "{}-{}.{}",
                    p.file_stem().unwrap_or_default().to_string_lossy(),
                    &e.hash[..12],
                    suffix
                );
                export(&d.join(name), &n)?
            }
            Ok(())
        })();
        if let Err(e) = result {
            eprintln!("{}: {e}", p.display());
            failed = true
        }
    }
    if failed {
        Err("Some items were partial, skipped or failed".into())
    } else {
        Ok(())
    }
}
fn main() {
    if let Err(e) = run() {
        eprintln!("{e}");
        std::process::exit(1)
    }
}
