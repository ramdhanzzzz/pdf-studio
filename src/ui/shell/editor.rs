// Ruang kerja Edit PDF (gaya PDFCraft/Acrobat): toolbar, rail alat, panel kiri,
// kanvas interaktif, panel properti kanan, dan ekspor nyata lewat `crate::edit`.
//
// Koordinat overlay selalu berada di ruang TAMPILAN halaman (kiri-atas, y ke bawah,
// satuan point) setelah rotasi total = `/Rotate` asli + rotasi tambahan halaman.
mod canvas;
mod panels;

use crate::edit::{
    self, EditPlan, Geom, ImageContent, LinkContent, LinkTarget, ListStyle, Overlay, OverlayKind,
    PagePlan, PdfFont, ReplaceContent, ShapeContent, ShapeKind, TextAlign, TextContent,
};
use crate::tools::JobSpec;
use crate::ui::shell::content::ContentAction;
use crate::ui::theme::Palette;
use eframe::egui::{self, Context, Key, Modifiers, Pos2, Rect, Vec2};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::mpsc;
use std::time::{Duration, Instant};

pub(crate) const TEXT_PAD: f32 = 3.0;
pub(super) const LINE_FACTOR: f32 = 1.25;
pub(super) const TOOLBAR_H: f32 = 44.0;
pub(super) const STATUS_H: f32 = 24.0;
const RAIL_W: f32 = 38.0;
const DEST_H: f32 = 216.0;
const UNDO_CAP: usize = 30;
const MIN_ZOOM: f32 = 0.5;
const MAX_ZOOM: f32 = 4.0;

#[derive(Clone, Debug)]
pub(super) struct SourcePage {
    pub geom: edit::PageGeomInfo,
    pub segments: Vec<edit::TextSegmentInfo>,
}

struct LoadedDoc {
    pages: Vec<SourcePage>,
}

#[derive(Clone, Debug)]
struct Snapshot {
    plan: EditPlan,
    current: usize,
    selected: Option<usize>,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum ToolMode {
    Select,
    Text,
    Shape(ShapeKind),
    Link,
}

impl ToolMode {
    pub(super) fn hint(self) -> &'static str {
        match self {
            ToolMode::Select => {
                "Klik teks lama untuk menggantinya dengan kotak pengganti (bukan redaksi) - seret objek untuk memindahkan."
            }
            ToolMode::Text => "Klik atau seret di halaman untuk menambah kotak teks baru.",
            ToolMode::Shape(_) => "Klik atau seret di halaman untuk menggambar bentuk.",
            ToolMode::Link => "Klik atau seret di halaman untuk membuat area tautan.",
        }
    }
}

pub(super) enum DragState {
    Pan {
        start_pan: Vec2,
        start_screen: Pos2,
    },
    Move {
        idx: usize,
        start_geom: Geom,
        start_page: (f32, f32),
    },
    Resize {
        idx: usize,
        corner: usize,
        start_geom: Geom,
    },
    Rotate {
        idx: usize,
        start_geom: Geom,
        start_angle: f32,
    },
    Create {
        tool: ToolMode,
        start_page: (f32, f32),
        start_screen: Pos2,
    },
}

struct PendingRender {
    generation: u64,
    key: (u32, u16),
    rx: mpsc::Receiver<(u64, Result<egui::ColorImage, String>)>,
}

#[derive(Default)]
struct PreviewState {
    texture: Option<egui::TextureHandle>,
    texture_key: Option<(u32, u16)>,
    pending: Option<PendingRender>,
    generation: u64,
    error: Option<String>,
}

pub struct Editor {
    path: Option<PathBuf>,
    load_rx: Option<mpsc::Receiver<(u64, Result<LoadedDoc, String>)>>,
    load_gen: u64,
    sources: Vec<SourcePage>,
    load_error: Option<String>,
    plan: EditPlan,
    current: usize,
    selected: Option<usize>,
    undo: Vec<Snapshot>,
    redo: Vec<Snapshot>,
    tool: ToolMode,
    last_shape: ShapeKind,
    zoom: f32,
    pan: Vec2,
    pages_mode: bool,
    drag: Option<DragState>,
    focus_text: bool,
    error: Option<String>,
    preview: PreviewState,
    images: HashMap<PathBuf, Result<egui::TextureHandle, String>>,
    hover_hint: Option<String>,
    prop_undo_at: Option<Instant>,
    last_canvas: Option<canvas::CanvasLayout>,
}

impl Default for Editor {
    fn default() -> Self {
        Self {
            path: None,
            load_rx: None,
            load_gen: 0,
            sources: Vec::new(),
            load_error: None,
            plan: EditPlan { pages: Vec::new() },
            current: 0,
            selected: None,
            undo: Vec::new(),
            redo: Vec::new(),
            tool: ToolMode::Select,
            last_shape: ShapeKind::Rect,
            zoom: 1.0,
            pan: Vec2::ZERO,
            pages_mode: false,
            drag: None,
            focus_text: false,
            error: None,
            preview: PreviewState::default(),
            images: HashMap::new(),
            hover_hint: None,
            prop_undo_at: None,
            last_canvas: None,
        }
    }
}

/// Buka dokumen baru di editor: reset state lalu muat metadata + segmen teks di worker.
pub(super) fn open_in(editor: &mut Editor, ctx: &Context, path: PathBuf) {
    editor.open(ctx, path);
}

impl Editor {
    pub(super) fn open(&mut self, ctx: &Context, path: PathBuf) {
        self.path = Some(path.clone());
        self.sources.clear();
        self.plan = EditPlan { pages: Vec::new() };
        self.current = 0;
        self.selected = None;
        self.undo.clear();
        self.redo.clear();
        self.drag = None;
        self.tool = ToolMode::Select;
        self.zoom = 1.0;
        self.pan = Vec2::ZERO;
        self.pages_mode = false;
        self.focus_text = false;
        self.error = None;
        self.load_error = None;
        self.hover_hint = None;
        self.images.clear();
        self.preview = PreviewState::default();
        self.prop_undo_at = None;
        self.load_gen += 1;
        let gen = self.load_gen;
        let (tx, rx) = mpsc::channel();
        self.load_rx = Some(rx);
        let ctx2 = ctx.clone();
        std::thread::spawn(move || {
            let result = edit::inspect_document(&path).and_then(|metas| {
                let segs = edit::extract_source_segments(&path, &metas)?;
                Ok(LoadedDoc {
                    pages: metas
                        .into_iter()
                        .zip(segs)
                        .map(|(geom, segments)| SourcePage { geom, segments })
                        .collect(),
                })
            });
            let _ = tx.send((gen, result));
            ctx2.request_repaint();
        });
    }

    fn poll_load(&mut self) {
        let Some(rx) = &self.load_rx else {
            return;
        };
        let msg = match rx.try_recv() {
            Ok(m) => Some(m),
            Err(mpsc::TryRecvError::Empty) => None,
            Err(mpsc::TryRecvError::Disconnected) => {
                self.load_rx = None;
                self.load_error = Some("Worker pemuatan dokumen berhenti.".into());
                return;
            }
        };
        if let Some((gen, res)) = msg {
            if gen != self.load_gen {
                return;
            }
            self.load_rx = None;
            match res {
                Ok(doc) => self.apply_loaded(doc),
                Err(e) => {
                    self.load_error = Some(e);
                    self.sources.clear();
                    self.plan = EditPlan { pages: Vec::new() };
                }
            }
        }
    }

    fn apply_loaded(&mut self, doc: LoadedDoc) {
        self.sources = doc.pages;
        let n = self.sources.len();
        self.plan = EditPlan {
            pages: (0..n)
                .map(|i| PagePlan {
                    source_page: i as u32 + 1,
                    rotation: 0,
                    overlays: Vec::new(),
                })
                .collect(),
        };
        self.current = 0;
        self.selected = None;
        self.undo.clear();
        self.redo.clear();
        self.drag = None;
        self.tool = ToolMode::Select;
        self.zoom = 1.0;
        self.pan = Vec2::ZERO;
        self.pages_mode = false;
        self.focus_text = false;
        self.error = None;
        self.load_error = None;
        self.hover_hint = None;
        self.prop_undo_at = None;
        self.preview.texture = None;
        self.preview.texture_key = None;
        self.preview.pending = None;
        self.preview.error = None;
        self.preview.generation += 1;
    }

    fn poll_render(&mut self, ctx: &Context) {
        let desired = match self.plan.pages.get(self.current) {
            Some(pp) => (pp.source_page, edit::norm_rotation(pp.rotation as i32)),
            None => return,
        };
        if let Some(pending) = self.preview.pending.take() {
            if pending.key != desired {
                // Halaman/rotasi berubah saat render lama masih jalan: batalkan hasil lama.
                self.preview.generation += 1;
            } else {
                match pending.rx.try_recv() {
                    Ok((gen, res)) => {
                        if gen == pending.generation && gen == self.preview.generation {
                            match res {
                                Ok(image) => {
                                    let name = format!("ed-prev-{gen}");
                                    self.preview.texture = Some(ctx.load_texture(
                                        name,
                                        image,
                                        egui::TextureOptions::LINEAR,
                                    ));
                                    self.preview.texture_key = Some(pending.key);
                                    self.preview.error = None;
                                }
                                Err(e) => {
                                    self.preview.texture = None;
                                    self.preview.texture_key = Some(pending.key);
                                    self.preview.error = Some(e);
                                }
                            }
                        }
                    }
                    Err(mpsc::TryRecvError::Empty) => {
                        self.preview.pending = Some(pending);
                    }
                    Err(mpsc::TryRecvError::Disconnected) => {
                        self.preview.texture = None;
                        self.preview.texture_key = Some(desired);
                        self.preview.error = Some("Worker pratinjau berhenti.".into());
                    }
                }
            }
        }
        if self.preview.pending.is_none() && self.preview.texture_key != Some(desired) {
            self.spawn_render(ctx, desired);
        }
    }

    fn spawn_render(&mut self, ctx: &Context, key: (u32, u16)) {
        let Some(path) = self.path.clone() else {
            return;
        };
        let Some(src) = self
            .plan
            .pages
            .get(self.current)
            .and_then(|pp| self.source_for(pp))
        else {
            return;
        };
        let uw = src.geom.width;
        let uh = src.geom.height;
        let orig = edit::norm_rotation(src.geom.rotation as i32);
        let delta = edit::norm_rotation(key.1 as i32);
        let total = edit::norm_rotation(orig as i32 + delta as i32);
        let (fdw, fdh) = edit::display_size(uw, uh, total);
        let (ndw, ndh) = edit::display_size(uw, uh, orig);
        let scale = 1400.0 / fdw.max(fdh).max(1.0);
        let tw = (ndw * scale).round().clamp(64.0, 4096.0) as i32;
        let th = (ndh * scale).round().clamp(64.0, 4096.0) as i32;
        self.preview.generation += 1;
        let gen = self.preview.generation;
        let (tx, rx) = mpsc::channel();
        let ctx2 = ctx.clone();
        std::thread::spawn(move || {
            let result = render_page(&path, key.0, tw, th, delta);
            let _ = tx.send((gen, result));
            ctx2.request_repaint();
        });
        self.preview.pending = Some(PendingRender {
            generation: gen,
            key,
            rx,
        });
    }

    fn source_for(&self, pp: &PagePlan) -> Option<&SourcePage> {
        let idx = pp.source_page.checked_sub(1)? as usize;
        self.sources.get(idx)
    }

    fn current_source(&self) -> Option<&SourcePage> {
        self.plan
            .pages
            .get(self.current)
            .and_then(|pp| self.source_for(pp))
    }

    /// Ukuran tampilan halaman keluaran saat ini (setelah rotasi asli + tambahan).
    fn current_total_rotation(&self) -> u16 {
        match (self.plan.pages.get(self.current), self.current_source()) {
            (Some(pp), Some(src)) => {
                edit::norm_rotation(src.geom.rotation as i32 + pp.rotation as i32)
            }
            _ => 0,
        }
    }

    fn current_display_size(&self) -> (f32, f32) {
        match self.current_source() {
            Some(src) => edit::display_size(
                src.geom.width,
                src.geom.height,
                self.current_total_rotation(),
            ),
            None => (0.0, 0.0),
        }
    }

    #[cfg(test)]
    pub(super) fn is_loaded(&self) -> bool {
        !self.sources.is_empty() && !self.plan.pages.is_empty()
    }

    // ---------- riwayat undo/redo ----------

    fn push_undo(&mut self) {
        self.undo.push(Snapshot {
            plan: self.plan.clone(),
            current: self.current,
            selected: self.selected,
        });
        if self.undo.len() > UNDO_CAP {
            self.undo.remove(0);
        }
        self.redo.clear();
        self.prop_undo_at = None;
        self.error = None;
    }

    fn begin_change(&mut self) {
        self.push_undo();
    }

    fn sanitize_after_restore(&mut self) {
        self.drag = None;
        self.focus_text = false;
        self.hover_hint = None;
        self.error = None;
        self.prop_undo_at = None;
        if self.plan.pages.is_empty() {
            self.current = 0;
            self.selected = None;
            return;
        }
        self.current = self.current.min(self.plan.pages.len() - 1);
        let len = self.plan.pages[self.current].overlays.len();
        if self.selected.map(|s| s >= len).unwrap_or(false) {
            self.selected = None;
        }
    }

    fn undo(&mut self) {
        let Some(snap) = self.undo.pop() else {
            return;
        };
        let prev = Snapshot {
            plan: std::mem::replace(&mut self.plan, snap.plan),
            current: std::mem::replace(&mut self.current, snap.current),
            selected: std::mem::replace(&mut self.selected, snap.selected),
        };
        self.redo.push(prev);
        if self.redo.len() > UNDO_CAP {
            self.redo.remove(0);
        }
        self.sanitize_after_restore();
    }

    fn redo(&mut self) {
        let Some(snap) = self.redo.pop() else {
            return;
        };
        let next = Snapshot {
            plan: std::mem::replace(&mut self.plan, snap.plan),
            current: std::mem::replace(&mut self.current, snap.current),
            selected: std::mem::replace(&mut self.selected, snap.selected),
        };
        self.undo.push(next);
        if self.undo.len() > UNDO_CAP {
            self.undo.remove(0);
        }
        self.sanitize_after_restore();
    }

    fn rollback_noop_undo(&mut self) {
        if self.undo.last().map(|s| &s.plan) == Some(&self.plan) {
            self.undo.pop();
        }
    }

    /// Perubahan properti (slider/drag value) di-throttle agar undo tidak banjir per frame.
    fn record_prop_change(&mut self, page_before: PagePlan) {
        let Some(cur) = self.plan.pages.get(self.current) else {
            return;
        };
        if *cur == page_before {
            return;
        }
        let now = Instant::now();
        let coalesce = self
            .prop_undo_at
            .map(|t| now.duration_since(t) < Duration::from_millis(1200))
            .unwrap_or(false);
        if !coalesce {
            let mut plan_before = self.plan.clone();
            if let Some(slot) = plan_before.pages.get_mut(self.current) {
                *slot = page_before;
            }
            self.undo.push(Snapshot {
                plan: plan_before,
                current: self.current,
                selected: self.selected,
            });
            if self.undo.len() > UNDO_CAP {
                self.undo.remove(0);
            }
            self.prop_undo_at = Some(now);
        }
        self.redo.clear();
        self.error = None;
    }

    fn handle_shortcuts(&mut self, ctx: &Context) {
        if self.path.is_none() || self.plan.pages.is_empty() || ctx.wants_keyboard_input() {
            return;
        }
        let (del, undo, redo) = ctx.input_mut(|i| {
            let redo = i.consume_key(Modifiers::COMMAND | Modifiers::SHIFT, Key::Z)
                || i.consume_key(Modifiers::COMMAND, Key::Y);
            let undo = !redo && i.consume_key(Modifiers::COMMAND, Key::Z);
            let del = !undo
                && !redo
                && (i.consume_key(Modifiers::NONE, Key::Delete)
                    || i.consume_key(Modifiers::NONE, Key::Backspace));
            (del, undo, redo)
        });
        if redo {
            self.redo();
        } else if undo {
            self.undo();
        } else if del {
            self.delete_selected_overlay();
        }
    }

    // ---------- navigasi & operasi halaman ----------

    fn goto_page(&mut self, idx: usize) {
        if idx < self.plan.pages.len() && idx != self.current {
            self.current = idx;
            self.selected = None;
            self.drag = None;
            self.focus_text = false;
            self.pan = Vec2::ZERO;
            self.hover_hint = None;
        }
    }

    fn set_tool(&mut self, tool: ToolMode) {
        if self.tool != tool {
            self.tool = tool;
            self.drag = None;
            self.focus_text = false;
            self.hover_hint = None;
        }
    }

    fn select_overlay(&mut self, idx: Option<usize>) {
        self.selected = idx;
        if idx.is_none() {
            self.focus_text = false;
        }
    }

    /// Putar halaman keluaran saat ini 90 derajat (searah/berlawanan jarum jam).
    /// Overlay ikut diputar agar tetap menempel pada isi halaman.
    fn rotate_current_page(&mut self, clockwise: bool) {
        let Some(pp) = self.plan.pages.get(self.current) else {
            return;
        };
        let Some(src) = self.source_for(pp) else {
            return;
        };
        let old_total = edit::norm_rotation(src.geom.rotation as i32 + pp.rotation as i32);
        let (ow, oh) = edit::display_size(src.geom.width, src.geom.height, old_total);
        let delta: u16 = if clockwise { 90 } else { 270 };
        self.begin_change();
        if let Some(pp) = self.plan.pages.get_mut(self.current) {
            for o in &mut pp.overlays {
                edit::rotate_overlay_for_page(o, ow, oh, delta);
            }
            pp.rotation = edit::norm_rotation(pp.rotation as i32 + delta as i32);
        }
        self.focus_text = false;
        self.hover_hint = None;
    }

    fn duplicate_current_page(&mut self) {
        let Some(pp) = self.plan.pages.get(self.current).cloned() else {
            return;
        };
        self.begin_change();
        let at = (self.current + 1).min(self.plan.pages.len());
        self.plan.pages.insert(at, pp);
        self.current = at;
        self.selected = None;
        self.focus_text = false;
        self.drag = None;
        self.pan = Vec2::ZERO;
        self.hover_hint = None;
    }

    fn delete_current_page(&mut self) {
        if self.plan.pages.len() <= 1 {
            self.error = Some("Dokumen harus memiliki minimal satu halaman.".into());
            return;
        }
        self.begin_change();
        if self.current < self.plan.pages.len() {
            self.plan.pages.remove(self.current);
        }
        self.current = self.current.min(self.plan.pages.len().saturating_sub(1));
        self.selected = None;
        self.focus_text = false;
        self.drag = None;
        self.pan = Vec2::ZERO;
        self.hover_hint = None;
    }

    fn move_current_page(&mut self, up: bool) {
        let len = self.plan.pages.len();
        let target = if up {
            self.current.checked_sub(1)
        } else if self.current + 1 < len {
            Some(self.current + 1)
        } else {
            None
        };
        let Some(t) = target else {
            return;
        };
        self.begin_change();
        self.plan.pages.swap(self.current, t);
        self.current = t;
        self.selected = None;
        self.focus_text = false;
        self.drag = None;
        self.hover_hint = None;
    }

    fn delete_selected_overlay(&mut self) {
        let Some(sel) = self.selected else {
            return;
        };
        let Some(pp) = self.plan.pages.get(self.current) else {
            return;
        };
        if sel >= pp.overlays.len() {
            self.selected = None;
            return;
        }
        self.begin_change();
        if let Some(pp) = self.plan.pages.get_mut(self.current) {
            pp.overlays.remove(sel);
        }
        self.selected = None;
        self.focus_text = false;
        self.drag = None;
        self.hover_hint = None;
    }

    // ---------- penambahan overlay ----------

    fn add_overlay(&mut self, overlay: Overlay) -> Option<usize> {
        self.begin_change();
        let pp = self.plan.pages.get_mut(self.current)?;
        pp.overlays.push(overlay);
        let idx = pp.overlays.len() - 1;
        self.selected = Some(idx);
        self.tool = ToolMode::Select;
        self.pages_mode = false;
        self.drag = None;
        self.hover_hint = None;
        Some(idx)
    }

    fn add_image_from_path(&mut self, path: PathBuf) {
        let (iw, ih) = match image::image_dimensions(&path) {
            Ok(d) if d.0 > 0 && d.1 > 0 => (d.0 as f32, d.1 as f32),
            Ok(_) => {
                self.error = Some(format!("Gambar tidak valid: {}", path.display()));
                return;
            }
            Err(e) => {
                self.error = Some(format!(
                    "Gambar tidak dapat dibaca: {} ({e})",
                    path.display()
                ));
                return;
            }
        };
        let (dw, dh) = self.current_display_size();
        if dw <= 1.0 || dh <= 1.0 {
            return;
        }
        let scale = ((dw * 0.45) / iw).min((dh * 0.45) / ih).max(0.001);
        let w = (iw * scale).max(24.0);
        let h = (ih * scale).max(24.0);
        let existing = self
            .plan
            .pages
            .get(self.current)
            .map(|pp| {
                pp.overlays
                    .iter()
                    .filter(|o| matches!(o.kind, OverlayKind::Image(_)))
                    .count()
            })
            .unwrap_or(0);
        let off = (existing % 5) as f32 * 14.0;
        let geom = Geom {
            cx: dw / 2.0 + off,
            cy: dh / 2.0 + off,
            w,
            h,
            rot: 0.0,
        };
        self.focus_text = false;
        self.add_overlay(Overlay {
            geom,
            opacity: 1.0,
            kind: OverlayKind::Image(ImageContent::new(path)),
        });
    }

    fn add_footer_overlay(&mut self) {
        let (dw, dh) = self.current_display_size();
        if dw <= 1.0 || dh <= 1.0 {
            return;
        }
        let total = self.plan.pages.len() as u32;
        let page_no = self.current as u32 + 1;
        let mut t = TextContent::new("Halaman {page} dari {pages}");
        t.size = 10.0;
        t.color = [90, 98, 110];
        t.align = TextAlign::Center;
        t.page_tokens = true;
        t.superscript = false;
        t.subscript = false;
        let w = (dw * 0.6).clamp(120.0, 260.0).min(dw - 16.0).max(60.0);
        let resolved = edit::resolve_tokens_now(&t.text, page_no, total);
        let h = edit::text_box_height(&resolved, w, t.size).max(8.0);
        let geom = Geom {
            cx: dw / 2.0,
            cy: (dh - 18.0 - h / 2.0).max(h / 2.0),
            w,
            h,
            rot: 0.0,
        };
        self.focus_text = true;
        self.add_overlay(Overlay {
            geom,
            opacity: 1.0,
            kind: OverlayKind::Text(t),
        });
    }

    fn add_watermark_overlay(&mut self) {
        let (dw, dh) = self.current_display_size();
        if dw <= 1.0 || dh <= 1.0 {
            return;
        }
        let mut t = TextContent::new("DRAF");
        t.size = 54.0;
        t.color = [120, 130, 145];
        t.bold = true;
        t.align = TextAlign::Center;
        t.superscript = false;
        t.subscript = false;
        let w = (dw * 0.8).clamp(120.0, 340.0).min(dw - 12.0).max(60.0);
        let h = edit::text_box_height(&t.text, w, t.size).max(20.0);
        let geom = Geom {
            cx: dw / 2.0,
            cy: dh / 2.0,
            w,
            h,
            rot: 0.0,
        };
        self.focus_text = true;
        self.add_overlay(Overlay {
            geom,
            opacity: 0.18,
            kind: OverlayKind::Text(t),
        });
    }

    fn add_shape_overlay(&mut self, kind: ShapeKind, x: f32, y: f32, w: f32, h: f32) {
        let shape = match kind {
            ShapeKind::Rect | ShapeKind::Ellipse => ShapeContent {
                kind,
                fill: Some([191, 219, 254]),
                stroke: Some([37, 99, 235]),
                stroke_width: 1.5,
            },
            ShapeKind::Line | ShapeKind::Arrow => ShapeContent {
                kind,
                fill: None,
                stroke: Some([27, 31, 36]),
                stroke_width: 2.0,
            },
        };
        self.focus_text = false;
        self.add_overlay(Overlay {
            geom: Geom::from_xy(x, y, w.max(4.0), h.max(4.0)),
            opacity: 1.0,
            kind: OverlayKind::Shape(shape),
        });
    }

    fn add_link_overlay(&mut self, x: f32, y: f32, w: f32, h: f32) {
        self.focus_text = false;
        self.add_overlay(Overlay {
            geom: Geom::from_xy(x, y, w.max(12.0), h.max(10.0)),
            opacity: 1.0,
            kind: OverlayKind::Link(LinkContent::new(LinkTarget::Uri(
                "https://contoh.com".into(),
            ))),
        });
    }

    fn add_text_overlay(&mut self, x: f32, y: f32, w: f32) {
        let (dw, dh) = self.current_display_size();
        if dw <= 1.0 || dh <= 1.0 {
            return;
        }
        let w = w.clamp(40.0, (dw - 8.0).max(40.0));
        let x = x.clamp(2.0, (dw - w - 2.0).max(2.0));
        let mut t = TextContent::new("Teks baru");
        t.superscript = false;
        t.subscript = false;
        let h = edit::text_box_height(&t.text, w, t.size).max(8.0);
        let y = y.clamp(2.0, (dh - 12.0).max(2.0));
        self.focus_text = true;
        self.add_overlay(Overlay {
            geom: Geom::from_xy(x, y, w, h),
            opacity: 1.0,
            kind: OverlayKind::Text(t),
        });
    }

    /// Klik segmen teks lama: buat kotak pengganti yang menutupi teks asli.
    fn replace_from_segment(&mut self, seg_index: usize) {
        let Some(src) = self.current_source().cloned() else {
            return;
        };
        let Some(seg) = src.segments.get(seg_index) else {
            return;
        };
        let delta = self
            .plan
            .pages
            .get(self.current)
            .map(|pp| pp.rotation)
            .unwrap_or(0);
        let overlay = replace_overlay_for_segment(&src.geom, delta, seg);
        self.focus_text = true;
        self.add_overlay(overlay);
    }

    fn replace_page(&mut self, idx: usize, page: PagePlan) {
        if idx == self.current {
            // pemanggil sudah menyimpan `page_before`; di sini hanya mengganti.
            self.plan.pages[idx] = page;
        }
    }

    fn autosize_selected(&mut self) {
        let Some(sel) = self.selected else {
            return;
        };
        let page_no = self.current as u32 + 1;
        let total = self.plan.pages.len() as u32;
        if let Some(pp) = self.plan.pages.get_mut(self.current) {
            if let Some(o) = pp.overlays.get_mut(sel) {
                autosize_overlay(o, page_no, total, true);
            }
        }
    }

    fn ensure_images(&mut self, ctx: &Context) {
        let paths: Vec<PathBuf> = self
            .plan
            .pages
            .get(self.current)
            .map(|pp| {
                pp.overlays
                    .iter()
                    .filter_map(|o| match &o.kind {
                        OverlayKind::Image(img) => Some(img.path.clone()),
                        _ => None,
                    })
                    .collect()
            })
            .unwrap_or_default();
        for path in paths {
            if self.images.contains_key(&path) {
                continue;
            }
            let entry = match image::open(&path) {
                Ok(img) => {
                    let img = if img.width() > 1000 || img.height() > 1000 {
                        img.thumbnail(1000, 1000)
                    } else {
                        img
                    };
                    let rgba = img.to_rgba8();
                    let ci = egui::ColorImage::from_rgba_unmultiplied(
                        [rgba.width() as usize, rgba.height() as usize],
                        rgba.as_raw(),
                    );
                    let mut h = std::collections::hash_map::DefaultHasher::new();
                    std::hash::Hash::hash(&path, &mut h);
                    let name = format!("ed-img-{:x}", std::hash::Hasher::finish(&h));
                    Ok(ctx.load_texture(name, ci, egui::TextureOptions::LINEAR))
                }
                Err(e) => Err(format!("Gagal membaca gambar: {e}")),
            };
            self.images.insert(path, entry);
        }
    }

    fn pick_and_open(&mut self, ctx: &Context) {
        if let Some(path) = rfd::FileDialog::new()
            .add_filter("PDF", &["pdf"])
            .pick_file()
        {
            self.open(ctx, path);
        }
    }

    /// Validasi cepat sebelum mengirim job; error menunjuk halaman/overlay yang bermasalah.
    fn build_export_spec(&mut self) -> Option<JobSpec> {
        let Some(input) = self.path.clone() else {
            self.error = Some("Buka PDF terlebih dahulu sebelum menyimpan.".into());
            return None;
        };
        if let Err((page_idx, overlay_idx, msg)) = validate_plan(&self.plan) {
            if page_idx < self.plan.pages.len() {
                self.current = page_idx;
                self.selected = overlay_idx;
                self.pan = Vec2::ZERO;
                self.drag = None;
                self.focus_text = false;
            }
            self.error = Some(msg);
            return None;
        }
        self.error = None;
        let stem = input
            .file_stem()
            .map(|s| s.to_string_lossy().to_string())
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| "dokumen".into());
        let out = input.with_file_name(format!("{stem}_edit.pdf"));
        Some(JobSpec::EditDocument {
            input,
            out,
            plan: self.plan.clone(),
        })
    }

    /// Satu frame ruang kerja editor. Mengembalikan `JobSpec::EditDocument` saat tombol simpan ditekan.
    pub fn show(
        &mut self,
        ui: &mut egui::Ui,
        p: &Palette,
        actions: &mut Vec<ContentAction>,
        destination: impl FnOnce(&mut egui::Ui, &mut Vec<ContentAction>),
    ) -> Option<JobSpec> {
        let rect = ui.available_rect_before_wrap();
        if rect.width() < 80.0 || rect.height() < 80.0 {
            return None;
        }
        ui.allocate_rect(rect, egui::Sense::hover());
        let ctx = ui.ctx().clone();
        self.poll_load();
        if self.load_rx.is_some() {
            ctx.request_repaint_after(Duration::from_millis(120));
        }
        self.poll_render(&ctx);
        if self.preview.pending.is_some() {
            ctx.request_repaint_after(Duration::from_millis(120));
        }
        self.handle_shortcuts(&ctx);

        let loaded = !self.sources.is_empty() && !self.plan.pages.is_empty();
        if !loaded {
            self.hover_hint = None;
            self.drag = None;
            self.last_canvas = None;
        }
        if loaded {
            self.ensure_images(&ctx);
        }

        // latar & pembagian zona
        ui.painter().rect_filled(rect, 0.0, p.surface);
        let toolbar_rect = Rect::from_min_size(rect.min, egui::vec2(rect.width(), TOOLBAR_H));
        let body = Rect::from_min_max(egui::pos2(rect.left(), toolbar_rect.bottom()), rect.max);
        let right_w_pref: f32 = if rect.width() >= 1000.0 {
            232.0
        } else if rect.width() >= 760.0 {
            212.0
        } else {
            184.0
        };
        let left_w_pref: f32 = if rect.width() >= 900.0 {
            196.0
        } else if rect.width() >= 720.0 {
            160.0
        } else {
            128.0
        };
        let avail_for_panels = (rect.width() - RAIL_W - 110.0).max(200.0);
        let right_w = right_w_pref.min((avail_for_panels - 100.0).max(140.0));
        let left_w = left_w_pref.min((avail_for_panels - right_w).max(96.0));
        let rail_rect = Rect::from_min_size(body.min, egui::vec2(RAIL_W, body.height()));
        let left_rect = Rect::from_min_size(
            egui::pos2(rail_rect.right(), body.top()),
            egui::vec2(left_w, body.height()),
        );
        let right_rect =
            Rect::from_min_max(egui::pos2(body.right() - right_w, body.top()), body.max);
        let center_rect = Rect::from_min_max(
            egui::pos2(left_rect.right(), body.top()),
            egui::pos2(right_rect.left(), body.bottom()),
        );
        let painter = ui.painter();
        painter.rect_filled(toolbar_rect, 0.0, p.surface);
        painter.rect_filled(rail_rect, 0.0, p.surface_alt);
        painter.rect_filled(left_rect, 0.0, p.surface);
        painter.rect_filled(right_rect, 0.0, p.surface);
        painter.rect_filled(center_rect, 0.0, p.editor_canvas);

        let mut save_clicked = false;
        self.show_toolbar(ui, toolbar_rect, p, &mut save_clicked);
        self.show_rail(ui, rail_rect, p, actions, &mut save_clicked);
        if loaded {
            self.show_left_panel(ui, left_rect, p, actions);
        } else {
            self.show_left_empty(ui, left_rect, p);
        }
        self.show_canvas(ui, center_rect, p, &ctx);

        // area tujuan ekspor di bawah panel properti; jangan pernah menutupi panel properti
        let dest_h = DEST_H.min((right_rect.height() - 120.0).max(0.0));
        let show_dest = dest_h >= 64.0;
        let dest_top = right_rect.bottom() - if show_dest { dest_h } else { 0.0 };
        let props_rect =
            Rect::from_min_max(right_rect.min, egui::pos2(right_rect.right(), dest_top));
        if loaded {
            self.show_properties(ui, props_rect, p);
        } else {
            self.show_right_empty(ui, props_rect, p);
        }
        if show_dest {
            let dest_rect = Rect::from_min_max(
                egui::pos2(right_rect.left() + 8.0, dest_top + 8.0),
                egui::pos2(right_rect.right() - 8.0, right_rect.bottom() - 8.0),
            );
            let dest_painter = ui.painter().with_clip_rect(rect);
            dest_painter.line_segment(
                [
                    egui::pos2(right_rect.left(), dest_top),
                    egui::pos2(right_rect.right(), dest_top),
                ],
                egui::Stroke::new(1.0_f32, p.border),
            );
            ui.scope_builder(
                egui::UiBuilder::new()
                    .id_salt("ed-dest-region")
                    .max_rect(dest_rect)
                    .layout(egui::Layout::top_down(egui::Align::Min)),
                |ui| {
                    ui.set_clip_rect(dest_rect);
                    destination(ui, actions);
                },
            );
        }

        // garis pemisah & bingkai digambar terakhir agar tidak tertutup konten
        let border = egui::Stroke::new(1.0_f32, p.border);
        let top = ui.painter().with_clip_rect(rect);
        top.line_segment(
            [
                egui::pos2(rect.left(), toolbar_rect.bottom()),
                egui::pos2(rect.right(), toolbar_rect.bottom()),
            ],
            border,
        );
        for x in [rail_rect.right(), left_rect.right(), right_rect.left()] {
            top.line_segment(
                [egui::pos2(x, body.top()), egui::pos2(x, body.bottom())],
                border,
            );
        }
        top.rect_stroke(rect, 0.0, border, egui::StrokeKind::Inside);

        if save_clicked {
            if let Some(spec) = self.build_export_spec() {
                return Some(spec);
            }
        }
        None
    }
}

// ---------- fungsi murni (dipakai UI & tes) ----------

pub(super) fn child_ui(
    ui: &mut egui::Ui,
    rect: Rect,
    layout: egui::Layout,
    add: impl FnOnce(&mut egui::Ui),
) {
    ui.scope_builder(egui::UiBuilder::new().max_rect(rect).layout(layout), |ui| {
        ui.set_clip_rect(rect);
        add(ui);
    });
}

/// Render satu halaman sumber lewat PDFium lalu putar bitmap sebesar `delta` (searah jarum jam).
fn render_page(
    path: &std::path::Path,
    source_page: u32,
    target_w: i32,
    target_h: i32,
    delta: u16,
) -> Result<egui::ColorImage, String> {
    crate::render::with_pdfium(|pdfium| {
        use pdfium_render::prelude::PdfRenderConfig;
        let doc = pdfium
            .load_pdf_from_file(path, None)
            .map_err(|e| format!("Gagal memuat pratinjau di PDFium: {e}"))?;
        let pages = doc.pages();
        let idx = source_page
            .checked_sub(1)
            .ok_or_else(|| "Nomor halaman pratinjau tidak valid.".to_string())?;
        let page = pages
            .get(idx as u16)
            .map_err(|e| format!("Halaman pratinjau {source_page}: {e}"))?;
        let bitmap = page
            .render_with_config(&PdfRenderConfig::new().set_target_size(target_w, target_h))
            .map_err(|e| e.to_string())?;
        let img = image::DynamicImage::ImageRgba8(bitmap.as_image().to_rgba8());
        let img = match edit::norm_rotation(delta as i32) {
            90 => img.rotate90(),
            180 => img.rotate180(),
            270 => img.rotate270(),
            _ => img,
        };
        let rgba = img.to_rgba8();
        Ok(egui::ColorImage::from_rgba_unmultiplied(
            [rgba.width() as usize, rgba.height() as usize],
            rgba.as_raw(),
        ))
    })
}

/// Ubah tinggi overlay teks dengan menjaga tepi atas (dalam kerangka lokal kotak) tetap.
pub(super) fn resize_keep_top(o: &mut Overlay, need: f32, exact: bool) {
    let h = o.geom.h;
    if !exact && need <= h + 0.01 {
        return;
    }
    let target = need.max(8.0);
    if (target - h).abs() < 0.01 {
        return;
    }
    let delta = target - h;
    let r = o.geom.rot.to_radians();
    let (s, c) = r.sin_cos();
    o.geom.cx += -delta / 2.0 * s;
    o.geom.cy += delta / 2.0 * c;
    o.geom.h = target;
}

/// Sesuaikan tinggi overlay teks (atau minimum tinggi kotak pengganti) agar teks muat.
pub(super) fn autosize_overlay(o: &mut Overlay, page_no: u32, total: u32, exact: bool) {
    match &mut o.kind {
        OverlayKind::Text(t) => {
            let resolved = if t.page_tokens {
                edit::resolve_tokens_now(&t.text, page_no, total)
            } else {
                t.text.clone()
            };
            let need = edit::text_box_height_layout(
                &resolved,
                o.geom.w,
                t.size,
                t.line_spacing,
                t.list,
            )
            .max(8.0);
            resize_keep_top(o, need, exact);
        }
        OverlayKind::Replace(r) => {
            let need = edit::text_box_height_layout(
                &r.text,
                o.geom.w,
                r.size,
                r.line_spacing,
                r.list,
            )
            .max(8.0);
            resize_keep_top(o, need, false);
        }
        _ => {}
    }
}

/// Overlay pengganti dari satu segmen teks lama pada halaman (koordinat tampilan).
pub(super) fn replace_overlay_for_segment(
    geom: &edit::PageGeomInfo,
    page_rotation: u16,
    seg: &edit::TextSegmentInfo,
) -> Overlay {
    let total = edit::norm_rotation(geom.rotation as i32 + page_rotation as i32);
    let d = edit::user_rect_to_display(
        seg.rect[0],
        seg.rect[1],
        seg.rect[2],
        seg.rect[3],
        geom.width,
        geom.height,
        total,
    );
    let size = seg.size.clamp(4.0, 400.0);
    let d_left = d[0].min(d[2]);
    let d_top = d[1].min(d[3]);
    let d_w = (d[2] - d[0]).abs();
    let d_h = (d[3] - d[1]).abs();
    let approx = edit::text_approx_width(&seg.text, size);
    let w = (d_w + 6.0).max(approx + 12.0).max(24.0);
    let h = (d_h + 6.0)
        .max(edit::text_box_height(&seg.text, w, size))
        .max(10.0);
    let font = if seg.mono {
        PdfFont::Mono
    } else if seg.serif {
        PdfFont::Serif
    } else {
        PdfFont::Sans
    };
    let mut r = ReplaceContent::new(seg.text.clone());
    r.font = font;
    r.size = size;
    r.color = seg.color;
    r.bold = seg.bold;
    r.italic = seg.italic;
    r.align = TextAlign::Left;
    Overlay {
        geom: Geom::from_xy(d_left, d_top - 1.0, w, h),
        opacity: 1.0,
        kind: OverlayKind::Replace(r),
    }
}

/// Validasi rencana sebelum ekspor; error membawa indeks halaman & overlay yang bermasalah.
pub(super) fn validate_plan(plan: &EditPlan) -> Result<(), (usize, Option<usize>, String)> {
    if plan.pages.is_empty() {
        return Err((
            0,
            None,
            "Dokumen belum memiliki halaman untuk disimpan.".into(),
        ));
    }
    let total = plan.pages.len() as u32;
    for (pi, pp) in plan.pages.iter().enumerate() {
        for (oi, o) in pp.overlays.iter().enumerate() {
            let pno = pi + 1;
            match &o.kind {
                OverlayKind::Text(t) => {
                    if t.text.trim().is_empty() {
                        return Err((
                            pi,
                            Some(oi),
                            format!("Teks pada halaman {pno} masih kosong."),
                        ));
                    }
                    if !(4.0..=400.0).contains(&t.size) {
                        return Err((
                            pi,
                            Some(oi),
                            format!("Ukuran teks halaman {pno} tidak valid."),
                        ));
                    }
                }
                OverlayKind::Replace(r) => {
                    if r.text.trim().is_empty() {
                        return Err((
                            pi,
                            Some(oi),
                            format!(
                                "Teks pengganti pada halaman {pno} masih kosong. Hapus kotak jika ingin mengosongkan area."
                            ),
                        ));
                    }
                    if !(4.0..=400.0).contains(&r.size) {
                        return Err((
                            pi,
                            Some(oi),
                            format!("Ukuran teks pengganti halaman {pno} tidak valid."),
                        ));
                    }
                }
                OverlayKind::Image(img) => {
                    if !img.path.is_file() {
                        return Err((
                            pi,
                            Some(oi),
                            format!(
                                "Gambar untuk halaman {pno} tidak ditemukan: {}",
                                img.path.display()
                            ),
                        ));
                    }
                }
                OverlayKind::Link(l) => match &l.target {
                    LinkTarget::Uri(u) if u.trim().is_empty() => {
                        return Err((
                            pi,
                            Some(oi),
                            format!("Tautan pada halaman {pno} belum memiliki URI."),
                        ));
                    }
                    LinkTarget::Page(n) if *n == 0 || *n > total => {
                        return Err((
                            pi,
                            Some(oi),
                            format!(
                                "Halaman tujuan tautan di halaman {pno} di luar rentang 1-{total}."
                            ),
                        ));
                    }
                    _ => {}
                },
                OverlayKind::Shape(_) => {}
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn geom_info(page: u32, rot: u16) -> edit::PageGeomInfo {
        edit::PageGeomInfo {
            source_page: page,
            rotation: rot,
            box_x: 0.0,
            box_y: 0.0,
            width: 300.0,
            height: 400.0,
        }
    }

    fn seg(text: &str, rect: [f32; 4]) -> edit::TextSegmentInfo {
        edit::TextSegmentInfo {
            rect,
            text: text.into(),
            size: 20.0,
            bold: false,
            italic: false,
            serif: false,
            mono: false,
            color: [10, 20, 30],
        }
    }

    fn editor_with(pages: Vec<(PagePlan, SourcePage)>) -> Editor {
        let mut e = Editor::default();
        e.path = Some(PathBuf::from("C:/tmp/contoh.pdf"));
        for (pp, src) in pages {
            e.plan.pages.push(pp);
            e.sources.push(src);
        }
        e
    }

    fn page(n: u32, overlays: Vec<Overlay>) -> PagePlan {
        PagePlan {
            source_page: n,
            rotation: 0,
            overlays,
        }
    }

    fn text_overlay(x: f32, y: f32, text: &str) -> Overlay {
        let mut tc = TextContent::new(text);
        tc.superscript = false;
        tc.subscript = false;
        Overlay {
            geom: Geom::from_xy(x, y, 120.0, 30.0),
            opacity: 1.0,
            kind: OverlayKind::Text(tc),
        }
    }

    #[test]
    fn default_state_is_empty_and_export_needs_document() {
        let mut e = Editor::default();
        assert!(e.plan.pages.is_empty());
        assert!(e.build_export_spec().is_none());
        assert!(e.error.is_some());
        assert!(validate_plan(&e.plan).is_err());
    }

    #[test]
    fn rotate_page_moves_overlays_and_roundtrips_with_undo() {
        let mut e = editor_with(vec![(
            page(1, vec![text_overlay(10.0, 20.0, "Halo")]),
            SourcePage {
                geom: geom_info(1, 0),
                segments: vec![],
            },
        )]);
        // kotak 120x30 di (10,20): pusat (70,35)
        assert_eq!(e.current_total_rotation(), 0);
        e.rotate_current_page(true);
        let pp = &e.plan.pages[0];
        assert_eq!(pp.rotation, 90);
        assert_eq!(e.current_total_rotation(), 90);
        // rotasi halaman 90: pusat (x,y) -> (400-y, x) = (365, 70)
        let g = pp.overlays[0].geom;
        assert!(
            (g.cx - 365.0).abs() < 0.01 && (g.cy - 70.0).abs() < 0.01,
            "{g:?}"
        );
        assert!((g.rot - 90.0).abs() < 0.01);
        let (dw, dh) = e.current_display_size();
        assert!((dw - 400.0).abs() < 0.01 && (dh - 300.0).abs() < 0.01);
        e.rotate_current_page(false);
        let g2 = e.plan.pages[0].overlays[0].geom;
        assert!(
            (g2.cx - 70.0).abs() < 0.01 && (g2.cy - 35.0).abs() < 0.01,
            "{g2:?}"
        );
        assert!((g2.rot - 0.0).abs() < 0.01);
        assert_eq!(e.plan.pages[0].rotation, 0);
        // undo mengembalikan rotasi 90 (sebelum rotasi balik)
        e.undo();
        assert_eq!(e.plan.pages[0].rotation, 90);
        e.undo();
        assert_eq!(e.plan.pages[0].rotation, 0);
        assert!((e.plan.pages[0].overlays[0].geom.cx - 70.0).abs() < 0.01);
        e.redo();
        assert_eq!(e.plan.pages[0].rotation, 90);
    }

    #[test]
    fn page_duplicate_delete_reorder_and_single_page_guard() {
        let mut e = editor_with(vec![
            (
                page(1, vec![text_overlay(10.0, 10.0, "A")]),
                SourcePage {
                    geom: geom_info(1, 0),
                    segments: vec![],
                },
            ),
            (
                page(2, vec![]),
                SourcePage {
                    geom: geom_info(2, 0),
                    segments: vec![],
                },
            ),
        ]);
        e.current = 0;
        e.duplicate_current_page();
        assert_eq!(e.plan.pages.len(), 3);
        assert_eq!(e.current, 1);
        assert_eq!(e.plan.pages[1].source_page, 1);
        assert_eq!(e.plan.pages[1].overlays.len(), 1);
        assert!(e.selected.is_none());
        // naik/turun
        e.move_current_page(false);
        assert_eq!(e.current, 2);
        assert_eq!(e.plan.pages[2].source_page, 1);
        e.move_current_page(true);
        assert_eq!(e.current, 1);
        // hapus halaman saat ini
        e.delete_current_page();
        assert_eq!(e.plan.pages.len(), 2);
        assert_eq!(e.current, 1);
        assert_eq!(e.plan.pages[0].source_page, 1);
        assert_eq!(e.plan.pages[1].source_page, 2);
        // tersisa satu halaman: tidak boleh dihapus
        e.delete_current_page();
        assert_eq!(e.plan.pages.len(), 1);
        e.delete_current_page();
        assert_eq!(e.plan.pages.len(), 1);
        assert!(e.error.as_deref().unwrap_or("").contains("minimal satu"));
        // undo memulihkan halaman yang dihapus
        e.undo();
        assert_eq!(e.plan.pages.len(), 2);
    }

    #[test]
    fn undo_redo_caps_history_and_restores_selection() {
        let mut e = editor_with(vec![(
            page(1, vec![]),
            SourcePage {
                geom: geom_info(1, 0),
                segments: vec![],
            },
        )]);
        for i in 0..(UNDO_CAP + 8) {
            e.begin_change();
            e.plan.pages[0]
                .overlays
                .push(text_overlay(i as f32, 10.0, "X"));
        }
        assert_eq!(e.undo.len(), UNDO_CAP);
        assert_eq!(e.plan.pages[0].overlays.len(), UNDO_CAP + 8);
        for _ in 0..UNDO_CAP {
            e.undo();
        }
        assert_eq!(e.plan.pages[0].overlays.len(), 8);
        assert!(e.undo.is_empty());
        for _ in 0..UNDO_CAP {
            e.redo();
        }
        assert_eq!(e.plan.pages[0].overlays.len(), UNDO_CAP + 8);
        assert!(e.redo.is_empty());
    }

    #[test]
    fn add_overlay_selects_and_tool_returns_to_select() {
        let mut e = editor_with(vec![(
            page(1, vec![]),
            SourcePage {
                geom: geom_info(1, 0),
                segments: vec![seg("Hello 1", [50.0, 300.0, 120.0, 315.0])],
            },
        )]);
        e.tool = ToolMode::Text;
        let idx = e.add_overlay(text_overlay(10.0, 10.0, "Baru")).unwrap();
        assert_eq!(idx, 0);
        assert_eq!(e.selected, Some(0));
        assert_eq!(e.tool, ToolMode::Select);
        e.replace_from_segment(0);
        assert_eq!(e.selected, Some(1));
        match &e.plan.pages[0].overlays[1].kind {
            OverlayKind::Replace(r) => {
                assert_eq!(r.text, "Hello 1");
                assert_eq!(r.size, 20.0);
                assert_eq!(r.color, [10, 20, 30]);
                assert_eq!(r.bg, [255, 255, 255]);
                assert_eq!(r.font, PdfFont::Sans);
            }
            other => panic!("harus Replace, dapat {other:?}"),
        }
        // kotak pengganti menutupi teks lama pada tampilan (user rect y 300..315 -> tampilan y 85..100)
        let g = e.plan.pages[0].overlays[1].geom;
        assert!(g.x0() <= 50.0 && g.x1() >= 120.0, "{g:?}");
        assert!(g.y0() <= 400.0 - 315.0 && g.y1() >= 400.0 - 300.0, "{g:?}");
        // hapus overlay terpilih
        e.delete_selected_overlay();
        assert_eq!(e.plan.pages[0].overlays.len(), 1);
        assert!(e.selected.is_none());
    }

    #[test]
    fn segment_replace_follows_rotated_page_and_keeps_text_size() {
        // sumber /Rotate 90, halaman belum diputar tambahan: total = 90
        let geom = geom_info(1, 90);
        let s = seg("Judul", [50.0, 300.0, 110.0, 315.0]);
        let o = replace_overlay_for_segment(&geom, 0, &s);
        let OverlayKind::Replace(r) = &o.kind else {
            panic!("harus Replace");
        };
        assert_eq!(r.text, "Judul");
        // user (50,300) -> tampilan (uy, ux) = (300, 50) pada halaman 400x300
        let d = edit::user_rect_to_display(50.0, 300.0, 110.0, 315.0, 300.0, 400.0, 90);
        assert!(
            o.geom.x0() <= d[0] + 0.01 && o.geom.x1() >= d[2] - 0.01,
            "{:?} {d:?}",
            o.geom
        );
        assert!(
            o.geom.y0() <= d[1] + 0.01 && o.geom.y1() >= d[3] - 0.01,
            "{:?} {d:?}",
            o.geom
        );
        // teks tidak boleh terpotong (lebar kotak >= perkiraan lebar teks + 12)
        assert!(o.geom.w >= edit::text_approx_width("Judul", 20.0) + 12.0 - 0.01);
        assert!(o.geom.h >= edit::text_box_height("Judul", o.geom.w, 20.0) - 0.01);
        // setelah halaman diputar tambahan 90 (total 180), kotak ikut dihitung ulang
        let geom180 = geom_info(1, 90);
        let o2 = replace_overlay_for_segment(&geom180, 90, &s);
        let d2 = edit::user_rect_to_display(50.0, 300.0, 110.0, 315.0, 300.0, 400.0, 180);
        assert!(
            o2.geom.x0() <= d2[0] + 0.01 && o2.geom.x1() >= d2[2] - 0.01,
            "{:?} {d2:?}",
            o2.geom
        );
        // font flags
        let mut mono = s.clone();
        mono.mono = true;
        mono.bold = true;
        let o3 = replace_overlay_for_segment(&geom, 0, &mono);
        let OverlayKind::Replace(r3) = &o3.kind else {
            panic!()
        };
        assert_eq!(r3.font, PdfFont::Mono);
        assert!(r3.bold);
    }

    #[test]
    fn autosize_text_preserves_top_edge_and_replace_only_grows() {
        let mut tc = TextContent::new("satu dua tiga empat lima enam tujuh delapan");
        tc.superscript = false;
        tc.subscript = false;
        let mut o = Overlay {
            geom: Geom::from_xy(40.0, 60.0, 100.0, 12.0),
            opacity: 1.0,
            kind: OverlayKind::Text(tc),
        };
        let top = o.geom.y0();
        let left = o.geom.x0();
        autosize_overlay(&mut o, 1, 1, true);
        assert!(o.geom.h > 12.0);
        assert!((o.geom.y0() - top).abs() < 0.01, "tepi atas tetap");
        assert!((o.geom.x0() - left).abs() < 0.01);
        assert!(
            (o.geom.h
                - edit::text_box_height(
                    "satu dua tiga empat lima enam tujuh delapan",
                    100.0,
                    18.0
                ))
            .abs()
                < 0.01
        );
        // rotasi 90: tepi atas lokal tetap (dicek dengan titik lokal (0,-h/2) yang dipetakan konsisten)
        let mut r = o.clone();
        r.geom.rot = 90.0;
        let before = r.geom.local_to_page(0.0, -r.geom.h / 2.0);
        let (r, b) = (&mut r, before);
        let kind = r.kind.clone();
        let mut tc = TextContent::new("x");
        tc.superscript = false;
        tc.subscript = false;
        r.kind = OverlayKind::Text(tc);
        autosize_overlay(r, 1, 1, true);
        // tinggi menyusut karena teks pendek; tepi atas lokal tetap
        let after = r.geom.local_to_page(0.0, -r.geom.h / 2.0);
        assert!(
            (after.0 - b.0).abs() < 0.01 && (after.1 - b.1).abs() < 0.01,
            "{after:?} vs {b:?}"
        );
        r.kind = kind;
        // Replace: tinggi kotak besar tidak menyusut, hanya tumbuh bila teks butuh
        let mut rep = Overlay {
            geom: Geom::from_xy(20.0, 20.0, 100.0, 60.0),
            opacity: 1.0,
            kind: OverlayKind::Replace(ReplaceContent::new("pendek")),
        };
        autosize_overlay(&mut rep, 1, 1, true);
        assert!((rep.geom.h - 60.0).abs() < 0.01);
        let top = rep.geom.y0();
        if let OverlayKind::Replace(rc) = &mut rep.kind {
            rc.text = "kata ".repeat(40);
        }
        autosize_overlay(&mut rep, 1, 1, true);
        assert!(rep.geom.h > 60.0);
        assert!((rep.geom.y0() - top).abs() < 0.01);
    }

    #[test]
    fn footer_watermark_and_image_overlays_are_created_in_display_space() {
        let mut e = editor_with(vec![(
            page(1, vec![]),
            SourcePage {
                geom: geom_info(1, 0),
                segments: vec![],
            },
        )]);
        e.add_footer_overlay();
        let f = &e.plan.pages[0].overlays[0];
        let OverlayKind::Text(t) = &f.kind else {
            panic!()
        };
        assert!(t.page_tokens);
        assert!(t.text.contains("{page}") && t.text.contains("{pages}"));
        assert!(f.geom.y1() <= 400.0 && f.geom.y1() >= 380.0, "{:?}", f.geom);
        e.add_watermark_overlay();
        let w = &e.plan.pages[0].overlays[1];
        assert!(w.opacity < 0.5);
        let OverlayKind::Text(wt) = &w.kind else {
            panic!()
        };
        assert!(wt.size > 30.0);
        assert!((w.geom.cx - 150.0).abs() < 0.01);
        // gambar: file valid
        let dir = std::env::temp_dir().join(format!("pdfstudio_ui_img_{}", std::process::id()));
        let _ = std::fs::create_dir_all(&dir);
        let png = dir.join("img.png");
        image::RgbImage::from_pixel(40, 20, image::Rgb([200, 30, 30]))
            .save(&png)
            .unwrap();
        e.add_image_from_path(png.clone());
        let img = e.plan.pages[0].overlays.last().unwrap();
        assert!(matches!(img.kind, OverlayKind::Image(_)));
        // 45% dari 300 = 135 lebar, rasio 2:1 -> tinggi 67.5
        assert!(
            (img.geom.w - 135.0).abs() < 0.1 && (img.geom.h - 67.5).abs() < 0.1,
            "{:?}",
            img.geom
        );
        assert!(validate_plan(&e.plan).is_ok());
        // file tidak ada -> error validasi & tidak menambah overlay
        let before = e.plan.pages[0].overlays.len();
        e.add_image_from_path(dir.join("hilang.png"));
        assert_eq!(e.plan.pages[0].overlays.len(), before);
        assert!(e
            .error
            .as_deref()
            .unwrap_or("")
            .contains("tidak dapat dibaca"));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn validate_plan_marks_offending_page_and_overlay() {
        let mut plan = EditPlan {
            pages: vec![
                page(1, vec![text_overlay(10.0, 10.0, "ok")]),
                page(
                    2,
                    vec![
                        text_overlay(10.0, 10.0, "   "),
                        Overlay {
                            geom: Geom::from_xy(10.0, 10.0, 100.0, 20.0),
                            opacity: 1.0,
                            kind: OverlayKind::Link(LinkContent::new(LinkTarget::Uri(
                                "".into(),
                            ))),
                        },
                    ],
                ),
            ],
        };
        let (pi, oi, msg) = validate_plan(&plan).unwrap_err();
        assert_eq!((pi, oi), (1, Some(0)));
        assert!(msg.contains("kosong"), "{msg}");
        plan.pages[1].overlays[0] = text_overlay(10.0, 10.0, "terisi");
        let (pi, oi, msg) = validate_plan(&plan).unwrap_err();
        assert_eq!((pi, oi), (1, Some(1)));
        assert!(msg.contains("URI"), "{msg}");
        plan.pages[1].overlays[1] = Overlay {
            geom: Geom::from_xy(10.0, 10.0, 100.0, 20.0),
            opacity: 1.0,
            kind: OverlayKind::Link(LinkContent::new(LinkTarget::Page(3))),
        };
        let (pi, oi, msg) = validate_plan(&plan).unwrap_err();
        assert_eq!((pi, oi), (1, Some(1)));
        assert!(msg.contains("rentang 1-2"), "{msg}");
        plan.pages[1].overlays[1] = Overlay {
            geom: Geom::from_xy(10.0, 10.0, 100.0, 20.0),
            opacity: 1.0,
            kind: OverlayKind::Image(ImageContent::new(PathBuf::from("C:/tidak/ada.png"))),
        };
        let (_, _, msg) = validate_plan(&plan).unwrap_err();
        assert!(msg.contains("tidak ditemukan"), "{msg}");
        plan.pages[1].overlays.pop();
        assert!(validate_plan(&plan).is_ok());
    }

    #[test]
    fn build_export_spec_reports_error_and_jumps_to_page() {
        let mut e = editor_with(vec![
            (
                page(1, vec![text_overlay(10.0, 10.0, "ok")]),
                SourcePage {
                    geom: geom_info(1, 0),
                    segments: vec![],
                },
            ),
            (
                page(
                    2,
                    vec![
                        text_overlay(10.0, 10.0, "isi"),
                        text_overlay(10.0, 10.0, ""),
                    ],
                ),
                SourcePage {
                    geom: geom_info(2, 0),
                    segments: vec![],
                },
            ),
        ]);
        e.current = 0;
        assert!(e.build_export_spec().is_none());
        assert_eq!(e.current, 1);
        assert_eq!(e.selected, Some(1));
        let err = e.error.clone().unwrap();
        assert!(err.contains("halaman 2") && err.contains("kosong"), "{err}");
        // perbaiki teks -> spec terkirim dengan nama *_edit.pdf
        if let Some(pp) = e.plan.pages.get_mut(1) {
            if let OverlayKind::Text(t) = &mut pp.overlays[1].kind {
                t.text = "diperbaiki".into();
            }
        }
        let spec = e.build_export_spec().expect("spec valid");
        match spec {
            JobSpec::EditDocument { input, out, plan } => {
                assert_eq!(input, PathBuf::from("C:/tmp/contoh.pdf"));
                assert_eq!(out, PathBuf::from("C:/tmp/contoh_edit.pdf"));
                assert_eq!(plan.pages.len(), 2);
            }
            _ => panic!("harus EditDocument"),
        }
        assert!(e.error.is_none());
    }

    #[test]
    fn preview_orientation_rotation_is_clockwise() {
        let img = image::RgbaImage::from_raw(2, 1, vec![255, 0, 0, 255, 0, 0, 255, 255]).unwrap();
        let dynimg = image::DynamicImage::ImageRgba8(img);
        let r = dynimg.rotate90().to_rgba8();
        assert_eq!((r.width(), r.height()), (1, 2));
        // kiri (merah) menjadi atas, kanan (biru) menjadi bawah
        assert_eq!(r.get_pixel(0, 0).0, [255, 0, 0, 255]);
        assert_eq!(r.get_pixel(0, 1).0, [0, 0, 255, 255]);
        let dynimg = image::DynamicImage::ImageRgba8(
            image::RgbaImage::from_raw(2, 1, vec![255, 0, 0, 255, 0, 0, 255, 255]).unwrap(),
        );
        let r270 = dynimg.rotate270().to_rgba8();
        assert_eq!((r270.width(), r270.height()), (1, 2));
        // rotasi 270 searah = 90 berlawanan: kiri (merah) menjadi bawah
        assert_eq!(r270.get_pixel(0, 1).0, [255, 0, 0, 255]);
        assert_eq!(r270.get_pixel(0, 0).0, [0, 0, 255, 255]);
    }

    #[test]
    fn prop_change_coalesces_and_shapes_can_be_edited_without_losing_undo() {
        let mut e = editor_with(vec![(
            page(1, vec![text_overlay(10.0, 10.0, "A")]),
            SourcePage {
                geom: geom_info(1, 0),
                segments: vec![],
            },
        )]);
        e.selected = Some(0);
        let before = e.plan.pages[0].clone();
        e.plan.pages[0].overlays[0].geom.w = 150.0;
        e.record_prop_change(before.clone());
        assert_eq!(e.undo.len(), 1);
        // perubahan kedua dalam 1,2 dtk digabung (tidak menambah snapshot)
        let before2 = e.plan.pages[0].clone();
        e.plan.pages[0].overlays[0].geom.w = 180.0;
        e.record_prop_change(before2);
        assert_eq!(e.undo.len(), 1);
        e.undo();
        assert!((e.plan.pages[0].overlays[0].geom.w - 120.0).abs() < 0.01);
        // seleksi overlay di halaman yang sama tetap valid
        assert_eq!(e.selected, Some(0));
    }
}
