use egui::{RichText, Ui};
use std::path::PathBuf;

pub struct Toolbar {
    pub current_path: PathBuf,
}

impl Toolbar {
    pub fn new() -> Self {
        Self {
            current_path: std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")),
        }
    }

    pub fn show(&mut self, ui: &mut Ui, navigate_to: &mut Option<PathBuf>, go_up: &mut bool) {
        ui.horizontal(|ui| {
            // Navigation buttons
            ui.style_mut().spacing.item_spacing.x = 4.0;

            if ui.button("⬆️").clicked() {
                *go_up = true;
            }

            ui.separator();

            // Path display with clickable breadcrumbs
            self.show_path_bar(ui, navigate_to);
        });
    }

    fn show_path_bar(&mut self, ui: &mut Ui, navigate_to: &mut Option<PathBuf>) {
        let path = &self.current_path;

        ui.scope(|ui| {
            ui.visuals_mut().override_text_color = Some(egui::Color32::from_rgb(200, 200, 200));

            let components: Vec<_> = path.components().collect();
            for (i, component) in components.iter().enumerate() {
                let name = component.as_os_str().to_string_lossy();
                let is_last = i == components.len() - 1;

                let label = if name.is_empty() && i == 0 {
                    // Root on Unix
                    "/".to_string()
                } else {
                    name.to_string()
                };

                let response = ui.selectable_label(is_last, RichText::new(&label).monospace());

                if response.clicked() && !is_last {
                    let new_path: PathBuf = components[..=i].iter().collect();
                    *navigate_to = Some(new_path);
                }

                if !is_last {
                    ui.label(RichText::new("/").weak());
                }
            }
        });
    }

    pub fn update_path(&mut self, path: PathBuf) {
        self.current_path = path;
    }
}
