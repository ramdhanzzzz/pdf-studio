// Komponen dasar reusable. Tidak ada komponen di sini yang tahu halaman tertentu:
// semuanya menerima `&Palette` + data, dan mengembalikan `Response`.
//
// State visual: Normal, Hover, Pressed, Focused, Selected, Disabled, Error.
// Hover/Pressed/Focused/Disabled/Error TIDAK digambar di Figma; nilainya USULAN
// (lihat komentar "USULAN" di theme.rs).
use eframe::egui::{Context, Id, Response};

pub mod badge;
pub mod button;
pub mod card;
pub mod confirm;
pub mod divider;
pub mod dropdown;
pub mod icon_button;
pub mod input;
pub mod job_panel;
pub mod nav_item;
pub mod page_header;
pub mod progress;
pub mod search;
pub mod status;
pub mod theme_switch;
pub mod toast;
pub mod tooltip;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum WidgetState {
    Normal,
    Hover,
    Pressed,
    Focused,
    Selected,
    Disabled,
    Error,
}

pub const ALL_STATES: [WidgetState; 7] = [
    WidgetState::Normal,
    WidgetState::Hover,
    WidgetState::Pressed,
    WidgetState::Focused,
    WidgetState::Selected,
    WidgetState::Disabled,
    WidgetState::Error,
];

impl WidgetState {
    pub fn label(self) -> &'static str {
        match self {
            WidgetState::Normal => "Normal",
            WidgetState::Hover => "Hover",
            WidgetState::Pressed => "Pressed",
            WidgetState::Focused => "Focused",
            WidgetState::Selected => "Selected",
            WidgetState::Disabled => "Disabled",
            WidgetState::Error => "Error",
        }
    }
}

/// Tentukan state visual dari interaksi nyata.
/// Prioritas: paksa (untuk galeri/tes) > Disabled > Error > Pressed > Focused > Hover > Selected > Normal.
pub fn resolve_state(
    resp: &Response,
    enabled: bool,
    selected: bool,
    error: bool,
    force: Option<WidgetState>,
) -> WidgetState {
    if let Some(f) = force {
        return f;
    }
    pick_state(
        enabled,
        selected,
        error,
        resp.is_pointer_button_down_on(),
        focus_visible(resp),
        resp.hovered(),
    )
}

fn modality_id() -> Id {
    Id::new("pdfstudio_keyboard_modality")
}

/// Panggil sekali per frame: ingat apakah input terakhir dari keyboard (Tab/panah) atau pointer.
/// Dipakai agar cincin fokus hanya muncul untuk navigasi keyboard (focus-visible), bukan setelah klik mouse.
pub fn track_input_modality(ctx: &Context) {
    let (kb, ptr) = ctx.input(|i| {
        let kb = i.events.iter().any(|e| matches!(e, eframe::egui::Event::Key { pressed: true, key, .. } if matches!(key, eframe::egui::Key::Tab | eframe::egui::Key::ArrowDown | eframe::egui::Key::ArrowUp | eframe::egui::Key::ArrowLeft | eframe::egui::Key::ArrowRight)));
        let ptr = i.pointer.any_pressed();
        (kb, ptr)
    });
    if kb {
        ctx.data_mut(|d| d.insert_temp(modality_id(), true));
    } else if ptr {
        ctx.data_mut(|d| d.insert_temp(modality_id(), false));
    }
}

pub fn keyboard_modality(ctx: &Context) -> bool {
    ctx.data(|d| d.get_temp::<bool>(modality_id()))
        .unwrap_or(false)
}

/// Fokus yang perlu digambar sebagai cincin: fokus aktif DAN berasal dari keyboard.
pub fn focus_visible(resp: &Response) -> bool {
    resp.has_focus() && keyboard_modality(&resp.ctx)
}

/// Logika murni (bisa diuji tanpa egui).
pub fn pick_state(
    enabled: bool,
    selected: bool,
    error: bool,
    pressed: bool,
    focused: bool,
    hovered: bool,
) -> WidgetState {
    if !enabled {
        WidgetState::Disabled
    } else if error {
        WidgetState::Error
    } else if pressed {
        WidgetState::Pressed
    } else if focused {
        WidgetState::Focused
    } else if hovered {
        WidgetState::Hover
    } else if selected {
        WidgetState::Selected
    } else {
        WidgetState::Normal
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn state_priority() {
        use WidgetState::*;
        assert_eq!(pick_state(true, false, false, false, false, false), Normal);
        assert_eq!(pick_state(true, false, false, false, false, true), Hover);
        assert_eq!(pick_state(true, false, false, true, true, true), Pressed);
        assert_eq!(pick_state(true, false, false, false, true, true), Focused);
        assert_eq!(pick_state(true, true, false, false, false, false), Selected);
        assert_eq!(pick_state(true, true, false, false, false, true), Hover);
        assert_eq!(pick_state(true, true, true, true, true, true), Error);
        assert_eq!(pick_state(false, true, true, true, true, true), Disabled);
    }
}
