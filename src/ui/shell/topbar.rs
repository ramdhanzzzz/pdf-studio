// Top bar 72 px (Figma): breadcrumb di kiri; di kanan: pencarian, tombol bantuan "?", switch tema.
// Responsif: lebar pencarian menyusut (150–268) dan breadcrumb dipotong dengan elipsis,
// sehingga tidak ada elemen yang saling bertumpuk sampai lebar jendela minimum.
use super::page::Page;
use super::TOPBAR_H;
use crate::ui::components::icon_button::IconButton;
use crate::ui::components::search::SearchField;
use crate::ui::components::theme_switch::{theme_switch, SWITCH_SIZE};
use crate::ui::fonts::{family, size, Weight};
use crate::ui::theme::{Palette, ThemeMode};
use eframe::egui::{
    self, text::LayoutJob, vec2, Align, Context, Frame, Label, Layout, Margin, Rect, Stroke,
    TextFormat, UiBuilder, Vec2,
};

pub const HELP_SIZE: f32 = 34.0;
pub const GAP: f32 = 10.0;
pub const SEARCH_MIN: f32 = 150.0;
pub const SEARCH_MAX: f32 = 268.0;
const PAD_LEFT: i8 = 38;
const PAD_RIGHT: i8 = 14;
/// Ruang minimum breadcrumb: pencarian menyusut lebih dulu sebelum breadcrumb dipotong.
const BREADCRUMB_MIN: f32 = 230.0;
const BREADCRUMB_GAP: f32 = 16.0;

/// Lebar field pencarian untuk lebar kerja `avail` (tanpa padding).
pub fn search_width(avail: f32) -> f32 {
    let fixed = GAP + HELP_SIZE + GAP + SWITCH_SIZE.x;
    (avail - BREADCRUMB_MIN - BREADCRUMB_GAP - fixed).clamp(SEARCH_MIN, SEARCH_MAX)
}

#[derive(Clone, Debug)]
pub struct TopBarOut {
    pub rect: Rect,
    pub breadcrumb: Rect,
    pub search: Rect,
    pub help: Rect,
    pub theme: Rect,
    pub new_theme: Option<ThemeMode>,
    pub help_clicked: bool,
}

impl Default for TopBarOut {
    fn default() -> Self {
        Self {
            rect: Rect::ZERO,
            breadcrumb: Rect::ZERO,
            search: Rect::ZERO,
            help: Rect::ZERO,
            theme: Rect::ZERO,
            new_theme: None,
            help_clicked: false,
        }
    }
}

pub fn breadcrumb_job(p: &Palette, crumb: &str) -> LayoutJob {
    let mut job = LayoutJob::default();
    let f = |color| TextFormat {
        font_id: egui::FontId::new(size::BODY_S, family(Weight::Medium)),
        color,
        ..Default::default()
    };
    job.append("PDF Studio", 0.0, f(p.text_secondary));
    job.append("  /  ", 0.0, f(p.text_muted));
    job.append(crumb, 0.0, f(p.text_secondary));
    job
}

pub fn show(
    ctx: &Context,
    p: &Palette,
    page: Page,
    search: &mut String,
    mode: ThemeMode,
    help_open: bool,
) -> TopBarOut {
    let mut out = TopBarOut::default();
    egui::TopBottomPanel::top("shell_topbar")
        .exact_height(TOPBAR_H)
        .show_separator_line(false)
        .frame(Frame::new().fill(p.surface).inner_margin(Margin {
            left: PAD_LEFT,
            right: PAD_RIGHT,
            top: 0,
            bottom: 0,
        }))
        .show(ctx, |ui| {
            let full = ui.max_rect();
            let outer = Rect::from_min_max(
                egui::pos2(full.left() - PAD_LEFT as f32, full.top()),
                egui::pos2(full.right() + PAD_RIGHT as f32, full.bottom()),
            );
            out.rect = outer;
            let avail = full.width();
            let sw = search_width(avail);
            let cluster_w = sw + GAP + HELP_SIZE + GAP + SWITCH_SIZE.x;
            let cluster = Rect::from_min_max(
                egui::pos2(full.right() - cluster_w, full.top()),
                full.right_bottom(),
            );
            let crumb = Rect::from_min_max(
                full.left_top(),
                egui::pos2(
                    (cluster.left() - BREADCRUMB_GAP).max(full.left()),
                    full.bottom(),
                ),
            );

            // breadcrumb (dipotong bila sempit)
            ui.scope_builder(
                UiBuilder::new()
                    .max_rect(crumb)
                    .layout(Layout::left_to_right(Align::Center)),
                |ui| {
                    let r = ui.add(
                        Label::new(breadcrumb_job(p, &page.crumb()))
                            .truncate()
                            .selectable(false),
                    );
                    out.breadcrumb = r.rect;
                },
            );

            // klaster kanan
            ui.scope_builder(
                UiBuilder::new()
                    .max_rect(cluster)
                    .layout(Layout::left_to_right(Align::Center)),
                |ui| {
                    ui.spacing_mut().item_spacing.x = 0.0;
                    let (_, search_rect) = SearchField::new(search).width(sw).show_rect(ui, p);
                    out.search = search_rect;
                    ui.add_space(GAP);
                    let help = IconButton::text("?")
                        .size(Vec2::splat(HELP_SIZE))
                        .radius(8)
                        .selected(help_open)
                        .tooltip("Bantuan halaman ini")
                        .show(ui, p);
                    out.help = help.rect;
                    out.help_clicked = help.clicked();
                    ui.add_space(GAP);
                    let (new_theme, theme_rect) = theme_switch(ui, p, mode);
                    out.new_theme = new_theme;
                    out.theme = theme_rect;
                },
            );

            // garis pemisah bawah
            ui.painter().line_segment(
                [
                    outer.left_bottom() - vec2(0.0, 0.5),
                    outer.right_bottom() - vec2(0.0, 0.5),
                ],
                Stroke::new(1.0_f32, p.border),
            );
        });
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn search_width_shrinks_between_limits() {
        assert_eq!(search_width(2000.0), SEARCH_MAX);
        assert_eq!(search_width(300.0), SEARCH_MIN);
        let mid = search_width(600.0);
        assert!(mid > SEARCH_MIN && mid < SEARCH_MAX, "{mid}");
        // monoton
        assert!(search_width(640.0) >= search_width(600.0));
    }

    #[test]
    fn full_width_at_figma_size_is_268() {
        // 1440 - 232 sidebar - 38 - 14 padding = 1156 area kerja
        assert_eq!(search_width(1440.0 - 232.0 - 38.0 - 14.0), 268.0);
    }

    #[test]
    fn breadcrumb_text_contains_parts() {
        let j = breadcrumb_job(&Palette::light(), "Semua Alat");
        assert_eq!(j.text, "PDF Studio  /  Semua Alat");
    }
}
