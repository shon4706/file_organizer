use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::{
    fs,
    path::{Path, PathBuf},
};

use crate::categories::get_category;

const HISTORY_FILE: &str = ".file-organizer-history.json";

#[derive(Debug, Default)]
pub struct OrganizeReport {
    pub processed: usize,
    pub skipped: usize,
}

#[derive(Debug, Default)]
pub struct UndoReport {
    pub restored: usize,
    pub skipped: usize,
}

#[derive(Debug, Serialize, Deserialize)]
struct MoveRecord {
    filename: String,
    category: String,
}

#[derive(Debug, Default, Serialize, Deserialize)]
struct History {
    moves: Vec<MoveRecord>,
}

fn history_path(directory: &Path) -> PathBuf {
    directory.join(HISTORY_FILE)
}

fn load_history(directory: &Path) -> Result<History> {
    let path = history_path(directory);

    if !path.exists() {
        return Ok(History::default());
    }

    let content = fs::read_to_string(&path).context("Failed to read organization history")?;

    serde_json::from_str(&content).context("Invalid organization history file")
}

fn save_history(directory: &Path, history: &History) -> Result<()> {
    let path = history_path(directory);

    let content = serde_json::to_string_pretty(history).context("Failed to serialize history")?;

    fs::write(path, content).context("Failed to save organization history")?;

    Ok(())
}

pub fn organize_directory(directory: &Path, dry_run: bool) -> Result<OrganizeReport> {
    anyhow::ensure!(
        directory.is_dir(),
        "The specified path is not a directory: {}",
        directory.display()
    );

    let mut report = OrganizeReport::default();
    let mut history = load_history(directory)?;

    for entry in fs::read_dir(directory)? {
        let entry = entry?;
        let source = entry.path();

        if !source.is_file() {
            continue;
        }

        let filename = source
            .file_name()
            .context("Unable to retrieve filename")?
            .to_string_lossy()
            .into_owned();

        // Never organize the history file itself.
        if filename == HISTORY_FILE {
            continue;
        }

        let category = get_category(&filename);
        let destination_directory = directory.join(category);
        let destination = destination_directory.join(&filename);

        if destination.exists() {
            println!("[SKIPPED] {filename} - Destination already exists");
            report.skipped += 1;
            continue;
        }

        if dry_run {
            println!("[PREVIEW] {filename} -> {category}/");
            report.processed += 1;
            continue;
        }

        fs::create_dir_all(&destination_directory)
            .with_context(|| format!("Failed to create directory: {category}"))?;

        fs::rename(&source, &destination)
            .with_context(|| format!("Failed to move file: {filename}"))?;

        history.moves.push(MoveRecord {
            filename: filename.clone(),
            category: category.to_string(),
        });

        // Persist each successful movement.
        save_history(directory, &history)?;

        println!("[MOVED] {filename} -> {category}/");
        report.processed += 1;
    }

    Ok(report)
}

pub fn undo_organization(directory: &Path) -> Result<UndoReport> {
    anyhow::ensure!(
        directory.is_dir(),
        "The specified path is not a directory: {}",
        directory.display()
    );

    let mut history = load_history(directory)?;

    anyhow::ensure!(
        !history.moves.is_empty(),
        "No organization history found to restore."
    );

    let mut report = UndoReport::default();

    while let Some(record) = history.moves.last() {
        let original = directory.join(&record.filename);
        let organized = directory.join(&record.category).join(&record.filename);

        // Avoid overwriting files in the original location.
        if original.exists() {
            println!(
                "[SKIPPED] {} - Original file already exists",
                record.filename
            );

            report.skipped += 1;
            break;
        }

        // The organized file no longer exists.
        if !organized.exists() {
            println!("[SKIPPED] {} - Organized file not found", record.filename);

            history.moves.pop();
            save_history(directory, &history)?;
            report.skipped += 1;
            continue;
        }

        fs::rename(&organized, &original)
            .with_context(|| format!("Failed to restore: {}", record.filename))?;

        println!("[RESTORED] {}", record.filename);

        history.moves.pop();
        save_history(directory, &history)?;

        report.restored += 1;
    }

    Ok(report)
}
