// Kanvas editor: render pratinjau halaman PDFium + overlay vektor, hit-testing,
// pembuatan/pemindahan/ubah-ukuran/rotasi overlay, pemilihan segmen teks lama,
// pan/zoom, serta status strip.
use super::*;
use crate::edit::{self, Geom, LinkTarget, Overlay, OverlayKind, PdfFont, ShapeKind, TextAlign};
use crate::ui::components::button::UiButton;
use crate::ui::fonts::{self, font, rich, size, Weight};
use crate::ui::icons::{paint_icon, Icon};
use crate::ui::theme::Palette;
use eframe::egui::{
    self, Align, Color32, Context, CornerRadius, CursorIcon, FontFamily, FontId, Label, Layout,
    Painter, Pos2, Rect, Sense, Shape, Stroke, StrokeKind, Ui, Vec2,
};
use std::sync::Arc;

#[derive(Clone, Copy, Debug)]
pub(super) struct CanvasLayout {
    pub canvas: Rect,
    pub page: Rect,
    pub scale: f32,
    pub dw: f32,
    pub dh: f32,
}

impl CanvasLayout {
    pub fn page_to_screen(&self, x: f32, y: f32) -> Pos2 {
        egui::pos2(
            self.page.min.x + x * self.scale,
            self.page.min.y + y * self.scale,
        )
    }

    pub fn screen_to_page(&self, pos: Pos2) -> (f32, f32) {
        (
            (pos.x - self.page.min.x) / self.scale,
            (pos.y - self.page.min.y) / self.scale,
        )
    }

    pub fn corners_screen(&self, g: &Geom) -> [Pos2; 4] {
        g.corners().map(|(x, y)| self.page_to_screen(x, y))
    }

    pub fn rotate_handle(&self, g: &Geom) -> Pos2 {
        let off = 24.0 / self.scale.max(0.001);
        let (px, py) = g.local_to_page(0.0, -g.h / 2.0 - off);
        self.page_to_screen(px, py)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Hit {
    None,
    Move(usize),
    Resize(usize, usize),
    Rotate(usize),
    Segment(usize),
}

impl Editor {
    pub(super) fn overlay(&self, idx: usize) -> Option<&Overlay> {
        self.plan.pages.get(self.current)?.overlays.get(idx)
    }

    pub(super) fn overlay_mut(&mut self, idx: usize) -> Option<&mut Overlay> {
        self.plan.pages.get_mut(self.current)?.overlays.get_mut(idx)
    }

    /// Hitung tata letak halaman di kanvas (fit + zoom + pan ter-clamp).
    fn compute_layout(&mut self, canvas: Rect) -> Option<CanvasLayout> {
        let (dw, dh) = self.current_display_size();
        if dw <= 1.0 || dh <= 1.0 {
            return None;
        }
        self.zoom = self.zoom.clamp(MIN_ZOOM, MAX_ZOOM);
        let pad_x = (canvas.width() * 0.06).clamp(12.0, 28.0);
        let pad_y = (canvas.height() * 0.05).clamp(12.0, 24.0);
        let fit = ((canvas.width() - 2.0 * pad_x.max(0.0)).max(40.0) / dw)
            .min((canvas.height() - 2.0 * pad_y.max(0.0)).max(40.0) / dh)
            .max(0.02);
        let scale = fit * self.zoom;
        let psize = egui::vec2(dw * scale, dh * scale);
        if self.zoom <= 1.0 {
            self.pan = Vec2::ZERO;
        } else {
            let max_x = ((psize.x - canvas.width()) / 2.0 + 24.0).max(0.0);
            let max_y = ((psize.y - canvas.height()) / 2.0 + 24.0).max(0.0);
            self.pan.x = self.pan.x.clamp(-max_x, max_x);
            self.pan.y = self.pan.y.clamp(-max_y, max_y);
        }
        let page = Rect::from_center_size(canvas.center() + self.pan, psize);
        Some(CanvasLayout {
            canvas,
            page,
            scale,
            dw,
            dh,
        })
    }

    pub(super) fn zoom_by(&mut self, factor: f32) {
        self.zoom = (self.zoom * factor).clamp(MIN_ZOOM, MAX_ZOOM);
        if (self.zoom - 1.0).abs() < 0.02 {
            self.zoom = 1.0;
        }
        if self.zoom <= 1.0 {
            self.pan = Vec2::ZERO;
        }
    }

    pub(super) fn zoom_reset(&mut self) {
        self.zoom = 1.0;
        self.pan = Vec2::ZERO;
    }

    fn hit_overlay(&self, layout: &CanvasLayout, screen: Pos2, page_pt: (f32, f32)) -> Hit {
        let Some(pp) = self.plan.pages.get(self.current) else {
            return Hit::None;
        };
        if let Some(sel) = self.selected {
            if let Some(o) = pp.overlays.get(sel) {
                let rh = layout.rotate_handle(&o.geom);
                if (rh - screen).length() <= 10.0 {
                    return Hit::Rotate(sel);
                }
                for (ci, c) in layout.corners_screen(&o.geom).iter().enumerate() {
                    if (*c - screen).length() <= 8.5 {
                        return Hit::Resize(sel, ci);
                    }
                }
            }
        }
        for (i, o) in pp.overlays.iter().enumerate().rev() {
            if o.geom.contains(page_pt.0, page_pt.1) {
                return Hit::Move(i);
            }
        }
        Hit::None
    }

    fn hit_test(&self, layout: &CanvasLayout, screen: Pos2, page_pt: (f32, f32)) -> Hit {
        let h = self.hit_overlay(layout, screen, page_pt);
        if h != Hit::None {
            return h;
        }
        if self.tool != ToolMode::Select {
            return Hit::None;
        }
        let Some(pp) = self.plan.pages.get(self.current) else {
            return Hit::None;
        };
        let Some(src) = self.source_for(pp) else {
            return Hit::None;
        };
        let total = self.current_total_rotation();
        for (i, seg) in src.segments.iter().enumerate().rev() {
            let d = edit::user_rect_to_display(
                seg.rect[0],
                seg.rect[1],
                seg.rect[2],
                seg.rect[3],
                src.geom.width,
                src.geom.height,
                total,
            );
            if page_pt.0 >= d[0] - 2.0
                && page_pt.0 <= d[2] + 2.0
                && page_pt.1 >= d[1] - 2.0
                && page_pt.1 <= d[3] + 2.0
            {
                return Hit::Segment(i);
            }
        }
        Hit::None
    }

    pub(super) fn show_canvas(&mut self, ui: &mut Ui, rect: Rect, p: &Palette, ctx: &Context) {
        if rect.width() < 40.0 || rect.height() < 40.0 {
            return;
        }
        let painter = ui.painter_at(rect);
        painter.rect_filled(rect, 0.0, p.editor_canvas);
        if self.load_rx.is_some() {
            self.paint_loading(ui, rect, p);
            return;
        }
        if let Some(err) = self.load_error.clone() {
            self.paint_load_error(ui, rect, p, ctx, &err);
            return;
        }
        let loaded = !self.sources.is_empty() && !self.plan.pages.is_empty();
        if !loaded {
            self.paint_welcome(ui, rect, p, ctx);
            return;
        }
        let status_rect =
            Rect::from_min_max(egui::pos2(rect.left(), rect.bottom() - STATUS_H), rect.max);
        let canvas_rect = Rect::from_min_max(
            rect.min,
            egui::pos2(rect.right(), status_rect.top().max(rect.top())),
        );
        if canvas_rect.height() < 30.0 {
            return;
        }
        let Some(layout) = self.compute_layout(canvas_rect) else {
            return;
        };
        self.last_canvas = Some(layout);
        let canvas_resp = ui.interact(
            canvas_rect,
            ui.id().with("ed-canvas"),
            Sense::click_and_drag(),
        );
        let hover_pos = if canvas_resp.hovered() {
            ctx.pointer_hover_pos()
                .filter(|pos| canvas_rect.contains(*pos))
        } else {
            None
        };
        let hover_hit = hover_pos.map(|pos| {
            let pp = layout.screen_to_page(pos);
            self.hit_test(&layout, pos, pp)
        });

        // ---------- interaksi ----------
        if canvas_resp.drag_started() {
            if let Some(origin) = ctx.input(|i| i.pointer.press_origin()) {
                self.on_drag_start(&layout, origin);
            }
        }
        if canvas_resp.dragged() {
            if let Some(pos) = canvas_resp.interact_pointer_pos() {
                self.on_drag(&layout, pos, ctx);
            }
        }
        if canvas_resp.drag_stopped() {
            let pos = canvas_resp.interact_pointer_pos();
            self.on_drag_stop(&layout, pos, ctx);
        }
        if canvas_resp.double_clicked() {
            if let Some(pos) = canvas_resp.interact_pointer_pos() {
                self.on_double_click(&layout, pos);
            }
        } else if canvas_resp.clicked() {
            if let Some(pos) = canvas_resp.interact_pointer_pos() {
                self.on_click(&layout, pos);
            }
        }
        if canvas_resp.hovered() && self.drag.is_none() {
            let (scroll, ctrl) = ctx.input(|i| (i.smooth_scroll_delta, i.modifiers.command));
            if scroll != Vec2::ZERO {
                if ctrl {
                    let factor = if scroll.y >= 0.0 { 1.12 } else { 1.0 / 1.12 };
                    self.zoom_by(factor);
                } else if self.zoom > 1.0 {
                    self.pan += scroll;
                }
            }
        }
        // hover hint & cursor
        let (hint, cursor) = self.hover_state(&layout, hover_pos, hover_hit, canvas_resp.hovered());
        self.hover_hint = hint;
        if let Some(c) = cursor {
            ctx.set_cursor_icon(c);
        }

        // ---------- gambar halaman + overlay ----------
        let (page_no, total) = (self.current as u32 + 1, self.plan.pages.len() as u32);
        let desired = self
            .plan
            .pages
            .get(self.current)
            .map(|pp| (pp.source_page, edit::norm_rotation(pp.rotation as i32)));
        let painter = ui.painter_at(layout.canvas);
        painter.rect_filled(
            layout.page.translate(Vec2::new(0.0, 2.0)).expand(1.0),
            CornerRadius::same(2),
            Color32::from_black_alpha(26),
        );
        painter.rect_filled(layout.page, 0.0, p.editor_paper);
        if self.preview.texture_key == desired {
            if let Some(tex) = &self.preview.texture {
                painter.image(
                    tex.id(),
                    layout.page,
                    Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
                    Color32::WHITE,
                );
            } else {
                let msg = self
                    .preview
                    .error
                    .clone()
                    .unwrap_or_else(|| "Pratinjau halaman tidak tersedia.".into());
                let galley = truncate_galley(
                    &painter,
                    &msg,
                    font(Weight::Medium, size::CAPTION),
                    p.error,
                    (layout.page.width() - 24.0).max(40.0),
                );
                painter.galley(layout.page.center() - galley.size() / 2.0, galley, p.error);
            }
        } else {
            let galley = truncate_galley(
                &painter,
                "Memuat pratinjau halaman...",
                font(Weight::Medium, size::CAPTION),
                p.text_muted,
                (layout.page.width() - 20.0).max(40.0),
            );
            painter.galley(
                layout.page.center() - galley.size() / 2.0,
                galley,
                p.text_muted,
            );
        }
        painter.rect_stroke(
            layout.page,
            0.0,
            Stroke::new(1.0_f32, p.border),
            StrokeKind::Outside,
        );
        if let Some(pp) = self.plan.pages.get(self.current) {
            for (i, o) in pp.overlays.iter().enumerate() {
                self.paint_overlay(&painter, ctx, &layout, p, i, o, page_no, total);
            }
        }
        // sorotan segmen teks lama yang di-hover
        if self.tool == ToolMode::Select && self.drag.is_none() {
            if let Some(Hit::Segment(si)) = hover_hit {
                if let Some(pp) = self.plan.pages.get(self.current) {
                    if let Some(src) = self.source_for(pp) {
                        if let Some(seg) = src.segments.get(si) {
                            let d = edit::user_rect_to_display(
                                seg.rect[0],
                                seg.rect[1],
                                seg.rect[2],
                                seg.rect[3],
                                src.geom.width,
                                src.geom.height,
                                self.current_total_rotation(),
                            );
                            let r = Rect::from_min_max(
                                layout.page_to_screen(d[0], d[1]),
                                layout.page_to_screen(d[2], d[3]),
                            );
                            let a = p.accent;
                            painter.rect_filled(
                                r,
                                1.0,
                                Color32::from_rgba_unmultiplied(a.r(), a.g(), a.b(), 34),
                            );
                            painter.rect_stroke(r, 1.0, Stroke::new(1.4_f32, a), StrokeKind::Inside);
                        }
                    }
                }
            }
        }
        self.paint_selection(&painter, &layout, p);
        self.paint_rubber_band(&painter, &layout, p, ctx);
        self.paint_error_banner(&painter, ctx, &layout, p);
        self.paint_status(ui, status_rect, p, &layout);
    }

    // ---------- interaksi pointer ----------

    fn on_drag_start(&mut self, layout: &CanvasLayout, origin: Pos2) {
        if self.plan.pages.is_empty() {
            return;
        }
        let (px, py) = layout.screen_to_page(origin);
        match self.tool {
            ToolMode::Select => {
                let hit = self.hit_overlay(layout, origin, (px, py));
                match hit {
                    Hit::Rotate(i) => {
                        if let Some(g) = self.overlay(i).map(|o| o.geom) {
                            self.select_overlay(Some(i));
                            self.begin_change();
                            self.drag = Some(DragState::Rotate {
                                idx: i,
                                start_geom: g,
                                start_angle: (py - g.cy).atan2(px - g.cx),
                            });
                        }
                    }
                    Hit::Resize(i, corner) => {
                        if let Some(g) = self.overlay(i).map(|o| o.geom) {
                            self.select_overlay(Some(i));
                            self.begin_change();
                            self.drag = Some(DragState::Resize {
                                idx: i,
                                corner,
                                start_geom: g,
                            });
                        }
                    }
                    Hit::Move(i) => {
                        if let Some(g) = self.overlay(i).map(|o| o.geom) {
                            self.select_overlay(Some(i));
                            self.begin_change();
                            self.drag = Some(DragState::Move {
                                idx: i,
                                start_geom: g,
                                start_page: (px, py),
                            });
                        }
                    }
                    _ => {
                        self.drag = Some(DragState::Pan {
                            start_pan: self.pan,
                            start_screen: origin,
                        });
                    }
                }
            }
            tool => {
                self.drag = Some(DragState::Create {
                    tool,
                    start_page: (px, py),
                    start_screen: origin,
                });
            }
        }
    }

    fn on_drag(&mut self, layout: &CanvasLayout, pos: Pos2, ctx: &Context) {
        let (px, py) = layout.screen_to_page(pos);
        let Some(drag) = self.drag.take() else {
            return;
        };
        let shift = ctx.input(|i| i.modifiers.shift);
        let (dw, dh) = (layout.dw, layout.dh);
        match drag {
            DragState::Pan {
                start_pan,
                start_screen,
            } => {
                self.pan = start_pan + (pos - start_screen);
                self.drag = Some(DragState::Pan {
                    start_pan,
                    start_screen,
                });
            }
            DragState::Move {
                idx,
                start_geom,
                start_page,
            } => {
                let mut g = start_geom;
                g.cx = (start_geom.cx + (px - start_page.0)).clamp(0.0, dw);
                g.cy = (start_geom.cy + (py - start_page.1)).clamp(0.0, dh);
                if let Some(o) = self.overlay_mut(idx) {
                    o.geom = g;
                }
                self.drag = Some(DragState::Move {
                    idx,
                    start_geom,
                    start_page,
                });
            }
            DragState::Resize {
                idx,
                corner,
                start_geom,
            } => {
                let page_no = self.current as u32 + 1;
                let total = self.plan.pages.len() as u32;
                let is_text = matches!(
                    self.overlay(idx).map(|o| &o.kind),
                    Some(OverlayKind::Text(_))
                );
                let new_geom = if is_text {
                    let (dlx, _) = local_delta_from_anchor(&start_geom, corner, px, py);
                    let new_w = dlx.abs().max(40.0);
                    let needed = match self.overlay(idx).map(|o| &o.kind) {
                        Some(OverlayKind::Text(t)) => {
                            let resolved = if t.page_tokens {
                                edit::resolve_tokens_now(&t.text, page_no, total)
                            } else {
                                t.text.clone()
                            };
                            edit::text_box_height_layout(
                                &resolved,
                                new_w,
                                t.size,
                                t.line_spacing,
                                t.list,
                            )
                            .max(8.0)
                        }
                        _ => 20.0,
                    };
                    resize_text_geom(&start_geom, corner, dlx, new_w, needed)
                } else {
                    resized_box(&start_geom, corner, px, py, 6.0, 6.0)
                };
                if let Some(o) = self.overlay_mut(idx) {
                    o.geom = new_geom;
                    if !is_text {
                        autosize_overlay(o, page_no, total, false);
                    }
                }
                self.drag = Some(DragState::Resize {
                    idx,
                    corner,
                    start_geom,
                });
            }
            DragState::Rotate {
                idx,
                start_geom,
                start_angle,
            } => {
                let cur = (py - start_geom.cy).atan2(px - start_geom.cx);
                let mut rot = edit::norm_angle(start_geom.rot + (cur - start_angle).to_degrees());
                if shift {
                    rot = edit::norm_angle((rot / 15.0).round() * 15.0);
                }
                let mut g = start_geom;
                g.rot = rot;
                if let Some(o) = self.overlay_mut(idx) {
                    o.geom = g;
                }
                self.drag = Some(DragState::Rotate {
                    idx,
                    start_geom,
                    start_angle,
                });
            }
            create @ DragState::Create { .. } => {
                self.drag = Some(create);
            }
        }
    }

    fn on_drag_stop(&mut self, layout: &CanvasLayout, pos: Option<Pos2>, _ctx: &Context) {
        let Some(drag) = self.drag.take() else {
            return;
        };
        match drag {
            DragState::Create {
                tool,
                start_page,
                start_screen,
            } => {
                let (moved, end_page) = match pos {
                    Some(p) if (p - start_screen).length() >= 6.0 => {
                        (true, Some(layout.screen_to_page(p)))
                    }
                    _ => (false, None),
                };
                let _ = moved;
                self.finish_create(tool, start_page, end_page, layout);
            }
            DragState::Move { .. } | DragState::Resize { .. } | DragState::Rotate { .. } => {
                self.rollback_noop_undo();
            }
            DragState::Pan { .. } => {}
        }
    }

    fn on_click(&mut self, layout: &CanvasLayout, pos: Pos2) {
        let (px, py) = layout.screen_to_page(pos);
        match self.tool {
            ToolMode::Select => match self.hit_test(layout, pos, (px, py)) {
                Hit::Resize(i, _) | Hit::Rotate(i) | Hit::Move(i) => {
                    self.select_overlay(Some(i));
                }
                Hit::Segment(si) => self.replace_from_segment(si),
                Hit::None => self.select_overlay(None),
            },
            tool => self.finish_create(tool, (px, py), None, layout),
        }
    }

    fn on_double_click(&mut self, layout: &CanvasLayout, pos: Pos2) {
        let (px, py) = layout.screen_to_page(pos);
        if self.tool != ToolMode::Select {
            self.finish_create(self.tool, (px, py), None, layout);
            return;
        }
        match self.hit_test(layout, pos, (px, py)) {
            Hit::Resize(i, _) | Hit::Rotate(i) | Hit::Move(i) => {
                self.select_overlay(Some(i));
                let is_text = matches!(
                    self.overlay(i).map(|o| &o.kind),
                    Some(OverlayKind::Text(_)) | Some(OverlayKind::Replace(_))
                );
                self.focus_text = is_text;
            }
            Hit::Segment(si) => self.replace_from_segment(si),
            Hit::None => self.select_overlay(None),
        }
    }

    fn finish_create(
        &mut self,
        tool: ToolMode,
        start_page: (f32, f32),
        end_page: Option<(f32, f32)>,
        layout: &CanvasLayout,
    ) {
        let (dw, dh) = (layout.dw, layout.dh);
        let clamp = |p: (f32, f32)| (p.0.clamp(0.0, dw), p.1.clamp(0.0, dh));
        let s = clamp(start_page);
        match tool {
            ToolMode::Select => {}
            ToolMode::Text => {
                let (x, y, w) = match end_page {
                    Some(e) => {
                        let e = clamp(e);
                        (s.0.min(e.0), s.1.min(e.1), (e.0 - s.0).abs().max(60.0))
                    }
                    None => (s.0, s.1, 200.0f32.min((dw - 8.0).max(60.0))),
                };
                self.add_text_overlay(x, y, w);
            }
            ToolMode::Shape(kind) => {
                let (def_w, def_h) = if matches!(kind, ShapeKind::Line | ShapeKind::Arrow) {
                    (160.0, 16.0)
                } else {
                    (140.0, 60.0)
                };
                let (x, y, w, h) = match end_page {
                    Some(e) => {
                        let e = clamp(e);
                        let w = (e.0 - s.0).abs();
                        let h = (e.1 - s.1).abs();
                        if w < 4.0 && h < 4.0 {
                            default_box_xy(s, def_w, def_h, dw, dh)
                        } else {
                            (s.0.min(e.0), s.1.min(e.1), w.max(4.0), h.max(4.0))
                        }
                    }
                    None => default_box_xy(s, def_w, def_h, dw, dh),
                };
                self.add_shape_overlay(kind, x, y, w, h);
            }
            ToolMode::Link => {
                let (def_w, def_h) = (160.0, 26.0);
                let (x, y, w, h) = match end_page {
                    Some(e) => {
                        let e = clamp(e);
                        let w = (e.0 - s.0).abs();
                        let h = (e.1 - s.1).abs();
                        if w < 8.0 || h < 6.0 {
                            default_box_xy(s, def_w, def_h, dw, dh)
                        } else {
                            (s.0.min(e.0), s.1.min(e.1), w, h)
                        }
                    }
                    None => default_box_xy(s, def_w, def_h, dw, dh),
                };
                self.add_link_overlay(x, y, w, h);
            }
        }
    }

    fn hover_state(
        &self,
        _layout: &CanvasLayout,
        hover_pos: Option<Pos2>,
        hover_hit: Option<Hit>,
        hovered: bool,
    ) -> (Option<String>, Option<CursorIcon>) {
        if let Some(drag) = &self.drag {
            let cursor = match drag {
                DragState::Pan { .. } | DragState::Move { .. } => CursorIcon::Grabbing,
                DragState::Rotate { idx: _, .. } => CursorIcon::Crosshair,
                DragState::Resize { idx, corner, .. } => match self.overlay(*idx) {
                    Some(o) => resize_cursor(*corner, o.geom.rot),
                    None => CursorIcon::Default,
                },
                DragState::Create { .. } => CursorIcon::Crosshair,
            };
            return (None, Some(cursor));
        }
        if !hovered || hover_pos.is_none() {
            return (None, None);
        }
        let hit = hover_hit.unwrap_or(Hit::None);
        if self.tool != ToolMode::Select {
            let hint = format!("{} (klik atau seret di halaman)", self.tool.hint());
            return (Some(hint), Some(CursorIcon::Crosshair));
        }
        match hit {
            Hit::Rotate(_) => (
                Some("Seret untuk memutar objek (tahan Shift agar kelipatan 15 derajat).".into()),
                Some(CursorIcon::Crosshair),
            ),
            Hit::Resize(_, c) => {
                let hint = match self.selected.and_then(|i| self.overlay(i)) {
                    Some(o) if matches!(o.kind, OverlayKind::Text(_)) => {
                        "Seret sudut untuk mengubah lebar teks; tinggi menyesuaikan isi."
                    }
                    _ => "Seret sudut untuk mengubah ukuran objek.",
                };
                let rot = self
                    .selected
                    .and_then(|i| self.overlay(i))
                    .map(|o| o.geom.rot)
                    .unwrap_or(0.0);
                (Some(hint.into()), Some(resize_cursor(c, rot)))
            }
            Hit::Move(i) => {
                let label = self
                    .overlay(i)
                    .map(|o| overlay_kind_label(&o.kind))
                    .unwrap_or("Objek");
                (
                    Some(format!(
                        "{label}: seret untuk memindahkan; tarik sudut untuk ukuran; titik atas untuk memutar; Delete untuk menghapus."
                    )),
                    Some(CursorIcon::Move),
                )
            }
            Hit::Segment(si) => {
                let text = self
                    .plan
                    .pages
                    .get(self.current)
                    .and_then(|pp| self.source_for(pp))
                    .and_then(|src| src.segments.get(si))
                    .map(|s| s.text.trim().chars().take(48).collect::<String>())
                    .unwrap_or_default();
                (
                    Some(format!(
                        "Teks lama \"{text}\": klik untuk menutupnya dengan kotak pengganti (bukan redaksi)."
                    )),
                    Some(CursorIcon::Text),
                )
            }
            Hit::None => (Some(self.tool.hint().into()), Some(CursorIcon::Default)),
        }
    }

    // ---------- menggambar overlay ----------

    #[allow(clippy::too_many_arguments)]
    fn paint_overlay(
        &self,
        painter: &Painter,
        ctx: &Context,
        layout: &CanvasLayout,
        p: &Palette,
        idx: usize,
        o: &Overlay,
        page_no: u32,
        total: u32,
    ) {
        let a = o.opacity.clamp(0.02, 1.0);
        let corners = layout.corners_screen(&o.geom);
        match &o.kind {
            OverlayKind::Text(t) => {
                let mut tc = t.clone();
                if t.page_tokens {
                    tc.text = edit::resolve_tokens_now(&t.text, page_no, total);
                }
                paint_text(painter, ctx, layout, &o.geom, &tc, a);
            }
            OverlayKind::Replace(r) => {
                fill_poly(painter, &corners, rgba(r.bg, a));
                let tc = edit::TextContent {
                    text: r.text.clone(),
                    font: r.font,
                    size: r.size,
                    color: r.color,
                    bold: r.bold,
                    italic: r.italic,
                    align: r.align,
                    page_tokens: false,
                    underline: r.underline,
                    superscript: false,
                    subscript: false,
                    line_spacing: r.line_spacing,
                    tracking: r.tracking,
                    h_scale: r.h_scale,
                    list: r.list,
                };
                paint_text(painter, ctx, layout, &o.geom, &tc, a);
            }
            OverlayKind::Shape(s) => {
                paint_shape(painter, layout, &o.geom, &corners, s, a);
            }
            OverlayKind::Image(img) => match self.images.get(&img.path) {
                Some(Ok(tex)) => {
                    let (u0, u1) = if img.flip_h { (1.0, 0.0) } else { (0.0, 1.0) };
                    let (v0, v1) = if img.flip_v { (1.0, 0.0) } else { (0.0, 1.0) };
                    let uv = [
                        egui::pos2(u0, v0),
                        egui::pos2(u1, v0),
                        egui::pos2(u1, v1),
                        egui::pos2(u0, v1),
                    ];
                    let tint = Color32::from_white_alpha((a.clamp(0.0, 1.0) * 255.0).round() as u8);
                    let mut mesh = egui::epaint::Mesh::with_texture(tex.id());
                    for i in 0..4 {
                        mesh.vertices.push(egui::epaint::Vertex {
                            pos: corners[i],
                            uv: uv[i],
                            color: tint,
                        });
                    }
                    mesh.add_triangle(0, 1, 2);
                    mesh.add_triangle(0, 2, 3);
                    painter.add(Shape::mesh(mesh));
                }
                Some(Err(e)) => {
                    let warn = p.warning;
                    outline_poly(painter, &corners, Stroke::new(1.5_f32, warn));
                    paint_centered_label(painter, &corners, "Gambar tidak tersedia", warn);
                    let _ = e;
                }
                None => {
                    outline_poly(painter, &corners, Stroke::new(1.2_f32, p.border));
                    paint_centered_label(painter, &corners, "Memuat gambar...", p.text_muted);
                }
            },
            OverlayKind::Link(l) => {
                let tint = p.accent;
                fill_poly(
                    painter,
                    &corners,
                    Color32::from_rgba_unmultiplied(
                        tint.r(),
                        tint.g(),
                        tint.b(),
                        (a * 30.0).round() as u8,
                    ),
                );
                outline_poly(
                    painter,
                    &corners,
                    Stroke::new(
                        1.3_f32,
                        Color32::from_rgba_unmultiplied(
                            tint.r(),
                            tint.g(),
                            tint.b(),
                            (a * 210.0).round() as u8,
                        ),
                    ),
                );
                let target = match &l.target {
                    LinkTarget::Uri(u) => u.clone(),
                    LinkTarget::Page(n) => format!("Hal. {n}"),
                };
                if corners[3].x - corners[0].x > 46.0 {
                    let text_rect = Rect::from_min_size(
                        corners[0] + Vec2::new(4.0, 2.0),
                        Vec2::new((corners[2].x - corners[0].x - 8.0).max(10.0), 13.0),
                    );
                    let galley = truncate_galley(
                        painter,
                        &target,
                        font(Weight::Medium, size::MICRO),
                        tint,
                        text_rect.width(),
                    );
                    painter.galley(text_rect.min, galley, tint);
                }
                let _ = idx;
            }
        }
    }

    fn paint_selection(&self, painter: &Painter, layout: &CanvasLayout, p: &Palette) {
        let Some(sel) = self.selected else {
            return;
        };
        let Some(o) = self.overlay(sel) else {
            return;
        };
        let corners = layout.corners_screen(&o.geom);
        let accent = p.accent;
        for i in 0..4 {
            painter.line_segment([corners[i], corners[(i + 1) % 4]], Stroke::new(1.6_f32, accent));
        }
        let top_mid = corners[0] + (corners[1] - corners[0]) / 2.0;
        let rh = layout.rotate_handle(&o.geom);
        painter.line_segment([top_mid, rh], Stroke::new(1.1_f32, accent));
        let rotating = matches!(self.drag, Some(DragState::Rotate { .. }));
        painter.circle(
            rh,
            4.6,
            if rotating { accent } else { Color32::WHITE },
            Stroke::new(1.6_f32, accent),
        );
        for c in corners {
            let r = Rect::from_center_size(c, Vec2::splat(8.5));
            painter.rect(
                r,
                CornerRadius::same(2),
                Color32::WHITE,
                Stroke::new(1.6_f32, accent),
                StrokeKind::Middle,
            );
        }
    }

    fn paint_rubber_band(
        &self,
        painter: &Painter,
        layout: &CanvasLayout,
        p: &Palette,
        ctx: &Context,
    ) {
        let Some(DragState::Create {
            tool, start_page, ..
        }) = &self.drag
        else {
            return;
        };
        let Some(pos) = ctx.pointer_interact_pos() else {
            return;
        };
        let (px, py) = layout.screen_to_page(pos);
        let (x0, x1) = (start_page.0.min(px), start_page.0.max(px));
        let (y0, y1) = (start_page.1.min(py), start_page.1.max(py));
        let w = (x1 - x0).max(8.0);
        let (h, label) = match tool {
            ToolMode::Text => (
                edit::text_box_height("Teks baru", w.max(60.0), 18.0).max(12.0),
                "Teks",
            ),
            ToolMode::Shape(k) => ((y1 - y0).max(8.0), k.label()),
            ToolMode::Link => ((y1 - y0).max(10.0), "Tautan"),
            ToolMode::Select => return,
        };
        let r = Rect::from_min_max(
            layout.page_to_screen(x0, y0),
            layout.page_to_screen(
                x0 + w.max(if matches!(tool, ToolMode::Text) {
                    60.0
                } else {
                    8.0
                }),
                y0 + h,
            ),
        );
        let a = p.accent;
        painter.rect_filled(
            r,
            2.0,
            Color32::from_rgba_unmultiplied(a.r(), a.g(), a.b(), 32),
        );
        painter.rect_stroke(r, 2.0, Stroke::new(1.4_f32, a), StrokeKind::Inside);
        let galley =
            painter.layout_no_wrap(label.to_string(), font(Weight::SemiBold, size::CAPTION), a);
        let lr = Rect::from_min_size(
            egui::pos2(
                r.left(),
                (r.top() - galley.size().y - 6.0).max(layout.canvas.top() + 2.0),
            ),
            galley.size() + Vec2::new(8.0, 4.0),
        );
        painter.rect_filled(lr, CornerRadius::same(3), p.surface);
        painter.galley(lr.min + Vec2::new(4.0, 2.0), galley, a);
    }

    fn paint_error_banner(
        &self,
        painter: &Painter,
        ctx: &Context,
        layout: &CanvasLayout,
        p: &Palette,
    ) {
        let Some(err) = &self.error else {
            return;
        };
        let max_w = (layout.canvas.width() - 28.0).max(80.0);
        let mut job = egui::text::LayoutJob::default();
        job.wrap.max_width = max_w;
        job.append(
            err,
            0.0,
            egui::TextFormat {
                font_id: font(Weight::Medium, size::SMALL),
                color: p.error,
                ..Default::default()
            },
        );
        let galley: Arc<egui::Galley> = ctx.fonts(|f| f.layout_job(job));
        let h = galley.size().y + 14.0;
        let r = Rect::from_min_size(
            layout.canvas.min + Vec2::new(8.0, 8.0),
            Vec2::new(layout.canvas.width() - 16.0, h),
        );
        painter.rect(
            r,
            CornerRadius::same(6),
            p.error_tint,
            Stroke::new(1.0_f32, p.error),
            StrokeKind::Inside,
        );
        painter.galley(r.min + Vec2::new(8.0, 7.0), galley, p.error);
    }

    fn paint_status(&self, ui: &mut Ui, rect: Rect, p: &Palette, layout: &CanvasLayout) {
        let painter = ui.painter_at(rect);
        painter.rect_filled(rect, 0.0, p.surface_alt);
        painter.line_segment(
            [
                egui::pos2(rect.left(), rect.top()),
                egui::pos2(rect.right(), rect.top()),
            ],
            Stroke::new(1.0_f32, p.border),
        );
        let total = self.plan.pages.len();
        let count = self
            .plan
            .pages
            .get(self.current)
            .map(|pp| pp.overlays.len())
            .unwrap_or(0);
        let info = format!(
            "Hal {}/{} - {} objek - {:.0}%",
            self.current + 1,
            total,
            count,
            layout.scale * 100.0
        );
        let info_g =
            painter.layout_no_wrap(info, font(Weight::Medium, size::CAPTION), p.text_secondary);
        let ix = rect.right() - 8.0 - info_g.size().x;
        if ix > rect.left() + 4.0 {
            painter.galley(
                egui::pos2(ix, rect.center().y - info_g.size().y / 2.0),
                info_g,
                p.text_secondary,
            );
        }
        let hint = self
            .hover_hint
            .clone()
            .unwrap_or_else(|| self.tool.hint().to_string());
        let max_w = ix - rect.left() - 20.0;
        if max_w > 48.0 {
            let g = truncate_galley(
                &painter,
                &hint,
                font(Weight::Regular, size::CAPTION),
                p.text_muted,
                max_w,
            );
            painter.galley(
                egui::pos2(rect.left() + 8.0, rect.center().y - g.size().y / 2.0),
                g,
                p.text_muted,
            );
        }
    }

    // ---------- state non-dokumen ----------

    fn paint_loading(&self, ui: &mut Ui, rect: Rect, p: &Palette) {
        let card = Rect::from_center_size(rect.center(), Vec2::new(260.0, 92.0));
        child_ui(ui, card, Layout::top_down(Align::Center), |ui| {
            ui.add_space(14.0);
            ui.spinner();
            ui.add_space(6.0);
            ui.label(rich(
                "Memuat dokumen dan teks lama...",
                Weight::Medium,
                size::BODY_S,
                p.text_secondary,
            ));
        });
    }

    fn paint_load_error(&mut self, ui: &mut Ui, rect: Rect, p: &Palette, ctx: &Context, err: &str) {
        let w = (rect.width() - 32.0).clamp(210.0, 460.0);
        let card = Rect::from_center_size(rect.center(), Vec2::new(w, 190.0));
        let painter = ui.painter_at(rect);
        painter.rect(
            card,
            CornerRadius::same(12),
            p.surface,
            Stroke::new(1.0_f32, p.border),
            StrokeKind::Inside,
        );
        let mut retry = false;
        child_ui(
            ui,
            card.shrink(16.0),
            Layout::top_down(Align::Center),
            |ui| {
                ui.add_space(4.0);
                ui.label(rich(
                    "Gagal membuka PDF",
                    Weight::SemiBold,
                    size::TITLE_S,
                    p.text_primary,
                ));
                ui.add_space(4.0);
                ui.add(Label::new(rich(err, Weight::Regular, size::SMALL, p.error)).wrap());
                ui.add_space(10.0);
                if UiButton::primary("Buka PDF lain")
                    .icon(Icon::Folder)
                    .show(ui, p)
                    .clicked()
                {
                    retry = true;
                }
            },
        );
        if retry {
            self.pick_and_open(ctx);
        }
    }

    fn paint_welcome(&mut self, ui: &mut Ui, rect: Rect, p: &Palette, ctx: &Context) {
        let painter = ui.painter_at(rect);
        let w = (rect.width() - 28.0).clamp(210.0, 470.0);
        let h = (rect.height() - 28.0).clamp(170.0, 310.0);
        let card = Rect::from_center_size(rect.center(), Vec2::new(w, h));
        painter.rect(
            card,
            CornerRadius::same(12),
            p.surface,
            Stroke::new(1.0_f32, p.border),
            StrokeKind::Inside,
        );
        let mut open = false;
        child_ui(
            ui,
            card.shrink(16.0),
            Layout::top_down(Align::Center),
            |ui| {
                ui.add_space(6.0);
                let icon_rect = Rect::from_center_size(
                    egui::pos2(ui.max_rect().center().x, ui.cursor().top() + 20.0),
                    Vec2::splat(40.0),
                );
                ui.allocate_space(Vec2::new(0.0, 42.0));
                let ip = ui.painter();
                ip.rect_filled(icon_rect, CornerRadius::same(10), p.accent_tint);
                paint_icon(ip, Icon::Edit, icon_rect.shrink(9.0), p.accent);
                ui.add_space(6.0);
                ui.label(rich(
                    "Edit PDF di kanvas",
                    Weight::SemiBold,
                    size::SECTION,
                    p.text_primary,
                ));
                ui.add_space(4.0);
                ui.add(
                Label::new(rich(
                    "Buka PDF untuk menambah teks, gambar, bentuk, tautan, header/footer, atau watermark. Klik teks lama untuk menutupnya dengan kotak pengganti.",
                    Weight::Regular,
                    size::SMALL,
                    p.text_secondary,
                ))
                .wrap(),
            );
                ui.add_space(10.0);
                if UiButton::primary("Buka PDF")
                    .icon(Icon::Folder)
                    .show(ui, p)
                    .clicked()
                {
                    open = true;
                }
                if card.height() > 250.0 {
                    ui.add_space(8.0);
                    for line in [
                        "1. Buka PDF - halaman dan teks lama dimuat.",
                        "2. Klik teks lama atau pilih alat di panel kiri.",
                        "3. Simpan salinan - file baru *_edit.pdf.",
                    ] {
                        ui.add(Label::new(rich(
                            line,
                            Weight::Regular,
                            size::CAPTION,
                            p.text_muted,
                        )));
                    }
                }
            },
        );
        if open {
            self.pick_and_open(ctx);
        }
    }
}

// ---------- fungsi gambar & geometri ----------

fn default_box_xy(s: (f32, f32), w: f32, h: f32, dw: f32, dh: f32) -> (f32, f32, f32, f32) {
    let x = s.0.min((dw - w - 4.0).max(2.0)).max(2.0);
    let y = s.1.min((dh - h - 4.0).max(2.0)).max(2.0);
    (x, y, w, h)
}

fn corner_signs(corner: usize) -> (f32, f32) {
    match corner {
        0 => (-1.0, -1.0),
        1 => (1.0, -1.0),
        2 => (1.0, 1.0),
        _ => (-1.0, 1.0),
    }
}

/// Vektor dari sudut lawan (anchor) ke pointer dalam koordinat lokal kotak awal.
fn local_delta_from_anchor(g0: &Geom, corner: usize, px: f32, py: f32) -> (f32, f32) {
    let (sx, sy) = corner_signs(corner);
    let (plx, ply) = g0.page_to_local(px, py);
    let (ax, ay) = (-sx * g0.w / 2.0, -sy * g0.h / 2.0);
    (plx - ax, ply - ay)
}

/// Ubah ukuran bebas (kotak, elips, garis/panah, gambar, tautan, pengganti).
fn resized_box(g0: &Geom, corner: usize, px: f32, py: f32, min_w: f32, min_h: f32) -> Geom {
    let (sx, sy) = corner_signs(corner);
    let (dlx, dly) = local_delta_from_anchor(g0, corner, px, py);
    let nw = dlx.abs().max(min_w);
    let nh = dly.abs().max(min_h);
    let sgx = if dlx >= 0.0 { 1.0 } else { -1.0 };
    let sgy = if dly >= 0.0 { 1.0 } else { -1.0 };
    let ax = -sx * g0.w / 2.0;
    let ay = -sy * g0.h / 2.0;
    let ncx = ax + sgx * nw / 2.0;
    let ncy = ay + sgy * nh / 2.0;
    let (cx, cy) = g0.local_to_page(ncx, ncy);
    Geom {
        cx,
        cy,
        w: nw,
        h: nh,
        rot: g0.rot,
    }
}

/// Ubah ukuran kotak teks: lebar dari pointer, tinggi tetap `new_h` (hasil autosize).
fn resize_text_geom(g0: &Geom, corner: usize, dlx: f32, new_w: f32, new_h: f32) -> Geom {
    let (sx, sy) = corner_signs(corner);
    let ax = -sx * g0.w / 2.0;
    let ay = -sy * g0.h / 2.0;
    let sgx = if dlx >= 0.0 { 1.0 } else { -1.0 };
    let left = if sgx >= 0.0 { ax } else { ax - new_w };
    let top = if sy > 0.0 { ay } else { ay - new_h };
    let (cx, cy) = g0.local_to_page(left + new_w / 2.0, top + new_h / 2.0);
    Geom {
        cx,
        cy,
        w: new_w,
        h: new_h,
        rot: g0.rot,
    }
}

fn overlay_kind_label(kind: &OverlayKind) -> &'static str {
    match kind {
        OverlayKind::Text(_) => "Teks",
        OverlayKind::Replace(_) => "Teks pengganti",
        OverlayKind::Image(_) => "Gambar",
        OverlayKind::Shape(_) => "Bentuk",
        OverlayKind::Link(_) => "Tautan",
    }
}

fn rgba(c: [u8; 3], a: f32) -> Color32 {
    Color32::from_rgba_unmultiplied(c[0], c[1], c[2], (a.clamp(0.0, 1.0) * 255.0).round() as u8)
}

fn resize_cursor(corner: usize, rot: f32) -> CursorIcon {
    let base = if corner % 2 == 0 { 45.0 } else { 135.0 };
    let angle = (base + rot).rem_euclid(180.0);
    if !(22.5..157.5).contains(&angle) {
        CursorIcon::ResizeHorizontal
    } else if angle < 67.5 {
        CursorIcon::ResizeNwSe
    } else if angle < 112.5 {
        CursorIcon::ResizeVertical
    } else {
        CursorIcon::ResizeNeSw
    }
}

fn fill_poly(painter: &Painter, pts: &[Pos2], fill: Color32) {
    if pts.len() >= 3 && fill.a() > 0 {
        painter.add(Shape::convex_polygon(pts.to_vec(), fill, Stroke::NONE));
    }
}

fn outline_poly(painter: &Painter, pts: &[Pos2], stroke: Stroke) {
    if pts.len() < 2 {
        return;
    }
    for i in 0..pts.len() {
        painter.line_segment([pts[i], pts[(i + 1) % pts.len()]], stroke);
    }
}

fn paint_centered_label(painter: &Painter, corners: &[Pos2; 4], text: &str, color: Color32) {
    let center = Pos2::new(
        (corners[0].x + corners[2].x) / 2.0,
        (corners[0].y + corners[2].y) / 2.0,
    );
    let max_w = (corners[2].x - corners[0].x - 8.0).max(10.0);
    if corners[2].x - corners[0].x < 40.0 || corners[2].y - corners[0].y < 14.0 {
        return;
    }
    let g = truncate_galley(
        painter,
        text,
        font(Weight::Medium, size::MICRO),
        color,
        max_w,
    );
    painter.galley(center - g.size() / 2.0, g, color);
}

#[allow(clippy::too_many_arguments)]
fn paint_text(
    painter: &Painter,
    ctx: &Context,
    layout: &CanvasLayout,
    geom: &Geom,
    tc: &edit::TextContent,
    alpha: f32,
) {
    if tc.text.trim().is_empty() {
        return;
    }
    let size_pt = tc.size;
    let size_px = (size_pt * layout.scale).clamp(1.0, 800.0);
    let weight = if tc.bold { Weight::Bold } else { Weight::Regular };
    let font_id = match tc.font {
        PdfFont::Mono => FontId::new(size_px, FontFamily::Monospace),
        PdfFont::Sans | PdfFont::Serif => fonts::font(weight, size_px),
    };
    let col = rgba(tc.color, alpha);
    let inner_w = (geom.w - 2.0 * TEXT_PAD).max(4.0);
    let lines = edit::wrap_text_layout(&tc.text, inner_w, size_pt, tc.list);
    let line_h = size_pt * tc.line_spacing.clamp(0.5, 4.0);
    let top = -geom.h / 2.0 + TEXT_PAD;
    let rad = geom.rot.to_radians();
    let extra_letter = tc.tracking * layout.scale;
    let make_galley = |s: &str| -> std::sync::Arc<egui::Galley> {
        let mut job = egui::text::LayoutJob::default();
        job.wrap.max_width = f32::INFINITY;
        job.append(
            s,
            0.0,
            egui::TextFormat {
                font_id: font_id.clone(),
                color: col,
                italics: tc.italic,
                extra_letter_spacing: extra_letter,
                ..Default::default()
            },
        );
        ctx.fonts(|f| f.layout_job(job))
    };
    let map_screen = |lx: f32, ly: f32| -> Pos2 {
        let (px, py) = geom.local_to_page(lx, ly);
        layout.page_to_screen(px, py)
    };
    let underline_px = (size_px * 0.06).max(1.0);
    // Compute per-line vertical offset for superscript/subscript.
    // Positive offset = superscript (raise), negative = subscript (lower).
    let mut baseline_adjust = 0.0f32;
    if tc.superscript {
        baseline_adjust = size_pt * 0.5; // raise by half font size
    } else if tc.subscript {
        baseline_adjust = -size_pt * 0.5; // lower by half font size
    }
    for (i, (line, is_last_para)) in lines.iter().enumerate() {
        if line.is_empty() {
            continue;
        }
        let y = top + i as f32 * line_h + baseline_adjust;
        if tc.align == TextAlign::Justify && !*is_last_para && line.contains(' ') {
            // Rata kiri-kanan: bagi sisa lebar ke sela antarkata.
            let words: Vec<&str> = line.split(' ').filter(|w| !w.is_empty()).collect();
            if words.len() > 1 {
                let galleys: Vec<_> = words.iter().map(|w| make_galley(w)).collect();
                let total_w: f32 =
                    galleys.iter().map(|g| g.size().x).sum::<f32>() / layout.scale;
                let gap = ((inner_w - total_w) / (words.len() - 1) as f32).max(0.0);
                let x0 = -geom.w / 2.0 + TEXT_PAD;
                let mut cx = x0;
                for g in galleys {
                    let w_pt = g.size().x / layout.scale;
                    let screen = map_screen(cx, y);
                    painter.add(Shape::Text(
                        egui::epaint::TextShape::new(screen, g, col).with_angle(rad),
                    ));
                    cx += w_pt + gap;
                }
                if tc.underline {
                    let uy = y + size_pt * 0.95;
                    painter.line_segment(
                        [map_screen(x0, uy), map_screen(x0 + inner_w, uy)],
                        Stroke::new(underline_px, col),
                    );
                }
                continue;
            }
        }
        let galley = make_galley(line);
        let line_w_pt = galley.size().x / layout.scale;
        let x = match tc.align {
            TextAlign::Left | TextAlign::Justify => -geom.w / 2.0 + TEXT_PAD,
            TextAlign::Center => -line_w_pt / 2.0,
            TextAlign::Right => geom.w / 2.0 - TEXT_PAD - line_w_pt,
        };
        let screen = map_screen(x, y);
        painter.add(Shape::Text(
            egui::epaint::TextShape::new(screen, galley, col).with_angle(rad),
        ));
        if tc.underline {
            let uy = y + size_pt * 0.95;
            painter.line_segment(
                [map_screen(x, uy), map_screen(x + line_w_pt, uy)],
                Stroke::new(underline_px, col),
            );
        }
    }
}

fn paint_shape(
    painter: &Painter,
    layout: &CanvasLayout,
    geom: &Geom,
    corners: &[Pos2; 4],
    shape: &crate::edit::ShapeContent,
    alpha: f32,
) {
    let sw = (shape.stroke_width * layout.scale).max(1.0);
    let has_fill =
        shape.fill.is_some() && matches!(shape.kind, ShapeKind::Rect | ShapeKind::Ellipse);
    let has_stroke = shape.stroke.is_some() && shape.stroke_width > 0.0;
    if !has_fill && !has_stroke {
        return;
    }
    let fill = shape.fill.map(|c| rgba(c, alpha));
    let stroke = shape
        .stroke
        .filter(|_| has_stroke)
        .map(|c| Stroke::new(sw, rgba(c, alpha)));
    match shape.kind {
        ShapeKind::Rect => {
            if let Some(f) = fill {
                fill_poly(painter, corners, f);
            }
            if let Some(s) = stroke {
                outline_poly(painter, corners, s);
            }
        }
        ShapeKind::Ellipse => {
            let n = 48usize;
            let pts: Vec<Pos2> = (0..n)
                .map(|i| {
                    let t = i as f32 / n as f32 * std::f32::consts::TAU;
                    let (px, py) =
                        geom.local_to_page(geom.w / 2.0 * t.cos(), geom.h / 2.0 * t.sin());
                    layout.page_to_screen(px, py)
                })
                .collect();
            if let Some(f) = fill {
                fill_poly(painter, &pts, f);
            }
            if let Some(s) = stroke {
                outline_poly(painter, &pts, s);
            }
        }
        ShapeKind::Line | ShapeKind::Arrow => {
            let Some(s) = stroke else {
                return;
            };
            let (sx, sy) = (-geom.w / 2.0, -geom.h / 2.0);
            let (ex, ey) = (geom.w / 2.0, geom.h / 2.0);
            let map = |lx: f32, ly: f32| {
                let (px, py) = geom.local_to_page(lx, ly);
                layout.page_to_screen(px, py)
            };
            let p_start = map(sx, sy);
            let p_end = map(ex, ey);
            if shape.kind == ShapeKind::Line {
                painter.line_segment([p_start, p_end], s);
                return;
            }
            let (dx, dy) = (ex - sx, ey - sy);
            let len = (dx * dx + dy * dy).sqrt().max(0.001);
            let (ux, uy) = (dx / len, dy / len);
            let head = (len * 0.35)
                .min((shape.stroke_width * 4.0).max(8.0))
                .min(len * 0.8);
            let (bx, by) = (ex - ux * head, ey - uy * head);
            let (px, py) = (-uy, ux);
            let hw = head * 0.45;
            painter.line_segment([p_start, map(bx, by)], s);
            let head_pts = vec![
                p_end,
                map(bx + px * hw, by + py * hw),
                map(bx - px * hw, by - py * hw),
            ];
            fill_poly(painter, &head_pts, s.color);
        }
    }
}

/// Galley satu baris yang dipotong dengan "..." agar muat `max_w` piksel.
pub(super) fn truncate_galley(
    painter: &Painter,
    text: &str,
    font_id: FontId,
    color: Color32,
    max_w: f32,
) -> Arc<egui::Galley> {
    let full = painter.layout_no_wrap(text.to_string(), font_id.clone(), color);
    if full.size().x <= max_w {
        return full;
    }
    let chars: Vec<char> = text.chars().collect();
    let mut lo = 0usize;
    let mut hi = chars.len();
    let mut best: Option<Arc<egui::Galley>> = None;
    while lo < hi {
        let mid = (lo + hi + 1) / 2;
        let mut s: String = chars[..mid].iter().collect();
        s.push_str("...");
        let g = painter.layout_no_wrap(s, font_id.clone(), color);
        if g.size().x <= max_w {
            best = Some(g);
            lo = mid;
        } else {
            hi = mid - 1;
        }
    }
    best.unwrap_or_else(|| painter.layout_no_wrap("...".to_string(), font_id, color))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn layout() -> CanvasLayout {
        let canvas = Rect::from_min_size(egui::pos2(10.0, 20.0), egui::vec2(400.0, 600.0));
        // halaman 300x400 dengan skala 1.0, di tengah
        let page = Rect::from_center_size(canvas.center(), egui::vec2(300.0, 400.0));
        CanvasLayout {
            canvas,
            page,
            scale: 1.0,
            dw: 300.0,
            dh: 400.0,
        }
    }

    fn base_editor() -> Editor {
        let mut e = Editor::default();
        e.sources.push(SourcePage {
            geom: edit::PageGeomInfo {
                source_page: 1,
                rotation: 0,
                box_x: 0.0,
                box_y: 0.0,
                width: 300.0,
                height: 400.0,
            },
            segments: vec![],
        });
        e.plan.pages.push(PagePlan {
            source_page: 1,
            rotation: 0,
            overlays: vec![Overlay {
                geom: Geom::from_xy(50.0, 60.0, 100.0, 40.0),
                opacity: 1.0,
                kind: OverlayKind::Text({
                    let mut tc = TextContent::new("Halo");
                    tc.superscript = false;
                    tc.subscript = false;
                    tc
                }),
            }],
        });
        e
    }

    #[test]
    fn layout_centers_page_and_maps_points() {
        let l = layout();
        assert!((l.page.width() - 300.0).abs() < 0.01);
        assert!((l.page.height() - 400.0).abs() < 0.01);
        let (x, y) = l.screen_to_page(l.page_to_screen(123.0, 45.0));
        assert!((x - 123.0).abs() < 0.001 && (y - 45.0).abs() < 0.001);
        // sudut halaman
        assert_eq!(l.page_to_screen(0.0, 0.0), l.page.min);
        assert_eq!(l.page_to_screen(300.0, 400.0), l.page.max);
    }

    #[test]
    fn hit_test_prefers_selected_handles_then_topmost_overlay() {
        let l = layout();
        let mut e = base_editor();
        // tambah overlay kedua menumpuk sebagian di atas yang pertama
        e.plan.pages[0].overlays.push(Overlay {
            geom: Geom::from_xy(100.0, 70.0, 100.0, 40.0),
            opacity: 1.0,
            kind: OverlayKind::Shape(crate::edit::ShapeContent {
                kind: ShapeKind::Rect,
                fill: Some([0, 0, 0]),
                stroke: None,
                stroke_width: 0.0,
            }),
        });
        // titik (120,85) berada di kedua kotak -> overlay terakhir (index 1) menang
        let s = l.page_to_screen(120.0, 85.0);
        assert_eq!(e.hit_test(&l, s, (120.0, 85.0)), Hit::Move(1));
        // pilih overlay 0: pegangan sudut kiri-atas (50,60) terdeteksi lebih dulu
        e.selected = Some(0);
        let c0 = l.page_to_screen(50.0, 60.0);
        assert_eq!(
            e.hit_test(&l, c0 + Vec2::new(2.0, -2.0), (52.0, 58.0)),
            Hit::Resize(0, 0)
        );
        // pegangan rotasi di atas tengah kotak
        let g = e.plan.pages[0].overlays[0].geom;
        let rh = l.rotate_handle(&g);
        assert_eq!(e.hit_test(&l, rh, l.screen_to_page(rh)), Hit::Rotate(0));
        // titik di luar semua kotak & tanpa segmen
        let out = l.page_to_screen(10.0, 10.0);
        assert_eq!(e.hit_test(&l, out, (10.0, 10.0)), Hit::None);
    }

    #[test]
    fn hit_test_finds_segment_only_with_select_tool() {
        let l = layout();
        let mut e = base_editor();
        e.sources[0].segments.push(edit::TextSegmentInfo {
            rect: [200.0, 300.0, 260.0, 315.0],
            text: "Hello".into(),
            size: 20.0,
            bold: false,
            italic: false,
            serif: false,
            mono: false,
            color: [0, 0, 0],
        });
        // user rect (200,300)-(260,315) -> tampilan y 85..100, x 200..260 (di luar overlay bawaan)
        let p = (230.0, 92.0);
        let s = l.page_to_screen(p.0, p.1);
        e.tool = ToolMode::Select;
        assert_eq!(e.hit_test(&l, s, p), Hit::Segment(0));
        e.tool = ToolMode::Text;
        assert_eq!(e.hit_test(&l, s, p), Hit::None);
    }

    #[test]
    fn resized_box_keeps_opposite_corner_fixed_and_handles_rotation() {
        let g0 = Geom {
            cx: 100.0,
            cy: 100.0,
            w: 80.0,
            h: 40.0,
            rot: 0.0,
        };
        // tarik sudut kanan-bawah ke (150,130); anchor kiri-atas (60,80) tetap
        let g = resized_box(&g0, 2, 150.0, 130.0, 6.0, 6.0);
        assert!(
            (g.w - 90.0).abs() < 0.01 && (g.h - 50.0).abs() < 0.01,
            "{g:?}"
        );
        let (ax, ay) = g.local_to_page(-g.w / 2.0, -g.h / 2.0);
        assert!(
            (ax - 60.0).abs() < 0.01 && (ay - 80.0).abs() < 0.01,
            "{ax},{ay}"
        );
        // tarik sudut kiri-atas melewati anchor -> kotak membalik; titik anchor (140,120) tetap
        // dan kini menjadi sudut kiri-atas kotak baru, pointer menjadi sudut kanan-bawah.
        let g2 = resized_box(&g0, 0, 170.0, 150.0, 6.0, 6.0);
        assert!(
            (g2.w - 30.0).abs() < 0.01 && (g2.h - 30.0).abs() < 0.01,
            "{g2:?}"
        );
        let (bx, by) = g2.local_to_page(-g2.w / 2.0, -g2.h / 2.0);
        assert!(
            (bx - 140.0).abs() < 0.01 && (by - 120.0).abs() < 0.01,
            "{g2:?}"
        );
        let (ex, ey) = g2.local_to_page(g2.w / 2.0, g2.h / 2.0);
        assert!(
            (ex - 170.0).abs() < 0.01 && (ey - 150.0).abs() < 0.01,
            "{g2:?}"
        );
        // rotasi 90: anchor lokal tetap, ukuran mengikuti komponen lokal pointer
        let r0 = Geom {
            cx: 100.0,
            cy: 100.0,
            w: 80.0,
            h: 40.0,
            rot: 90.0,
        };
        // anchor kiri-atas lokal (-40,-20) -> page: cx + (lx*0 - ly*1) = 100 - (-20)*? gunakan local_to_page
        let (ax0, ay0) = r0.local_to_page(-40.0, -20.0);
        // pointer di anchor + delta lokal (60, 30) -> page via local_to_page
        let (px, py) = r0.local_to_page(-40.0 + 60.0, -20.0 + 30.0);
        let r1 = resized_box(&r0, 2, px, py, 6.0, 6.0);
        assert!(
            (r1.w - 60.0).abs() < 0.01 && (r1.h - 30.0).abs() < 0.01,
            "{r1:?}"
        );
        assert!((r1.rot - 90.0).abs() < 0.01);
        let (ax1, ay1) = r1.local_to_page(-30.0, -15.0);
        assert!(
            (ax1 - ax0).abs() < 0.01 && (ay1 - ay0).abs() < 0.01,
            "{ax1},{ay1} vs {ax0},{ay0}"
        );
    }

    #[test]
    fn resized_text_changes_width_and_fixes_top() {
        let g0 = Geom::from_xy(40.0, 60.0, 120.0, 30.0);
        // tarik sudut kanan-bawah: kiri-atas tetap (40,60)
        let (dlx, _) = local_delta_from_anchor(&g0, 2, 40.0 + 200.0, 200.0);
        let g = resize_text_geom(&g0, 2, dlx, dlx.abs().max(40.0), 48.0);
        assert!(
            (g.x0() - 40.0).abs() < 0.01 && (g.y0() - 60.0).abs() < 0.01,
            "{g:?}"
        );
        assert!((g.w - 200.0).abs() < 0.01 && (g.h - 48.0).abs() < 0.01);
        // tarik sudut kiri-atas: kanan-bawah tetap (160,90), tinggi baru 48 -> top = 90-48
        let (dlx, _) = local_delta_from_anchor(&g0, 0, 20.0, 10.0);
        let g = resize_text_geom(&g0, 0, dlx, dlx.abs().max(40.0), 48.0);
        assert!(
            (g.x1() - 160.0).abs() < 0.01 && (g.y1() - 90.0).abs() < 0.01,
            "{g:?}"
        );
        assert!((g.y0() - 42.0).abs() < 0.01);
    }

    #[test]
    fn resize_cursor_cycles_with_rotation() {
        assert_eq!(resize_cursor(0, 0.0), CursorIcon::ResizeNwSe);
        assert_eq!(resize_cursor(1, 0.0), CursorIcon::ResizeNeSw);
        assert_eq!(resize_cursor(0, 90.0), CursorIcon::ResizeNeSw);
        assert_eq!(resize_cursor(0, 45.0), CursorIcon::ResizeVertical);
        assert_eq!(resize_cursor(1, 45.0), CursorIcon::ResizeHorizontal);
    }
}
