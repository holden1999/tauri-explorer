use std::path::PathBuf;
use std::time::SystemTime;

pub mod scanner;
pub mod watcher;
pub mod operations;

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum FileType {
    Directory,
    File,
    Symlink,
}

#[derive(Debug, Clone)]
pub struct FileInfo {
    pub path: PathBuf,
    pub name: String,
    pub file_type: FileType,
    pub size: u64,
    pub modified: Option<SystemTime>,
    pub is_hidden: bool,
}

impl FileInfo {
    pub fn icon(&self) -> &'static str {
        match self.file_type {
            FileType::Directory => "📁",
            FileType::Symlink => "🔗",
            FileType::File => Self::file_icon(&self.name),
        }
    }

    fn file_icon(name: &str) -> &'static str {
        let ext = name.rsplit('.').next().unwrap_or("").to_lowercase();
        match ext.as_str() {
            "rs" => "🦀",
            "js" | "ts" | "jsx" | "tsx" => "📜",
            "py" => "🐍",
            "go" => "🐹",
            "java" => "☕",
            "cpp" | "c" | "h" | "hpp" => "⚙️",
            "html" | "htm" => "🌐",
            "css" => "🎨",
            "md" | "txt" | "log" => "📝",
            "json" | "xml" | "yaml" | "yml" | "toml" => "⚙️",
            "jpg" | "jpeg" | "png" | "gif" | "bmp" | "svg" | "webp" => "🖼️",
            "mp3" | "wav" | "flac" | "aac" | "ogg" => "🎵",
            "mp4" | "avi" | "mkv" | "mov" | "wmv" => "🎬",
            "pdf" => "📄",
            "zip" | "tar" | "gz" | "bz2" | "7z" | "rar" => "📦",
            "exe" | "dll" | "msi" => "⚙️",
            _ => "📄",
        }
    }

    pub fn is_hidden_file(&self) -> bool {
        self.name.starts_with('.')
    }
}
