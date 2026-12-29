use file_organizer::categories::get_category;
use file_organizer::organizer::organize_directory;
use std::fs;
use tempfile::tempdir;

#[test]
fn categorizes_files_correctly() {
    assert_eq!(get_category("image.png"), "Images");
    assert_eq!(get_category("document.pdf"), "Documents");
    assert_eq!(get_category("main.rs"), "Code");
    assert_eq!(get_category("unknown.xyz"), "Others");
}

#[test]
fn dry_run_does_not_move_files() {
    let directory = tempdir().unwrap();

    let file = directory.path().join("image.png");
    fs::write(&file, "test content").unwrap();

    let report = organize_directory(directory.path(), true).unwrap();

    assert_eq!(report.processed, 1);
    assert_eq!(report.skipped, 0);

    assert!(file.exists());
    assert!(!directory.path().join("Images/image.png").exists());
}

#[test]
fn organizes_files_successfully() {
    let directory = tempdir().unwrap();

    let file = directory.path().join("document.pdf");
    fs::write(&file, "test content").unwrap();

    let report = organize_directory(directory.path(), false).unwrap();

    assert_eq!(report.processed, 1);
    assert_eq!(report.skipped, 0);

    assert!(!file.exists());
    assert!(directory.path().join("Documents/document.pdf").exists());
}

#[test]
fn skips_existing_destination() {
    let directory = tempdir().unwrap();

    let source = directory.path().join("image.png");
    let destination_directory = directory.path().join("Images");

    fs::create_dir_all(&destination_directory).unwrap();

    fs::write(&source, "original").unwrap();
    fs::write(destination_directory.join("image.png"), "existing").unwrap();

    let report = organize_directory(directory.path(), false).unwrap();

    assert_eq!(report.processed, 0);
    assert_eq!(report.skipped, 1);

    assert!(source.exists());

    let content = fs::read_to_string(destination_directory.join("image.png")).unwrap();
    assert_eq!(content, "existing");
}

#[test]
fn restores_organized_files() {
    let directory = tempdir().unwrap();

    let original = directory.path().join("image.png");
    fs::write(&original, "test content").unwrap();

    organize_directory(directory.path(), false).unwrap();

    let organized = directory.path().join("Images/image.png");

    assert!(organized.exists());
    assert!(!original.exists());

    let report = file_organizer::organizer::undo_organization(directory.path()).unwrap();

    assert_eq!(report.restored, 1);
    assert_eq!(report.skipped, 0);

    assert!(original.exists());
    assert!(!organized.exists());
}
