use std::path::PathBuf;

pub fn open_file(path: &PathBuf) -> anyhow::Result<()> {
    #[cfg(target_os = "windows")]
    {
        std::process::Command::new("cmd")
            .args(["/C", "start", "", path.to_str().unwrap_or("")])
            .spawn()?;
    }
    #[cfg(target_os = "macos")]
    {
        std::process::Command::new("open")
            .arg(path)
            .spawn()?;
    }
    #[cfg(target_os = "linux")]
    {
        std::process::Command::new("xdg-open")
            .arg(path)
            .spawn()?;
    }
    Ok(())
}

pub fn open_in_terminal(path: &PathBuf) -> anyhow::Result<()> {
    #[cfg(target_os = "windows")]
    {
        std::process::Command::new("cmd")
            .current_dir(path)
            .args(["/K"])
            .spawn()?;
    }
    #[cfg(target_os = "macos")]
    {
        std::process::Command::new("open")
            .args(["-a", "Terminal", path.to_str().unwrap_or(".")])
            .spawn()?;
    }
    #[cfg(target_os = "linux")]
    {
        // Try common terminals
        for term in ["gnome-terminal", "konsole", "xfce4-terminal", "xterm"] {
            if std::process::Command::new(term)
                .current_dir(path)
                .spawn()
                .is_ok()
            {
                break;
            }
        }
    }
    Ok(())
}

pub async fn copy_file(src: &PathBuf, dst: &PathBuf) -> anyhow::Result<()> {
    tokio::fs::copy(src, dst).await?;
    Ok(())
}

pub async fn move_file(src: &PathBuf, dst: &PathBuf) -> anyhow::Result<()> {
    tokio::fs::rename(src, dst).await?;
    Ok(())
}

pub async fn delete_file(path: &PathBuf) -> anyhow::Result<()> {
    let metadata = tokio::fs::metadata(path).await?;
    if metadata.is_dir() {
        tokio::fs::remove_dir_all(path).await?;
    } else {
        tokio::fs::remove_file(path).await?;
    }
    Ok(())
}