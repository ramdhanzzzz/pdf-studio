// Toast: notifikasi sementara di kanan-bawah. Sukses 5 dtk, error 10 dtk, berhenti menghitung
// mundur saat kursor di atasnya, dan bisa ditutup manual. Pesan lengkap tetap ada di JobPanel;
// toast hanya memotong teks yang sangat panjang dan memberi petunjuk.
use crate::ui::fonts::{rich, size, Weight};
use crate::ui::icons::{paint_icon, Icon};
use crate::ui::theme::Palette;
use eframe::egui::{
    self, vec2, Align2, Color32, Context, CornerRadius, Frame, Id, Margin, Order, Sense, Stroke,
    Vec2,
};

pub const MAX_TOASTS: usize = 5;
pub const TTL_SUCCESS: f32 = 5.0;
pub const TTL_INFO: f32 = 5.0;
pub const TTL_ERROR: f32 = 10.0;
pub const TOAST_WIDTH: f32 = 340.0;
/// Panjang maksimum pesan yang ditampilkan di toast (karakter).
pub const MAX_MESSAGE_CHARS: usize = 260;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ToastKind {
    Success,
    Error,
    Info,
}

#[derive(Clone, Debug)]
pub struct Toast {
    pub id: u64,
    pub kind: ToastKind,
    pub title: String,
    pub message: String,
    pub ttl_left: f32,
}

#[derive(Default)]
pub struct ToastQueue {
    items: Vec<Toast>,
    next: u64,
}

impl ToastQueue {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn push(
        &mut self,
        kind: ToastKind,
        title: impl Into<String>,
        message: impl Into<String>,
    ) -> u64 {
        if self.items.len() >= MAX_TOASTS {
            self.items.remove(0); // buang yang tertua
        }
        self.next += 1;
        let ttl = match kind {
            ToastKind::Success => TTL_SUCCESS,
            ToastKind::Info => TTL_INFO,
            ToastKind::Error => TTL_ERROR,
        };
        self.items.push(Toast {
            id: self.next,
            kind,
            title: title.into(),
            message: message.into(),
            ttl_left: ttl,
        });
        self.next
    }

    /// Kurangi sisa waktu sebesar `dt` detik, kecuali untuk toast yang sedang di-hover; buang yang habis.
    pub fn tick(&mut self, dt: f32, hovered: &[u64]) {
        for t in &mut self.items {
            if !hovered.contains(&t.id) {
                t.ttl_left -= dt.max(0.0);
            }
        }
        self.items.retain(|t| t.ttl_left > 0.0);
    }

    pub fn dismiss(&mut self, id: u64) {
        self.items.retain(|t| t.id != id);
    }

    pub fn items(&self) -> &[Toast] {
        &self.items
    }

    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }
}

/// Potong pesan panjang untuk toast. Mengembalikan teks asli bila cukup pendek.
pub fn clamp_message(msg: &str, max_chars: usize) -> String {
    let msg = msg.trim();
    if msg.chars().count() <= max_chars {
        return msg.to_string();
    }
    let cut: String = msg.chars().take(max_chars).collect();
    format!("{}… (pesan lengkap ada di panel Proses)", cut.trim_end())
}

fn kind_color(p: &Palette, k: ToastKind) -> Color32 {
    match k {
        ToastKind::Success => p.success,
        ToastKind::Error => p.error,
        ToastKind::Info => p.text_secondary,
    }
}

/// Gambar toast. `bottom_inset` = jarak ekstra dari tepi bawah (mis. tinggi JobPanel).
/// Mengembalikan rect area toast (None bila tidak ada).
pub fn show_toasts(
    ctx: &Context,
    p: &Palette,
    queue: &mut ToastQueue,
    bottom_inset: f32,
) -> Option<egui::Rect> {
    if queue.is_empty() {
        return None;
    }
    let mut hovered: Vec<u64> = Vec::new();
    let mut dismiss: Vec<u64> = Vec::new();
    let area = egui::Area::new(Id::new("shell_toasts"))
        .order(Order::Foreground)
        .anchor(Align2::RIGHT_BOTTOM, vec2(-16.0, -(16.0 + bottom_inset)))
        .interactable(true)
        .show(ctx, |ui| {
            // top-down (tertua di atas, terbaru di bawah); Area dijangkarkan ke kanan-bawah sehingga tumbuh ke atas
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 8.0;
                for t in queue.items().iter() {
                    let color = kind_color(p, t.kind);
                    let frame = Frame::new()
                        .fill(p.surface)
                        .stroke(Stroke::new(1.0_f32, p.border_hover))
                        .corner_radius(CornerRadius::same(10))
                        .inner_margin(Margin::symmetric(12, 10));
                    let out = frame.show(ui, |ui| {
                        ui.set_width(TOAST_WIDTH - 24.0 - 2.0);
                        ui.horizontal_top(|ui| {
                            ui.spacing_mut().item_spacing.x = 10.0;
                            let (icon_rect, _) =
                                ui.allocate_exact_size(Vec2::splat(20.0), Sense::hover());
                            ui.painter().circle_filled(
                                icon_rect.center(),
                                10.0,
                                color.gamma_multiply(0.16),
                            );
                            let ic = match t.kind {
                                ToastKind::Success => Icon::Check,
                                ToastKind::Error => Icon::Cross,
                                ToastKind::Info => Icon::Info,
                            };
                            paint_icon(
                                ui.painter(),
                                ic,
                                egui::Rect::from_center_size(icon_rect.center(), Vec2::splat(11.0)),
                                color,
                            );
                            ui.vertical(|ui| {
                                ui.set_width(TOAST_WIDTH - 24.0 - 2.0 - 20.0 - 10.0 - 22.0 - 10.0);
                                ui.spacing_mut().item_spacing.y = 3.0;
                                ui.add(
                                    egui::Label::new(rich(
                                        t.title.clone(),
                                        Weight::SemiBold,
                                        size::BODY_S,
                                        p.text_primary,
                                    ))
                                    .wrap(),
                                );
                                if !t.message.is_empty() {
                                    ui.add(
                                        egui::Label::new(rich(
                                            clamp_message(&t.message, MAX_MESSAGE_CHARS),
                                            Weight::Regular,
                                            size::SMALL,
                                            p.text_secondary,
                                        ))
                                        .wrap(),
                                    );
                                }
                            });
                            let (x_rect, x_resp) =
                                ui.allocate_exact_size(Vec2::splat(22.0), Sense::click());
                            paint_icon(
                                ui.painter(),
                                Icon::Cross,
                                egui::Rect::from_center_size(x_rect.center(), Vec2::splat(11.0)),
                                if x_resp.hovered() {
                                    p.text_primary
                                } else {
                                    p.text_muted
                                },
                            );
                            if x_resp.clicked() {
                                dismiss.push(t.id);
                            }
                        });
                    });
                    // strip warna di tepi kiri
                    let r = out.response.rect;
                    ui.painter().rect_filled(
                        egui::Rect::from_min_size(
                            r.min + vec2(0.0, 10.0),
                            vec2(3.0, r.height() - 20.0),
                        ),
                        CornerRadius::same(2),
                        color,
                    );
                    if ui.rect_contains_pointer(r) {
                        hovered.push(t.id);
                    }
                }
            });
        });
    let dt = ctx.input(|i| i.stable_dt);
    queue.tick(dt, &hovered);
    for id in dismiss {
        queue.dismiss(id);
    }
    if !queue.is_empty() {
        ctx.request_repaint_after(std::time::Duration::from_millis(100));
    }
    Some(area.response.rect)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ttl_depends_on_kind_and_expires() {
        let mut q = ToastQueue::new();
        let s = q.push(ToastKind::Success, "ok", "");
        let e = q.push(ToastKind::Error, "gagal", "pesan");
        assert_eq!(q.items().len(), 2);
        q.tick(4.9, &[]);
        assert_eq!(q.items().len(), 2);
        q.tick(0.2, &[]);
        assert!(
            q.items().iter().all(|t| t.id != s),
            "sukses habis setelah ~5 dtk"
        );
        assert!(
            q.items().iter().any(|t| t.id == e),
            "error bertahan lebih lama"
        );
        q.tick(5.0, &[]);
        assert!(q.is_empty());
    }

    #[test]
    fn hover_pauses_countdown_and_dismiss_removes() {
        let mut q = ToastQueue::new();
        let a = q.push(ToastKind::Success, "a", "");
        let b = q.push(ToastKind::Success, "b", "");
        q.tick(10.0, &[a]);
        assert_eq!(q.items().len(), 1);
        assert_eq!(q.items()[0].id, a, "yang di-hover tidak berkurang");
        assert!((q.items()[0].ttl_left - TTL_SUCCESS).abs() < 1e-4);
        q.dismiss(a);
        assert!(q.is_empty());
        let _ = b;
    }

    #[test]
    fn queue_is_capped_dropping_oldest() {
        let mut q = ToastQueue::new();
        for i in 0..(MAX_TOASTS + 3) {
            q.push(ToastKind::Info, format!("t{i}"), "");
        }
        assert_eq!(q.items().len(), MAX_TOASTS);
        assert_eq!(q.items()[0].title, "t3");
        assert_eq!(
            q.items().last().unwrap().title,
            format!("t{}", MAX_TOASTS + 2)
        );
    }

    #[test]
    fn clamp_message_keeps_short_text_and_flags_truncation() {
        assert_eq!(clamp_message("  pendek  ", 50), "pendek");
        let long = "x".repeat(500);
        let c = clamp_message(&long, 100);
        assert!(c.starts_with(&"x".repeat(100)));
        assert!(c.contains("panel Proses"));
        assert!(c.chars().count() < 200);
    }

    #[test]
    fn toasts_render_headless_with_all_kinds() {
        let ctx = Context::default();
        crate::ui::fonts::install(&ctx);
        let p = Palette::light();
        let mut q = ToastQueue::new();
        q.push(
            ToastKind::Success,
            "Gabung PDF selesai",
            "Berhasil: 2 file digabung",
        );
        q.push(
            ToastKind::Error,
            "Kompres PDF gagal",
            "Gagal membuka PDF 'x.pdf'",
        );
        q.push(ToastKind::Info, "Info", "Operasi yang sama sedang berjalan");
        let mut rect = None;
        let _ = ctx.run(Default::default(), |ctx| {
            rect = show_toasts(ctx, &p, &mut q, 0.0);
        });
        assert!(rect.is_some());
        assert_eq!(q.items().len(), 3);
    }
}
