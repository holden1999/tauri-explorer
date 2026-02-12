use bytesize::ByteSize;
use egui::{Color32, RichText, ScrollArea, TextStyle, Ui, Vec2};
use std::path::PathBuf;

pub struct PreviewPane {
    width: f32,
    current_content: Option<PreviewContent>,
}

#[derive(Clone)]
enum PreviewContent {
    Text { content: String, is_truncated: bool },
    Image(egui::TextureHandle),
    Binary { size: u64, preview: String },
    Error(String),
    Loading,
}

impl PreviewPane {
    pub fn new(width: f32) -> Self {
        Self {
            width,
            current_content: None,
        }
    }

    pub fn set_width(&mut self, width: f32) {
        self.width = width;
    }

    pub fn set_loading(&mut self) {
        self.current_content = Some(PreviewContent::Loading);
    }

    pub fn update_preview(&mut self, path: &PathBuf, ctx: &egui::Context) {
        self.current_content = Some(PreviewContent::Loading);

        // Load preview asynchronously
        let path = path.clone();
        let ctx = ctx.clone();

        std::thread::spawn(move || {
            let _content = Self::load_preview(&path, &ctx);
            // This would need proper async handling in a real app
            // For now, we'll update in the next frame
        });
    }

    fn load_preview(path: &PathBuf, _ctx: &egui::Context) -> PreviewContent {
        match std::fs::metadata(path) {
            Ok(metadata) => {
                if metadata.is_dir() {
                    PreviewContent::Text {
                        content: format!("Directory: {}", path.display()),
                        is_truncated: false,
                    }
                } else if metadata.len() > 10 * 1024 * 1024 {
                    // Files larger than 10MB
                    PreviewContent::Text {
                        content: format!(
                            "File too large to preview\nSize: {}",
                            ByteSize::b(metadata.len())
                        ),
                        is_truncated: false,
                    }
                } else {
                    Self::load_file_content(path, metadata.len())
                }
            }
            Err(e) => PreviewContent::Error(e.to_string()),
        }
    }

    fn load_file_content(path: &PathBuf, size: u64) -> PreviewContent {
        let ext = path
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("")
            .to_lowercase();

        match ext.as_str() {
            "txt" | "md" | "rs" | "js" | "py" | "toml" | "json" | "yaml" | "yml" | "html"
            | "css" | "c" | "cpp" | "h" | "hpp" | "go" | "java" | "ts" | "tsx" | "jsx" => {
                match std::fs::read_to_string(path) {
                    Ok(content) => {
                        let max_len = 10000;
                        let (display_content, truncated) = if content.len() > max_len {
                            (
                                format!("{}...\n\n[Preview truncated]", &content[..max_len]),
                                true,
                            )
                        } else {
                            (content, false)
                        };
                        PreviewContent::Text {
                            content: display_content,
                            is_truncated: truncated,
                        }
                    }
                    Err(e) => PreviewContent::Error(format!("Failed to read: {}", e)),
                }
            }
            "png" | "jpg" | "jpeg" | "gif" | "bmp" | "webp" => PreviewContent::Text {
                content: format!("Image: {} ({})", path.display(), ByteSize::b(size)),
                is_truncated: false,
            },
            _ => {
                // Binary file - show hex dump
                match std::fs::read(path) {
                    Ok(bytes) => {
                        let hex = Self::format_hex_dump(&bytes[..bytes.len().min(256)]);
                        PreviewContent::Binary { size, preview: hex }
                    }
                    Err(e) => PreviewContent::Error(format!("Failed to read: {}", e)),
                }
            }
        }
    }

    fn format_hex_dump(bytes: &[u8]) -> String {
        let mut result = String::new();
        for (i, chunk) in bytes.chunks(16).enumerate() {
            result.push_str(&format!("{:04x}  ", i * 16));

            for byte in chunk {
                result.push_str(&format!("{:02x} ", byte));
            }

            for _ in chunk.len()..16 {
                result.push_str("   ");
            }

            result.push_str(" |");
            for byte in chunk {
                let c = if byte.is_ascii_graphic() || *byte == b' ' {
                    *byte as char
                } else {
                    '.'
                };
                result.push(c);
            }
            result.push('|');
            result.push('\n');
        }
        result
    }

    pub fn show(&mut self, ui: &mut Ui, path: Option<&PathBuf>) {
        // Update content if path changed
        if let Some(path) = path {
            // In a real app, we'd compare paths and debounce
            // For simplicity, load synchronously here
            self.current_content = Some(Self::load_preview(path, ui.ctx()));
        }

        ui.allocate_exact_size(Vec2::new(self.width, 0.0), egui::Sense::hover());

        ui.vertical(|ui| {
            ui.set_width(self.width);
            ui.set_min_height(ui.available_height());

            match &self.current_content {
                Some(PreviewContent::Loading) => {
                    ui.centered_and_justified(|ui| {
                        ui.label(RichText::new("Loading...").weak());
                    });
                }
                Some(PreviewContent::Text {
                    content,
                    is_truncated,
                }) => {
                    ScrollArea::vertical()
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            ui.add(
                                egui::TextEdit::multiline(&mut content.as_str())
                                    .font(TextStyle::Monospace)
                                    .desired_width(f32::INFINITY)
                                    .desired_rows(10)
                                    .interactive(false),
                            );
                            if *is_truncated {
                                ui.label(RichText::new("[Content truncated]").weak().small());
                            }
                        });
                }
                Some(PreviewContent::Image(_texture)) => {
                    // Would show image here
                    ui.centered_and_justified(|ui| {
                        ui.label("Image preview");
                    });
                }
                Some(PreviewContent::Binary { size, preview }) => {
                    ui.label(RichText::new(format!("Binary file ({})", ByteSize::b(*size))).weak());
                    ui.separator();
                    ScrollArea::vertical()
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            ui.add(
                                egui::TextEdit::multiline(&mut preview.as_str())
                                    .font(TextStyle::Monospace)
                                    .text_color(Color32::from_rgb(150, 150, 150))
                                    .desired_width(f32::INFINITY)
                                    .interactive(false),
                            );
                        });
                }
                Some(PreviewContent::Error(msg)) => {
                    ui.centered_and_justified(|ui| {
                        ui.colored_label(Color32::from_rgb(255, 100, 100), msg);
                    });
                }
                None => {
                    ui.centered_and_justified(|ui| {
                        ui.label(RichText::new("Select a file to preview").weak());
                    });
                }
            }
        });
    }
}
