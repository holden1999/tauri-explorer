use super::FileInfo;
use std::path::Path;
use tokio::task;

pub async fn scan_directory(path: &Path) -> anyhow::Result<Vec<FileInfo>> {
    let path = path.to_path_buf();
    
    task::spawn_blocking(move || {
        let mut entries = Vec::new();
        
        let dir = std::fs::read_dir(&path)?;
        
        for entry in dir {
            let entry = entry?;
            let metadata = entry.metadata()?;
            let name = entry.file_name().to_string_lossy().to_string();
            let is_hidden = name.starts_with('.');
            let path = entry.path();
            
            let file_type = if metadata.is_dir() {
                super::FileType::Directory
            } else if metadata.is_symlink() {
                super::FileType::Symlink
            } else {
                super::FileType::File
            };
            
            let info = FileInfo {
                path,
                name,
                file_type,
                size: metadata.len(),
                modified: metadata.modified().ok(),
                is_hidden,
            };
            
            entries.push(info);
        }
        
        // Sort: directories first, then files, both alphabetically
        entries.sort_by(|a, b| {
            match (&a.file_type, &b.file_type) {
                (super::FileType::Directory, super::FileType::File) => std::cmp::Ordering::Less,
                (super::FileType::File, super::FileType::Directory) => std::cmp::Ordering::Greater,
                _ => a.name.to_lowercase().cmp(&b.name.to_lowercase()),
            }
        });
        
        Ok(entries)
    })
    .await
    .map_err(|e| anyhow::anyhow!("Task join error: {:?}", e))?
}