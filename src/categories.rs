use std::path::Path;

pub fn get_category(filename: &str) -> &'static str {
    let extension = Path::new(filename)
        .extension()
        .and_then(|ext| ext.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();

    match extension.as_str() {
        "jpg" | "jpeg" | "png" | "gif" | "webp" | "bmp" | "svg" | "ico" | "heic" | "tiff" => {
            "Images"
        }

        "pdf" | "doc" | "docx" | "xls" | "xlsx" | "ppt" | "pptx" | "txt" | "odt" | "rtf"
        | "csv" => "Documents",

        "mp4" | "mkv" | "avi" | "mov" | "wmv" | "flv" | "webm" | "m4v" => "Videos",

        "mp3" | "wav" | "flac" | "aac" | "ogg" | "m4a" | "wma" => "Audio",

        "zip" | "rar" | "7z" | "tar" | "gz" | "bz2" | "xz" => "Archives",

        "rs" | "js" | "ts" | "jsx" | "tsx" | "html" | "css" | "json" | "py" | "java" | "c"
        | "cpp" | "php" | "go" | "sql" => "Code",

        "exe" | "msi" | "bat" | "cmd" | "msix" => "Executables",

        "iso" | "img" | "vhd" | "vmdk" => "DiskImages",

        "apk" | "aab" | "xapk" => "Android",

        "epub" | "mobi" | "azw" | "azw3" | "fb2" => "Books",

        "ttf" | "otf" | "woff" | "woff2" => "Fonts",

        "torrent" => "Torrents",

        _ => "Others",
    }
}
