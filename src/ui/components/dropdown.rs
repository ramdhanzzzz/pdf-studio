// Dropdown: membungkus egui::ComboBox dengan gaya Palette (kotak r7, border
// field, teks 11). Gaya diterapkan lewat visuals lokal sehingga tidak bocor ke widget lain.
use super::WidgetState;
use crate::ui::fonts::{rich, size, Weight};
use crate::ui::theme::Palette;
use eframe::egui::{self, ComboBox, CornerRadius, Response, Stroke, Ui};

/// Warna untuk widget "inactive" ComboBox menurut state: (fill, stroke, teks).
pub fn dropdown_colors(p: &Palette, state: WidgetState) -> (egui::Color32, Stroke, egui::Color32) {
    use WidgetState::*;
    match state {
        Normal | Selected => (
            p.surface_alt,
            Stroke::new(1.0_f32, p.border_field),
            p.text_primary,
        ),
        Hover => (
            p.hover_bg,
            Stroke::new(1.0_f32, p.border_hover),
            p.text_primary,
        ),
        Pressed => (p.pressed_bg, Stroke::new(1.0_f32, p.accent), p.text_primary),
        Focused => (p.surface, Stroke::new(1.5_f32, p.accent), p.text_primary),
        Disabled => (
            p.disabled_bg,
            Stroke::new(1.0_f32, p.disabled_border),
            p.disabled_fg,
        ),
        Error => (p.surface_alt, Stroke::new(1.5_f32, p.error), p.text_primary),
    }
}

/// `selected` = indeks opsi terpilih. Mengembalikan response ComboBox
/// (`changed()` bila pilihan berubah).
pub fn dropdown(
    ui: &mut Ui,
    p: &Palette,
    id_salt: impl std::hash::Hash,
    selected: &mut usize,
    options: &[&str],
    width: f32,
    enabled: bool,
    error: bool,
    force: Option<WidgetState>,
) -> Response {
    let state = force.unwrap_or(if !enabled {
        WidgetState::Disabled
    } else if error {
        WidgetState::Error
    } else {
        WidgetState::Normal
    });
    let (fill, stroke, fg) = dropdown_colors(p, state);
    let current = options.get(*selected).copied().unwrap_or("");
    let before = *selected;
    let mut resp = None;
    ui.scope(|ui| {
        let v = ui.visuals_mut();
        let r = CornerRadius::same(7);
        for w in [
            &mut v.widgets.inactive,
            &mut v.widgets.hovered,
            &mut v.widgets.active,
            &mut v.widgets.open,
        ] {
            w.corner_radius = r;
        }
        // state dipaksa/error/disabled → paksa gaya pada inactive; hover/active nyata ikut tema global.
        v.widgets.inactive.bg_fill = fill;
        v.widgets.inactive.weak_bg_fill = fill;
        v.widgets.inactive.bg_stroke = stroke;
        if force.is_some() {
            v.widgets.hovered = v.widgets.inactive;
            v.widgets.active = v.widgets.inactive;
        }
        ui.add_enabled_ui(enabled, |ui| {
            let r = ComboBox::from_id_salt(id_salt)
                .width(width)
                .selected_text(rich(current, Weight::Regular, size::SMALL, fg))
                .show_ui(ui, |ui| {
                    for (i, o) in options.iter().enumerate() {
                        ui.selectable_value(
                            selected,
                            i,
                            rich(*o, Weight::Regular, size::SMALL, p.text_primary),
                        );
                    }
                });
            resp = Some(r.response);
        });
    });
    let mut resp = resp.expect("combobox dirender");
    // ComboBox tidak meneruskan `changed` dari isi popup; set manual.
    if *selected != before {
        resp.mark_changed();
    }
    resp
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dropdown_state_colors() {
        for p in [Palette::light(), Palette::dark()] {
            assert_eq!(dropdown_colors(&p, WidgetState::Error).1.color, p.error);
            assert_eq!(dropdown_colors(&p, WidgetState::Focused).1.color, p.accent);
            assert_eq!(dropdown_colors(&p, WidgetState::Disabled).0, p.disabled_bg);
            assert_eq!(
                dropdown_colors(&p, WidgetState::Normal).1.color,
                p.border_field
            );
        }
    }

    #[test]
    fn dropdown_renders_and_keeps_selection() {
        let ctx = egui::Context::default();
        crate::ui::fonts::install(&ctx);
        let p = Palette::dark();
        let mut sel = 1usize;
        let _ = ctx.run(Default::default(), |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                dropdown(
                    ui,
                    &p,
                    "dd",
                    &mut sel,
                    &["90°", "180°", "270°"],
                    160.0,
                    true,
                    false,
                    None,
                );
            });
        });
        assert_eq!(sel, 1);
    }
}
