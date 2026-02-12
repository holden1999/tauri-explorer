use crate::config::Config;
use crate::fs::FileInfo;
use crate::fs::scanner;
use crate::fs::watcher::FileWatcher;
use crate::ui::file_list::FileList;
use crate::ui::preview::PreviewPane;
use crate::ui::theme::setup_dark_theme;
use crate::ui::toolbar::Toolbar;
use egui::{CentralPanel, SidePanel, TopBottomPanel};
use std::path::PathBuf;
use std::sync::Arc;
use tokio::runtime::Runtime;

pub struct FastFileApp {
    rt: Arc<Runtime>,
    config: Config,
    toolbar: Toolbar,
    file_list: FileList,
    preview_pane: PreviewPane,
    watcher: FileWatcher,
    current_path: PathBuf,
    needs_refresh: bool,
}

impl FastFileApp {
    pub fn new(_cc: &eframe::CreationContext<'_>, rt: Arc<Runtime>) -> Self {
        let config = Config::load();
        let current_path = config
            .last_directory
            .clone()
            .filter(|p| p.exists())
            .unwrap_or_else(|| std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")));
        
        let mut toolbar = Toolbar::new();
        toolbar.update_path(current_path.clone());
        
        let mut app = Self {
            rt,
            config,
            toolbar,
            file_list: FileList::new(),
            preview_pane: PreviewPane::new(350.0),
            watcher: FileWatcher::new().expect("Failed to create file watcher"),
            current_path: current_path.clone(),
            needs_refresh: true,
        };
        
        let initial_path = app.current_path.clone();
        app.refresh_directory(None);
        app
    }
    
    fn refresh_directory(&mut self, old_path: Option<&PathBuf>) {
        let new_path = self.current_path.clone();
        
        // Verify the new path exists
        if !new_path.exists() {
            eprintln!("Directory does not exist: {:?}", new_path);
            // Navigate back to home or previous valid directory
            self.current_path = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("/"));
            self.toolbar.update_path(self.current_path.clone());
            return;
        }
        
        // Update watcher - unwatch old path, watch new path
        if let Some(old) = old_path {
            let _ = self.watcher.unwatch(old);
        }
        if let Err(e) = self.watcher.watch(&new_path) {
            eprintln!("Failed to watch directory {:?}: {}", new_path, e);
        }
        
        // Load files asynchronously
        self.rt.spawn(async move {
            match scanner::scan_directory(&new_path).await {
                Ok(_files) => {
                    // In a real app, we'd use a channel to send files back
                    // For now, we'll handle this in update()
                }
                Err(e) => {
                    eprintln!("Failed to scan directory: {}", e);
                }
            }
        });
        
        // For immediate feedback, load synchronously in the next frame
        self.needs_refresh = true;
    }
    
    fn load_files_sync(&mut self) {
        match std::fs::read_dir(&self.current_path) {
            Ok(entries) => {
                let mut files: Vec<FileInfo> = entries
                    .filter_map(|e| e.ok())
                    .filter_map(|entry| {
                        let metadata = entry.metadata().ok()?;
                        let name = entry.file_name().to_string_lossy().to_string();
                        let is_hidden = name.starts_with('.');
                        let path = entry.path();
                        
                        let file_type = if metadata.is_dir() {
                            crate::fs::FileType::Directory
                        } else if metadata.is_symlink() {
                            crate::fs::FileType::Symlink
                        } else {
                            crate::fs::FileType::File
                        };
                        
                        Some(FileInfo {
                            path,
                            name,
                            file_type,
                            size: metadata.len(),
                            modified: metadata.modified().ok(),
                            is_hidden,
                        })
                    })
                    .collect();
                
                // Sort directories first
                files.sort_by(|a, b| {
                    match (&a.file_type, &b.file_type) {
                        (crate::fs::FileType::Directory, crate::fs::FileType::File) => std::cmp::Ordering::Less,
                        (crate::fs::FileType::File, crate::fs::FileType::Directory) => std::cmp::Ordering::Greater,
                        _ => a.name.to_lowercase().cmp(&b.name.to_lowercase()),
                    }
                });
                
                self.file_list.update_files(files);
            }
            Err(e) => {
                eprintln!("Failed to read directory: {}", e);
            }
        }
    }
}

impl eframe::App for FastFileApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        setup_dark_theme(ctx);
        
        // Check for file system changes
        if self.watcher.try_recv().is_some() {
            self.needs_refresh = true;
        }
        
        // Initial load or refresh
        if self.needs_refresh {
            self.load_files_sync();
            self.needs_refresh = false;
        }
        
        let mut navigate_to: Option<PathBuf> = None;
        let mut go_up = false;
        
        // Toolbar
        TopBottomPanel::top("toolbar").show(ctx, |ui| {
            self.toolbar.show(ui, &mut navigate_to, &mut go_up);
        });
        
        let mut selected_file: Option<PathBuf> = None;
        let mut open_file: Option<PathBuf> = None;
        
        // Preview panel
        SidePanel::right("preview")
            .resizable(true)
            .default_width(self.config.preview_pane_width)
            .width_range(200.0..=600.0)
            .show(ctx, |ui| {
                let selected = self.file_list.get_selected_file();
                self.preview_pane.show(ui, selected.map(|f| &f.path));
            });
        
        // File list
        CentralPanel::default().show(ctx, |ui| {
            self.file_list.show(ui, self.config.show_hidden_files, &mut selected_file, &mut open_file);
        });
        
        // Handle selection change
        if let Some(path) = selected_file {
            if let Some((idx, _)) = self.file_list.files.iter().enumerate().find(|(_, f)| f.path == path) {
                self.file_list.set_selected_index(idx);
            }
        }
        
        // Handle navigation
        if go_up {
            if let Some(parent) = self.current_path.parent() {
                navigate_to = Some(parent.to_path_buf());
            }
        }
        
        if let Some(path) = navigate_to {
            let old_path = self.current_path.clone();
            self.current_path = path;
            self.toolbar.update_path(self.current_path.clone());
            self.config.last_directory = Some(self.current_path.clone());
            let _ = self.config.save();
            self.refresh_directory(Some(&old_path));
        }
        
        // Handle file open
        if let Some(path) = open_file {
            if let Some(file) = self.file_list.files.iter().find(|f| f.path == path) {
                match file.file_type {
                    crate::fs::FileType::Directory => {
                        let old_path = self.current_path.clone();
                        self.current_path = path;
                        self.toolbar.update_path(self.current_path.clone());
                        self.config.last_directory = Some(self.current_path.clone());
                        let _ = self.config.save();
                        self.refresh_directory(Some(&old_path));
                    }
                    _ => {
                        let _ = crate::fs::operations::open_file(&path);
                    }
                }
            }
        }
    }
    
    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        let _ = self.config.save();
    }
}