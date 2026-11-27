use std::time::{SystemTime, UNIX_EPOCH};

pub fn to_secs(time: SystemTime) -> Option<u64> {
    time.duration_since(UNIX_EPOCH).ok().map(|d| d.as_secs())
}

/// Clé de type de fichier ; le libellé français est produit par le frontend.
pub fn kind_of(name: &str, is_dir: bool) -> String {
    if is_dir {
        return "folder".to_string();
    }
    let ext = name
        .rsplit_once('.')
        .map(|(_, e)| e.to_lowercase())
        .unwrap_or_default();
    let kind = match ext.as_str() {
        "rs" => "rust",
        "md" | "markdown" => "markdown",
        "txt" | "log" => "text",
        "pdf" => "pdf",
        "png" | "jpg" | "jpeg" | "gif" | "webp" | "svg" | "bmp" => "image",
        "mp4" | "mkv" | "avi" | "mov" | "webm" => "video",
        "mp3" | "flac" | "wav" | "ogg" | "m4a" => "audio",
        "zip" | "7z" | "tar" | "gz" | "xz" | "rar" => "archive",
        "ts" | "tsx" | "js" | "jsx" | "py" | "c" | "cpp" | "h" | "json" | "toml" | "html"
        | "css" | "sh" | "yml" | "yaml" => "code",
        _ => "file",
    };
    kind.to_string()
}
