
# File Organizer

A lightweight command-line application written in Rust that automatically organizes files into categorized directories.

## Features

- Automatic file classification by extension.
- Dry-run mode to preview changes safely.
- Undo functionality to restore organized files.
- Persistent JSON operation history.
- Protection against existing destination files.
- Modular architecture.
- Automated integration tests.

## Requirements

- Rust
- Cargo

## Installation

Clone the repository:

```bash
git clone https://github.com/YOUR_USERNAME/file-organizer.git
cd file-organizer
```

Build the project:

```bash
cargo build --release
```

## Usage

### Preview changes

```bash
cargo run -- "C:\Users\YourName\Downloads" --dry-run
```

### Organize files

```bash
cargo run -- "C:\Users\YourName\Downloads"
```

### Restore previous changes

```bash
cargo run -- "C:\Users\YourName\Downloads" --undo
```

### Display help

```bash
cargo run -- --help
```

## Supported Categories

| Category | Examples |
|---|---|
| Images | JPG, PNG, SVG, WEBP |
| Documents | PDF, DOCX, XLSX, TXT |
| Videos | MP4, MKV, AVI |
| Audio | MP3, WAV, FLAC |
| Archives | ZIP, RAR, 7Z |
| Code | RS, JS, PY, HTML, CSS |
| Executables | EXE, MSI, BAT |
| Books | EPUB, MOBI, AZW |
| Android | APK, AAB |
| Others | Unrecognized extensions |

## Development

Format the code:

```bash
cargo fmt
```

Run tests:

```bash
cargo test
```

Run Clippy:

```bash
cargo clippy --all-targets --all-features -- -D warnings
```

## Safety

- Use dry-run before organizing important directories.
- Existing destination files are not overwritten intentionally.
- Undo relies on the operation history file.
- The history file must be preserved to restore previous operations.
- Undo is not a backup or file recovery system.

## License

This project is licensed under the MIT License.
