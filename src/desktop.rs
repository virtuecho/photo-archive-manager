use super::{
    PhotoArchiveApp, format_bytes,
    i18n::{self, text},
    stage_names,
};
use eframe::egui::{
    self, Align, Button, Color32, FontFamily, FontId, Frame, Layout, RichText, Stroke, Ui, vec2,
};

pub(super) const BLUE: Color32 = Color32::from_rgb(22, 95, 204);
const INK: Color32 = Color32::from_rgb(25, 38, 57);
const MUTED: Color32 = Color32::from_rgb(79, 96, 119);
const EDGE: Color32 = Color32::from_rgb(213, 222, 234);
const TINT: Color32 = Color32::from_rgb(233, 242, 255);

pub(super) fn configure(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    #[cfg(target_os = "macos")]
    let path = std::path::PathBuf::from("/System/Library/Fonts/SFNS.ttf");
    #[cfg(target_os = "windows")]
    let path = std::env::var_os("WINDIR")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| "C:\\Windows".into())
        .join("Fonts/segoeui.ttf");
    #[cfg(any(target_os = "macos", target_os = "windows"))]
    if let Ok(bytes) = std::fs::read(path) {
        let mut face = egui::FontData::from_owned(bytes);
        fonts.font_data.insert("System".into(), face.clone().into());
        fonts
            .families
            .entry(FontFamily::Proportional)
            .or_default()
            .insert(0, "System".into());
        face.tweak.coords.push(b"wght", 630.0);
        fonts.font_data.insert("Title".into(), face.into());
    }
    let heading = FontFamily::Name("Heading".into());
    let mut fallback = fonts.families[&FontFamily::Proportional].clone();
    if fonts.font_data.contains_key("Title") {
        fallback.insert(0, "Title".into());
    }
    fonts.families.insert(heading.clone(), fallback);
    ctx.set_fonts(fonts);
    ctx.set_theme(egui::Theme::Light);
    ctx.global_style_mut(|style| {
        use egui::TextStyle::*;
        style.text_styles.extend([
            (Heading, FontId::new(21.0, heading)),
            (Body, FontId::proportional(15.0)),
            (Button, FontId::proportional(14.5)),
            (Small, FontId::proportional(13.0)),
            (Monospace, FontId::monospace(14.0)),
        ]);
        style.spacing.item_spacing = vec2(9.0, 8.0);
        style.spacing.button_padding = vec2(12.0, 6.0);
        style.spacing.interact_size.y = 30.0;
        style.spacing.text_edit_width = 210.0;
        let v = &mut style.visuals;
        v.panel_fill = Color32::WHITE;
        v.window_fill = Color32::WHITE;
        v.weak_text_color = Some(MUTED);
        v.widgets.noninteractive.fg_stroke.color = INK;
        v.widgets.noninteractive.bg_stroke = Stroke::new(1.0, EDGE);
        v.widgets.noninteractive.bg_fill = Color32::from_rgb(245, 248, 252);
        v.selection.bg_fill = Color32::from_rgb(204, 226, 255);
        v.selection.stroke.color = BLUE;
        v.hyperlink_color = BLUE;
        for (state, fill, border) in [
            (
                &mut v.widgets.inactive,
                Color32::WHITE,
                Color32::from_rgb(189, 202, 220),
            ),
            (&mut v.widgets.hovered, TINT, BLUE),
            (
                &mut v.widgets.active,
                Color32::from_rgb(213, 230, 255),
                BLUE,
            ),
            (&mut v.widgets.open, TINT, BLUE),
        ] {
            state.corner_radius = 7.into();
            state.fg_stroke.color = INK;
            state.weak_bg_fill = fill;
            state.bg_stroke = Stroke::new(1.0, border);
            state.expansion = 0.0;
        }
    });
}

pub(super) fn primary(label: impl Into<String>) -> Button<'static> {
    Button::new(RichText::new(label).color(Color32::WHITE))
        .fill(BLUE)
        .stroke(Stroke::NONE)
}

impl PhotoArchiveApp {
    pub(super) fn desktop(&mut self, ui: &mut Ui) {
        let wide = ui.available_width() >= 1000.0;
        let ctx = ui.ctx().clone();
        if !ctx.egui_wants_keyboard_input()
            && !self.show_switch_prompt
            && !self.show_licenses
            && self.candidate_preview_paths.is_none()
            && !egui::Popup::is_any_open(&ctx)
        {
            use egui::Key::*;
            let keys = [Num1, Num2, Num3, Num4, Num5, Num6, Num7, Num8];
            if let Some(index) = ctx.input_mut(|input| {
                keys.iter()
                    .position(|&key| input.consume_key(egui::Modifiers::COMMAND, key))
            }) {
                self.request_stage(index);
            }
        }
        if wide {
            egui::Panel::left("workspace")
                .exact_size(226.0)
                .resizable(false)
                .frame(
                    Frame::new()
                        .fill(Color32::from_rgb(242, 246, 251))
                        .inner_margin(14),
                )
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        if let Some(icon) = &self.icon {
                            ui.image((icon.id(), vec2(48.0, 48.0)));
                        }
                        ui.label(
                            RichText::new(text("Photo Archive\nManager", "照片归档管理器"))
                                .heading()
                                .size(17.0),
                        );
                    });
                    ui.add_space(9.0);
                    ui.separator();
                    egui::ScrollArea::vertical().show(ui, |ui| self.navigation(ui, false));
                });
        }
        egui::Panel::top("toolbar")
            .resizable(false)
            .frame(
                Frame::new()
                    .inner_margin(egui::Margin::symmetric(20, 14))
                    .fill(Color32::WHITE),
            )
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    if !wide {
                        ui.menu_button(text("Stages", "阶段"), |ui| {
                            ui.set_width(205.0);
                            egui::ScrollArea::vertical()
                                .max_height(ctx.content_rect().height() - 80.0)
                                .show(ui, |ui| self.navigation(ui, true));
                        });
                    }
                    ui.heading(stage_names()[self.stage]);
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        let before = self.language;
                        ui.selectable_value(&mut self.language, i18n::Language::Chinese, "中文");
                        ui.selectable_value(&mut self.language, i18n::Language::English, "English");
                        if self.language != before {
                            i18n::set_current_language(self.language);
                            let _ = i18n::save_preference(self.language);
                        }
                        ui.separator();
                        ui.menu_button("Aa", |ui| {
                            ui.strong(text("Interface size", "界面大小"));
                            for percent in [90, 100, 110, 125, 150] {
                                let zoom = percent as f32 / 100.0;
                                if ui
                                    .selectable_label(
                                        (ctx.zoom_factor() - zoom).abs() < 0.01,
                                        format!("{percent}%"),
                                    )
                                    .clicked()
                                {
                                    ctx.set_zoom_factor(zoom);
                                    ui.close();
                                }
                            }
                        });
                    });
                });
            });
        egui::Panel::bottom("task-bar")
            .resizable(false)
            .frame(
                Frame::new()
                    .inner_margin(egui::Margin::symmetric(20, 12))
                    .fill(Color32::from_rgb(248, 250, 253)),
            )
            .show(ui, |ui| self.task_bar(ui));
        egui::CentralPanel::default()
            .frame(Frame::new().inner_margin(20).fill(Color32::WHITE))
            .show(ui, |ui| {
                self.drop_inputs(ui);
                egui::ScrollArea::vertical()
                    .id_salt((
                        "stage-content",
                        self.stage,
                        self.result_generation[self.stage],
                    ))
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.push_id((self.stage, self.result_generation[self.stage]), |ui| {
                            ui.add_enabled_ui(
                                self.active_stage().is_none_or(|task| task == self.stage),
                                |ui| match self.stage {
                                    0 => self.source_selection(ui),
                                    1 => self.routing_stage(ui),
                                    2 => self.copy_stage(ui),
                                    3 => self.verification_stage(ui),
                                    4 => self.metadata_stage(ui),
                                    5 => self.duplicates_stage(ui),
                                    6 => self.backup_stage(ui),
                                    7 => self.archive_stage(ui),
                                    _ => unreachable!(),
                                },
                            );
                        });
                        if self.show_handoff {
                            self.completion_actions(ui);
                        }
                    });
            });
    }

    fn navigation(&mut self, ui: &mut Ui, menu: bool) {
        ui.spacing_mut().item_spacing.y = 4.0;
        for (index, label) in stage_names().iter().enumerate() {
            let group = match index {
                0 => Some(text("ORGANIZE", "整理")),
                3 => Some(text("REVIEW", "检查")),
                6 => Some(text("PROTECT", "保存")),
                _ => None,
            };
            if let Some(title) = group {
                ui.add_space(if menu { 4.0 } else { 12.0 });
                ui.label(RichText::new(title).small().weak());
            }
            let selected = index == self.stage;
            let color = if selected { BLUE } else { INK };
            let slot = egui::IdSalt::new("number");
            let button = Button::selectable(
                selected,
                (
                    egui::Atom::custom(slot, vec2(21.0, 21.0)),
                    RichText::new(*label).color(color),
                    egui::Atom::grow(),
                ),
            )
            .min_size(vec2(ui.available_width(), if menu { 32.0 } else { 40.0 }));
            let row = button.atom_ui(ui);
            if let Some(rect) = row.rect(slot) {
                let active = self.active_stage() == Some(index);
                ui.painter().circle_filled(
                    rect.center(),
                    10.5,
                    if selected || active {
                        BLUE
                    } else {
                        Color32::from_rgb(222, 230, 241)
                    },
                );
                ui.painter().text(
                    rect.center(),
                    egui::Align2::CENTER_CENTER,
                    index + 1,
                    FontId::proportional(13.0),
                    if selected || active {
                        Color32::WHITE
                    } else {
                        MUTED
                    },
                );
            }
            if row
                .response
                .on_hover_text(format!(
                    "{} + {}",
                    if cfg!(target_os = "macos") {
                        "⌘"
                    } else {
                        "Ctrl"
                    },
                    index + 1
                ))
                .clicked()
            {
                self.request_stage(index);
                if menu {
                    ui.close();
                }
            }
        }
        ui.add_space(12.0);
        ui.separator();
        if ui.button(text("Licenses", "开源许可")).clicked() {
            self.show_licenses = true;
            if menu {
                ui.close();
            }
        }
    }

    fn task_bar(&mut self, ui: &mut Ui) {
        if let Some(control) = self.cancel_scan.as_ref().or(self.work_control.as_ref()) {
            let paused = control.is_paused_at_boundary();
            let stopping = control.is_cancelled();
            let state = if stopping {
                text("Stopping…", "正在停止…")
            } else if paused {
                text("Paused", "已暂停")
            } else if control.is_paused() {
                text("Pausing…", "正在暂停…")
            } else {
                text("Running", "处理中")
            };
            let task = stage_names()[self.active_stage().unwrap_or(self.stage)];
            ui.horizontal_wrapped(|ui| {
                if !paused && !stopping {
                    ui.spinner();
                }
                ui.strong(format!("{task} · {state}"));
                if self.scanning {
                    ui.label(crate::tr_format!(
                        "{} files · {}",
                        "{} 个文件 · {}",
                        self.scan_progress.files,
                        format_bytes(self.scan_progress.bytes)
                    ));
                } else if self.work_total > 0 {
                    ui.label(format!("{} / {}", self.work_completed, self.work_total));
                    if self.work_bytes > 0 {
                        ui.label(format_bytes(self.work_bytes));
                    }
                }
                if !stopping {
                    if ui
                        .button(if control.is_paused() {
                            text("Resume", "继续")
                        } else {
                            text("Pause", "暂停")
                        })
                        .clicked()
                    {
                        control.set_paused(!control.is_paused());
                    }
                    if ui.button(text("Cancel task", "取消任务")).clicked() {
                        control.cancel();
                    }
                }
            });
            if self.work_running && self.work_total > 0 {
                ui.add(
                    egui::ProgressBar::new(self.work_completed as f32 / self.work_total as f32)
                        .desired_height(6.0)
                        .fill(BLUE),
                );
            }
            return;
        }
        if !self.status.is_empty() {
            egui::ScrollArea::vertical()
                .id_salt(("status", self.stage))
                .max_height(68.0)
                .show(ui, |ui| {
                    ui.label(i18n::localize_dynamic(self.language, &self.status));
                });
        }
        ui.horizontal(|ui| {
            let caption = if self.show_handoff {
                i18n::localize_dynamic(self.language, &self.handoff_title)
            } else {
                crate::tr_format!("Stage {} of 8", "第 {} 步，共 8 步", self.stage + 1)
            };
            let right = Layout::right_to_left(Align::Center);
            ui.with_layout(right, |ui| {
                if self.stage < 7
                    && ui
                        .button(crate::tr_format!(
                            "Next: {} →",
                            "下一步：{} →",
                            stage_names()[self.stage + 1]
                        ))
                        .clicked()
                {
                    self.request_stage(self.stage + 1);
                }
                if self.stage > 0 && ui.button(text("← Back", "← 上一步")).clicked() {
                    self.request_stage(self.stage - 1);
                }
                ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                    let color = if self.show_handoff { BLUE } else { MUTED };
                    ui.add(egui::Label::new(RichText::new(&caption).color(color)).truncate())
                        .on_hover_text(caption);
                });
            });
        });
    }
}

impl PhotoArchiveApp {
    pub(super) fn choose_sources(&mut self, ui: &mut Ui) {
        if ui
            .add(primary(text("Add folders…", "添加文件夹…")))
            .clicked()
            && let Some(paths) = rfd::FileDialog::new().pick_folders()
        {
            self.add_sources(paths);
        }
        if ui.button(text("Add files…", "添加文件…")).clicked()
            && let Some(paths) = rfd::FileDialog::new().pick_files()
        {
            self.add_sources(paths);
        }
    }

    pub(super) fn empty_sources(&mut self, ui: &mut Ui) {
        let hovering = ui.ctx().input(|input| !input.raw.hovered_files.is_empty());
        let frame = Frame::new()
            .inner_margin(18)
            .corner_radius(16)
            .fill(if hovering {
                TINT
            } else {
                Color32::from_rgb(247, 250, 255)
            })
            .stroke(Stroke::new(1.0, if hovering { BLUE } else { EDGE }));
        frame.show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.vertical_centered(|ui| {
                let pad = ((ui.available_height() - 248.0) * 0.4).clamp(10.0, 100.0);
                ui.add_space(pad);
                if let Some(icon) = &self.icon {
                    ui.image((icon.id(), vec2(94.0, 94.0)));
                }
                ui.heading(if hovering {
                    text("Release to add sources", "松开以添加来源")
                } else {
                    text("Drop files or folders here", "将文件或文件夹拖到这里")
                });
                ui.weak(text(
                    "Scan your collection before choosing where to copy it.",
                    "先扫描照片，再按文件类型选择复制位置。",
                ));
                ui.add_space(8.0);
                let width = 210.0;
                ui.allocate_ui_with_layout(
                    vec2(width, 34.0),
                    Layout::left_to_right(Align::Center),
                    |ui| self.choose_sources(ui),
                );
                ui.add_space(pad);
            });
        });
        ui.add_space(4.0);
        ui.vertical_centered(|ui| {
            ui.weak(text(
                "The scan is read-only. Originals stay in place.",
                "扫描只读取文件，原件保留在原处。",
            ));
        });
    }
}

pub(super) fn path_label(ui: &mut Ui, path: &std::path::Path) {
    let full = path.display().to_string();
    ui.add(egui::Label::new(&full).truncate().selectable(true))
        .on_hover_text(&full);
}
