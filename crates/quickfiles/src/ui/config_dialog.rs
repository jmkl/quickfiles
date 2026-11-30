//! Settings dialog: every `key = value` line of `config.toml`, grouped by section and editable
//! in place. Saving rewrites only the edited lines, so comments and formatting survive.
//!
//! Drawn like the rest of the app: a `surface` panel with a 1px `control_border`, a hand-laid
//! header and footer, and rows that highlight under the pointer. Colour values get a swatch that
//! opens egui's picker inline.

use std::path::Path;

use eframe::egui::{
    self, Align, Align2, Color32, CornerRadius, FontId, Key, Layout, Margin, Rect, RichText, Sense,
    Stroke, Ui, UiBuilder, Vec2, pos2, vec2,
};

use super::{
    Action, Cx,
    icons::{self, Icon},
    widgets::{hline, text_left},
};
use crate::config;
use crate::theme::Theme;

const W: f32 = 700.0;
const H: f32 = 580.0;
const HEADER_H: f32 = 58.0;
const FOOTER_H: f32 = 58.0;
const BODY_H: f32 = H - HEADER_H - FOOTER_H;
const PAD: f32 = 18.0;
const LABEL_W: f32 = 228.0;
const ROW_H: f32 = 30.0;
const SWATCH: f32 = 28.0;

pub fn show(ui: &mut Ui, cx: &mut Cx<'_>, _full: egui::Rect) {
    let Some(mut edit) = cx.state.config.take() else {
        return;
    };
    let ctx = ui.ctx().clone();
    let th = cx.theme;
    let pal = &th.palette;
    let path = quickfiles_core::sys::config_path(config::FILE);

    let mut open = true;
    let mut save = false;
    let mut reload = false;
    let mut close = false;

    let frame = egui::Frame::NONE
        .fill(pal.surface)
        .stroke(Stroke::new(1.0, pal.control_border))
        .corner_radius(CornerRadius::same(10))
        .inner_margin(Margin::same(0))
        .shadow(egui::epaint::Shadow {
            offset: [0, 10],
            blur: 30,
            spread: 0,
            color: Color32::from_black_alpha(120),
        });

    egui::Window::new("Settings")
        .id(crate::ids::id("config_dialog"))
        .title_bar(false)
        .collapsible(false)
        .resizable(false)
        .movable(false)
        .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
        .fixed_size(vec2(W, H))
        .frame(frame)
        .open(&mut open)
        .show(&ctx, |ui| {
            // The app lays out by hand, so the theme zeroes spacing; a dialog wants some.
            let mut style = ui.style().as_ref().clone();
            {
                let v = &mut style.visuals;
                v.window_fill = pal.surface;
                v.extreme_bg_color = pal.input_background;
                v.faint_bg_color = pal.row_alt;
                v.override_text_color = None;
                v.selection.bg_fill = pal.accent.gamma_multiply(0.55);
                v.selection.stroke = Stroke::new(1.0, pal.text);
                v.widgets.noninteractive.bg_fill = pal.panel;
                v.widgets.noninteractive.bg_stroke = Stroke::new(1.0, pal.border);
                for (w, fill) in [
                    (&mut v.widgets.inactive, pal.control),
                    (&mut v.widgets.hovered, pal.hover),
                    (&mut v.widgets.active, pal.control_border),
                ] {
                    w.bg_fill = fill;
                    w.weak_bg_fill = fill;
                    w.bg_stroke = Stroke::new(1.0, pal.control_border);
                    w.fg_stroke = Stroke::new(1.0, pal.text);
                    w.corner_radius = CornerRadius::same(5);
                }
            }
            style.spacing.item_spacing = Vec2::ZERO;
            style.spacing.button_padding = vec2(14.0, 5.0);
            style.spacing.interact_size.y = 26.0;
            ui.set_style(style);

            header(ui, th, &path, &mut close);
            body(ui, th, &mut edit);
            footer(ui, th, &mut save, &mut reload, &mut close);
        });

    if close || ctx.input(|i| i.key_pressed(Key::Escape)) {
        open = false;
    }
    let rendered = save.then(|| edit.render());
    if open {
        cx.state.config = Some(edit);
    }
    if let Some(text) = rendered {
        cx.actions.push(Action::SaveConfig(text));
    }
    if reload {
        cx.actions.push(Action::ReloadConfig);
    }
}

fn header(ui: &mut Ui, th: &Theme, path: &Path, close: &mut bool) {
    let pal = &th.palette;
    let w = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(vec2(w, HEADER_H), Sense::hover());
    let p = ui.painter().clone();

    let title = FontId::proportional(16.0);
    icons::paint(
        &p,
        pal,
        Icon::Settings,
        pos2(rect.left() + PAD + 9.0, rect.top() + 22.0),
        pal.accent,
    );
    text_left(
        &p,
        rect.left() + PAD + 24.0,
        rect.top() + 21.0,
        "Settings",
        &title,
        pal.text,
        w - 120.0,
    );
    text_left(
        &p,
        rect.left() + PAD,
        rect.top() + 40.0,
        &path.display().to_string(),
        &FontId::proportional(11.0),
        pal.text_muted,
        w - 100.0,
    );

    let close_rect = Rect::from_center_size(
        pos2(rect.right() - PAD - 10.0, rect.top() + 24.0),
        vec2(26.0, 26.0),
    );
    let resp = ui.interact(close_rect, ui.scope_id().with("cfg_close"), Sense::click());
    if resp.hovered() {
        p.rect_filled(close_rect, 6.0, pal.hover);
    }
    icons::paint(
        &p,
        pal,
        Icon::Close,
        close_rect.center(),
        if resp.hovered() {
            pal.icon_active
        } else {
            pal.icon_muted
        },
    );
    *close |= resp.clicked();

    hline(
        &p,
        rect.bottom() - 1.0,
        rect.left(),
        rect.right(),
        pal.border,
    );
}

fn body(ui: &mut Ui, th: &Theme, edit: &mut config::Editable) {
    let pal = &th.palette;
    let w = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(vec2(w, BODY_H), Sense::hover());
    let mut child = ui.new_child(UiBuilder::new().max_rect(rect));
    child.set_clip_rect(rect.intersect(ui.clip_rect()));

    egui::Frame::NONE
        .inner_margin(Margin::symmetric(PAD as i8, 12))
        .show(&mut child, |ui| {
            egui::ScrollArea::vertical()
                .id_salt("config_scroll")
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    if edit.rows.is_empty() {
                        ui.add_space(6.0);
                        ui.label(
                            RichText::new("No settings in the file: add them in config.toml.")
                                .color(pal.text_muted),
                        );
                        return;
                    }
                    let mut section = String::new();
                    for i in 0..edit.rows.len() {
                        let next = edit.rows[i].section.clone();
                        if next != section {
                            section = next;
                            section_header(ui, th, &section);
                        }
                        row(ui, th, &mut edit.rows[i]);
                    }
                    ui.add_space(4.0);
                });
        });
}

fn section_header(ui: &mut Ui, th: &Theme, section: &str) {
    let pal = &th.palette;
    ui.add_space(8.0);
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 28.0), Sense::hover());
    let p = ui.painter();
    let bar = Rect::from_center_size(pos2(rect.left() + 2.0, rect.center().y), vec2(3.0, 14.0));
    p.rect_filled(bar, 1.5, pal.accent);
    let name = section.trim_start_matches('[').trim_end_matches(']').trim();
    let title = if name.is_empty() {
        "General".to_owned()
    } else {
        let mut chars = name.chars();
        match chars.next() {
            Some(c) => c.to_uppercase().collect::<String>() + chars.as_str(),
            None => name.to_owned(),
        }
    };
    text_left(
        p,
        rect.left() + 14.0,
        rect.center().y,
        &title,
        &th.font,
        pal.text_secondary,
        rect.width() - 20.0,
    );
}

fn row(ui: &mut Ui, th: &Theme, row: &mut config::Row) {
    let pal = &th.palette;
    let w = ui.available_width();
    let (rect, resp) = ui.allocate_exact_size(vec2(w, ROW_H), Sense::hover());
    let hovered = resp.hovered();
    if hovered {
        ui.painter().rect_filled(rect, 6.0, pal.row_alt);
    }

    let key = row.key.trim_matches(['"', '\'']);
    text_left(
        ui.painter(),
        rect.left() + 10.0,
        rect.center().y,
        key,
        &th.font,
        if hovered {
            pal.text
        } else {
            pal.text_secondary
        },
        LABEL_W - 22.0,
    );

    let colour = row_colour(&row.value);
    let right = rect.right() - 8.0 - colour.map_or(0.0, |_| SWATCH + 10.0);
    let edit = Rect::from_min_max(
        pos2(rect.left() + LABEL_W, rect.top() + 4.0),
        pos2(right, rect.bottom() - 4.0),
    );
    ui.put(
        edit,
        egui::TextEdit::singleline(&mut row.value).id(ui.make_persistent_id(("cfg_row", row.line))),
    );

    let Some(c) = colour else {
        return;
    };
    let swatch = Rect::from_center_size(
        pos2(rect.right() - 8.0 - SWATCH * 0.5, rect.center().y),
        vec2(SWATCH, 22.0),
    );
    let resp = ui.put(
        swatch,
        egui::Button::new("")
            .fill(c)
            .stroke(Stroke::new(1.0, pal.control_border))
            .corner_radius(CornerRadius::same(5))
            .min_size(vec2(SWATCH, 22.0)),
    );
    let id = ui.make_persistent_id(("cfg_picker", row.line));
    if resp.clicked() {
        let open = ui.ctx().data(|d| d.get_temp::<bool>(id).unwrap_or(false));
        ui.ctx().data_mut(|d| d.insert_temp(id, !open));
    }
    if ui.ctx().data(|d| d.get_temp::<bool>(id).unwrap_or(false)) {
        picker(ui, th, row);
    }
}

fn picker(ui: &mut Ui, th: &Theme, row: &mut config::Row) {
    let pal = &th.palette;
    ui.add_space(6.0);
    egui::Frame::NONE
        .fill(pal.panel)
        .stroke(Stroke::new(1.0, pal.control_border))
        .corner_radius(CornerRadius::same(8))
        .inner_margin(Margin::symmetric(14, 10))
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.spacing_mut().item_spacing = vec2(8.0, 6.0);
            ui.spacing_mut().slider_width = 280.0;
            let Some(mut c) = row_colour(&row.value) else {
                return;
            };
            if egui::widgets::color_picker::color_picker_color32(
                ui,
                &mut c,
                egui::widgets::color_picker::Alpha::Opaque,
            ) {
                row.value = config::color_text([c.r(), c.g(), c.b(), c.a()]);
            }
        });
    ui.add_space(8.0);
}

fn footer(ui: &mut Ui, th: &Theme, save: &mut bool, reload: &mut bool, close: &mut bool) {
    let pal = &th.palette;
    let w = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(vec2(w, FOOTER_H), Sense::hover());
    hline(
        ui.painter(),
        rect.top(),
        rect.left(),
        rect.right(),
        pal.border,
    );

    let mut child = ui.new_child(
        UiBuilder::new()
            .max_rect(rect)
            .layout(Layout::left_to_right(Align::Center)),
    );
    child.spacing_mut().item_spacing = vec2(8.0, 0.0);
    child.add_space(PAD);
    if button(&mut child, "Reload file", pal.control, pal.text_secondary).clicked() {
        *reload = true;
    }
    child.add_space(10.0);
    child.label(
        RichText::new("Ctrl+Shift+R reloads too")
            .size(11.0)
            .color(pal.text_muted),
    );
    child.with_layout(Layout::right_to_left(Align::Center), |ui| {
        ui.add_space(PAD);
        if button(ui, "Save", pal.accent, Color32::WHITE).clicked() {
            *save = true;
        }
        ui.add_space(8.0);
        if button(ui, "Close", pal.control, pal.text_secondary).clicked() {
            *close = true;
        }
    });
}

fn button(ui: &mut Ui, label: &str, fill: Color32, text: Color32) -> egui::Response {
    ui.add(
        egui::Button::new(RichText::new(label).size(13.0).color(text))
            .fill(fill)
            .stroke(Stroke::new(1.0, fill))
            .corner_radius(CornerRadius::same(6))
            .min_size(vec2(0.0, 30.0)),
    )
}

/// A value the dialog should offer a colour swatch for: `#rgb`, `#rrggbb` or `#rrggbbaa`.
fn row_colour(value: &str) -> Option<Color32> {
    let t = value.trim();
    if !t.starts_with('#') {
        return None;
    }
    config::parse_color(t).map(|[r, g, b, a]| Color32::from_rgba_unmultiplied(r, g, b, a))
}
