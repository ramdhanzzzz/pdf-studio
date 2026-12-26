// Sidebar 232 px (Figma): brand, label WORKSPACE, 4 item navigasi, widget Penyimpanan Lokal,
// footer pengguna. Posisi mengikuti koordinat Figma (relatif terhadap sudut kiri-atas sidebar).
use super::page::{NavId, Page, NAV_ITEMS};
use super::SIDEBAR_W;
use crate::ui::assets::Assets;
use crate::ui::components::icon_button::IconButton;
use crate::ui::components::nav_item::{nav_item, NAV_HEIGHT};
use crate::ui::fonts::{family, font, size, Weight};
use crate::ui::icons::{paint_icon, Icon};
use crate::ui::theme::Palette;
use eframe::egui::{
    self, text::LayoutJob, vec2, Align2, Color32, Context, CornerRadius, FontId, Frame, Painter,
    Pos2, Rect, Sense, Stroke, TextFormat, UiBuilder, Vec2,
};

/// Data widget penyimpanan. Nilai Figma (34%) statis dan tidak punya sumber data;
/// sebelum modul penyimpanan lokal ada, shell memakai `empty()` (tanpa angka palsu).
#[derive(Clone, Debug, PartialEq)]
pub struct StorageInfo {
    pub fraction: f32,
    pub caption: String,
}

impl StorageInfo {
    pub fn empty() -> Self {
        Self {
            fraction: 0.0,
            caption: "Belum ada file hasil".into(),
        }
    }

    pub fn from_history(history: &crate::store::HistoryStore) -> Self {
        Self {
            fraction: crate::store::storage::fraction(history),
            caption: crate::store::storage::label(history),
        }
    }
}

#[derive(Clone, Debug)]
pub struct SidebarOut {
    pub navigate: Option<Page>,
    pub rect: Rect,
    pub nav_rects: Vec<Rect>,
    pub storage_rect: Rect,
    pub footer_rect: Rect,
}

impl Default for SidebarOut {
    fn default() -> Self {
        Self {
            navigate: None,
            rect: Rect::ZERO,
            nav_rects: Vec::new(),
            storage_rect: Rect::ZERO,
            footer_rect: Rect::ZERO,
        }
    }
}

/// Teks dengan jarak huruf (letter-spacing), diposisikan dengan titik kiri-tengah.
pub fn spaced_text(
    painter: &Painter,
    left_center: Pos2,
    text: &str,
    weight: Weight,
    px: f32,
    color: Color32,
    spacing: f32,
) {
    let mut job = LayoutJob::default();
    job.append(
        text,
        0.0,
        TextFormat {
            font_id: FontId::new(px, family(weight)),
            color,
            extra_letter_spacing: spacing,
            ..Default::default()
        },
    );
    let galley = painter.layout_job(job);
    let pos = Pos2::new(left_center.x, left_center.y - galley.size().y / 2.0);
    painter.galley(pos, galley, color);
}

pub fn show(
    ctx: &Context,
    p: &Palette,
    assets: &Assets,
    page: Page,
    storage: &StorageInfo,
) -> SidebarOut {
    let mut out = SidebarOut::default();
    egui::SidePanel::left("shell_sidebar")
        .exact_width(SIDEBAR_W)
        .resizable(false)
        .show_separator_line(false)
        .frame(Frame::new().fill(p.surface))
        .show(ctx, |ui| {
            let rect = ui.max_rect();
            out.rect = rect;
            let o = rect.min;
            let painter = ui.painter().clone();
            let at = |x: f32, y: f32| Pos2::new(o.x + x, o.y + y);

            // --- brand ---
            let logo_rect = Rect::from_min_size(at(25.0, 25.0), Vec2::splat(34.0));
            ui.scope_builder(UiBuilder::new().max_rect(logo_rect), |ui| {
                assets.logo(ui, 34.0);
            });
            let logo_click = ui.interact(logo_rect, egui::Id::new("shell_logo"), Sense::click());
            if logo_click.hovered() {
                ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
            }
            if logo_click.clicked() {
                out.navigate = Some(Page::Dashboard);
            }
            painter.text(
                at(70.0, 38.0),
                Align2::LEFT_CENTER,
                "PDF Studio",
                font(Weight::Bold, 17.0),
                p.text_primary,
            );
            spaced_text(
                &painter,
                at(70.0, 55.0),
                "TOOLS FOR DOCUMENTS",
                Weight::Medium,
                size::MICRO,
                p.text_muted,
                0.3,
            );

            // --- navigasi ---
            spaced_text(
                &painter,
                at(26.0, 118.0),
                "WORKSPACE",
                Weight::Bold,
                size::CAPTION,
                p.text_muted,
                0.6,
            );
            let active = page.nav();
            for (i, nav) in NAV_ITEMS.iter().enumerate() {
                let r = Rect::from_min_size(
                    at(14.0, 137.0 + 48.0 * i as f32),
                    vec2(SIDEBAR_W - 28.0, NAV_HEIGHT),
                );
                out.nav_rects.push(r);
                ui.scope_builder(UiBuilder::new().max_rect(r), |ui| {
                    let resp = nav_item(ui, p, nav.icon(), nav.label(), active == Some(*nav), None);
                    if resp.clicked() {
                        out.navigate = Some(nav.target());
                    }
                });
            }

            // --- penyimpanan lokal ---
            let sy = 360.0;
            painter.line_segment(
                [at(24.0, sy), at(SIDEBAR_W - 24.0, sy)],
                Stroke::new(1.0_f32, p.border),
            );
            spaced_text(
                &painter,
                at(26.0, sy + 24.0),
                "PENYIMPANAN LOKAL",
                Weight::SemiBold,
                size::CAPTION,
                p.text_subtle,
                0.4,
            );
            let tile = Rect::from_min_size(at(26.0, sy + 48.0), Vec2::splat(32.0));
            painter.rect_filled(tile, CornerRadius::same(8), p.subtle);
            paint_icon(
                &painter,
                Icon::Folder,
                Rect::from_center_size(tile.center(), Vec2::splat(22.0)),
                p.text_secondary,
            );
            painter.text(
                at(68.0, sy + 55.0),
                Align2::LEFT_CENTER,
                "File tersimpan di",
                font(Weight::Medium, size::SMALL),
                p.text_value,
            );
            painter.text(
                at(68.0, sy + 71.0),
                Align2::LEFT_CENTER,
                "perangkat",
                font(Weight::Regular, size::SMALL),
                p.text_value,
            );
            let track = Rect::from_min_size(at(26.0, sy + 92.0), vec2(180.0, 4.0));
            painter.rect_filled(track, CornerRadius::same(2), p.track);
            let frac = storage.fraction.clamp(0.0, 1.0);
            if frac > 0.0 {
                let fill = Rect::from_min_size(track.min, vec2(track.width() * frac, 4.0));
                painter.rect_filled(fill, CornerRadius::same(2), p.accent);
            }
            painter.text(
                at(26.0, sy + 110.0),
                Align2::LEFT_CENTER,
                &storage.caption,
                font(Weight::Regular, size::CAPTION),
                p.text_subtle,
            );
            out.storage_rect = Rect::from_min_max(at(24.0, sy), at(SIDEBAR_W - 24.0, sy + 118.0));

            // --- footer pengguna (di dasar; tidak pernah menimpa widget penyimpanan) ---
            let cy = (rect.bottom() - 61.0).max(out.storage_rect.bottom() + 40.0);
            let avatar_c = Pos2::new(o.x + 43.0, cy);
            painter.circle_filled(avatar_c, 17.0, p.avatar_bg);
            painter.text(
                avatar_c,
                Align2::CENTER_CENTER,
                "R",
                font(Weight::Bold, 15.0),
                p.text_secondary,
            );
            painter.text(
                Pos2::new(o.x + 70.0, cy - 8.0),
                Align2::LEFT_CENTER,
                "Pengguna",
                font(Weight::SemiBold, size::BODY_S),
                p.text_primary,
            );
            painter.text(
                Pos2::new(o.x + 70.0, cy + 9.0),
                Align2::LEFT_CENTER,
                "Versi desktop",
                font(Weight::Regular, size::CAPTION),
                p.text_secondary,
            );
            let gear =
                Rect::from_center_size(Pos2::new(rect.right() - 30.0, cy), Vec2::splat(30.0));
            ui.scope_builder(UiBuilder::new().max_rect(gear), |ui| {
                let r = IconButton::icon(Icon::Settings)
                    .size(Vec2::splat(30.0))
                    .icon_size(16.0)
                    .selected(page == Page::Settings)
                    .tooltip("Pengaturan")
                    .show(ui, p);
                if r.clicked() {
                    out.navigate = Some(Page::Settings);
                }
            });
            out.footer_rect = Rect::from_min_max(
                Pos2::new(o.x, cy - 24.0),
                Pos2::new(rect.right(), cy + 24.0),
            );

            // garis pemisah kanan
            painter.line_segment(
                [
                    rect.right_top() - vec2(0.5, 0.0),
                    rect.right_bottom() - vec2(0.5, 0.0),
                ],
                Stroke::new(1.0_f32, p.border),
            );
        });
    out
}

/// Item sidebar yang disorot untuk `page` (dipakai tes dan aksesibilitas).
pub fn active_nav(page: Page) -> Option<NavId> {
    page.nav()
}
