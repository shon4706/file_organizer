use clap::Parser;
use std::path::PathBuf;

#[derive(Parser, Debug)]
#[command(
    name = "file-organizer",
    version,
    about = "Organize files safely by category."
)]
pub struct Cli {
    /// Directory to organize or restore
    pub directory: PathBuf,

    /// Preview changes without moving files
    #[arg(short = 'n', long = "dry-run", conflicts_with = "undo")]
    pub dry_run: bool,

    /// Restore previously organized files
    #[arg(long, conflicts_with = "dry_run")]
    pub undo: bool,
}
