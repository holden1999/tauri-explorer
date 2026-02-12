use crate::fs::FileInfo;
use egui::{Align, Color32, Layout, RichText, ScrollArea, Sense, Ui, Vec2};
use std::path::PathBuf;

pub struct FileList {
    pub files: Vec<FileInfo>,
    pub selected_index: Option<usize>,
    pub scroll_to_selection: bool,
    row_height: f32,
}

impl FileList {
    pub fn new() -> Self {
        Self {
            files: Vec::new(),
            selected_index: None,
            scroll_to_selection: false,
            row_height: 24.0,
        }
    }

    pub fn update_files(&mut self, files: Vec<FileInfo>) {
        self.files = files;
        self.selected_index = None;
    }

    pub fn show(
        &mut self,
        ui: &mut Ui,
        show_hidden: bool,
        on_select: &mut Option<PathBuf>,
        on_open: &mut Option<PathBuf>,
    ) {
        // Get filtered indices first
        let filtered_indices: Vec<usize> = self
            .files
            .iter()
            .enumerate()
            .filter(|(_, f)| show_hidden || !f.is_hidden)
            .map(|(idx, _)| idx)
            .collect();

        let total_rows = filtered_indices.len();

        if total_rows == 0 {
            ui.centered_and_justified(|ui| {
                ui.label(RichText::new("Empty folder").weak().size(16.0));
            });
            return;
        }

        // Handle keyboard navigation first (before mutable borrows)
        self.handle_keyboard(ui.ctx(), &filtered_indices, on_select, on_open);

        ScrollArea::vertical()
            .auto_shrink([false, false])
            .show_rows(ui, self.row_height, total_rows, |ui, row_range| {
                for row in row_range {
                    if let Some(&idx) = filtered_indices.get(row) {
                        if let Some(file) = self.files.get(idx) {
                            let is_selected = self.selected_index == Some(idx);
                            self.show_file_row(ui, idx, file, is_selected, on_select, on_open);
                        }
                    }
                }
            });

        // Scroll to selected item
        if self.scroll_to_selection {
            if let Some(selected) = self.selected_index {
                if let Some(pos) = filtered_indices.iter().position(|&idx| idx == selected) {
                    let offset = pos as f32 * self.row_height;
                    ui.scroll_to_rect(
                        egui::Rect::from_min_size(
                            egui::pos2(0.0, offset),
                            Vec2::new(ui.available_width(), self.row_height),
                        ),
                        Some(Align::Center),
                    );
                }
                self.scroll_to_selection = false;
            }
        }
    }

    fn show_file_row(
        &self,
        ui: &mut Ui,
        _index: usize,
        file: &FileInfo,
        is_selected: bool,
        on_select: &mut Option<PathBuf>,
        on_open: &mut Option<PathBuf>,
    ) {
        let (rect, response) = ui.allocate_exact_size(
            Vec2::new(ui.available_width(), self.row_height),
            Sense::click(),
        );

        // Background
        if is_selected {
            ui.painter()
                .rect_filled(rect, 0.0, ui.visuals().selection.bg_fill);
        } else if response.hovered() {
            ui.painter()
                .rect_filled(rect, 0.0, ui.visuals().widgets.hovered.bg_fill);
        }

        // Content
        let mut child_ui = ui.new_child(
            egui::UiBuilder::new()
                .max_rect(rect)
                .layout(Layout::left_to_right(Align::Center)),
        );
        child_ui.spacing_mut().item_spacing.x = 8.0;

        // Icon
        child_ui.label(RichText::new(file.icon()).size(16.0));

        // Name
        let name_color = if file.is_hidden {
            Color32::from_rgb(150, 150, 150)
        } else {
            ui.visuals().text_color()
        };
        child_ui.label(RichText::new(&file.name).color(name_color));

        // Click handling - we need to communicate back to the caller
        if response.clicked() {
            *on_select = Some(file.path.clone());
        }

        if response.double_clicked() {
            *on_open = Some(file.path.clone());
        }

        // Right click for context menu
        response.context_menu(|ui| {
            if ui.button("Open").clicked() {
                *on_open = Some(file.path.clone());
                ui.close();
            }
            if ui.button("Copy path").clicked() {
                ui.ctx().copy_text(file.path.to_string_lossy().to_string());
                ui.close();
            }
        });
    }

    fn handle_keyboard(
        &mut self,
        ctx: &egui::Context,
        filtered_indices: &[usize],
        on_select: &mut Option<PathBuf>,
        on_open: &mut Option<PathBuf>,
    ) {
        if let Some(current_idx) = self.selected_index {
            let current_pos = filtered_indices.iter().position(|&idx| idx == current_idx);

            let mut new_pos = current_pos;

            if ctx.input(|i| i.key_pressed(egui::Key::ArrowUp)) {
                new_pos = current_pos.and_then(|p| p.checked_sub(1));
                self.scroll_to_selection = true;
            } else if ctx.input(|i| i.key_pressed(egui::Key::ArrowDown)) {
                new_pos =
                    current_pos.map(|p| (p + 1).min(filtered_indices.len().saturating_sub(1)));
                self.scroll_to_selection = true;
            } else if ctx.input(|i| i.key_pressed(egui::Key::Enter)) {
                if let Some(&idx) = current_pos.and_then(|p| filtered_indices.get(p)) {
                    if let Some(file) = self.files.get(idx) {
                        *on_open = Some(file.path.clone());
                    }
                }
            }

            if let Some(pos) = new_pos {
                if new_pos != current_pos {
                    if let Some(&idx) = filtered_indices.get(pos) {
                        if let Some(file) = self.files.get(idx) {
                            self.selected_index = Some(idx);
                            *on_select = Some(file.path.clone());
                        }
                    }
                }
            }
        } else if !filtered_indices.is_empty() && ctx.input(|i| i.key_pressed(egui::Key::ArrowDown))
        {
            // Select first item if nothing selected
            if let Some(&idx) = filtered_indices.first() {
                if let Some(file) = self.files.get(idx) {
                    self.selected_index = Some(idx);
                    *on_select = Some(file.path.clone());
                    self.scroll_to_selection = true;
                }
            }
        }
    }

    pub fn get_selected_file(&self) -> Option<&FileInfo> {
        self.selected_index.and_then(|idx| self.files.get(idx))
    }

    pub fn set_selected_index(&mut self, index: usize) {
        self.selected_index = Some(index);
    }
}
