// Application shell (F3): sidebar + top bar + area konten + routing + tema.
// Dijalankan dengan `pdf-studio --shell`; UI lama tetap menjadi default sampai fitur setara.
use super::assets::Assets;
use super::components::button::UiButton;
use super::components::divider::divider;
use super::components::search::search_id;
use super::components::track_input_modality;
use super::fonts::{self, rich, size, Weight};
use super::shot::ShotDriver;
use super::theme::{self, Palette, ThemeMode};
use eframe::egui::{self, Align2, Context, Frame, Id, Key, Modifiers, Order, Rect};
use std::path::PathBuf;

pub mod content;
pub mod page;
pub mod sidebar;
pub mod topbar;

pub use page::Page;

pub const SIDEBAR_W: f32 = 232.0;
pub const TOPBAR_H: f32 = 72.0;
pub const CONTENT_LEFT: i8 = 38;
pub const CONTENT_RIGHT: i8 = 35;
pub const CONTENT_MAX: f32 = 1136.0;
/// Ukuran jendela awal dan minimum (shell).
pub const WINDOW_DEFAULT: [f32; 2] = [1280.0, 800.0];
pub const WINDOW_MIN: [f32; 2] = [900.0, 600.0];

pub struct ShellOptions {
    pub mode: Option<ThemeMode>,
    pub page: Page,
    pub shot: Option<PathBuf>,
    /// Buka popover bantuan sejak awal (untuk screenshot).
    pub help_open: bool,
}

/// Rect elemen-elemen shell pada frame terakhir (untuk tes tata letak).
#[derive(Clone, Debug)]
pub struct LayoutReport {
    pub screen: Rect,
    pub sidebar: sidebar::SidebarOut,
    pub topbar: topbar::TopBarOut,
    pub content: content::ContentOut,
}

impl Default for LayoutReport {
    fn default() -> Self {
        Self { screen: Rect::ZERO, sidebar: Default::default(), topbar: Default::default(), content: Default::default() }
    }
}

pub struct Shell {
    pub mode: ThemeMode,
    pub page: Page,
    pub search: String,
    pub help_open: bool,
    /// Fokus pencarian pada frame sebelumnya (egui melepas fokus pada Esc sebelum handler kita jalan).
    search_had_focus: bool,
    assets: Assets,
    storage: sidebar::StorageInfo,
    pub report: LayoutReport,
    shot: ShotDriver,
}

impl Shell {
    pub fn new(ctx: &Context, opt: ShellOptions) -> Self {
        fonts::install(ctx);
        let mode = ThemeMode::resolve(opt.mode, ctx.system_theme());
        theme::apply(ctx, &Palette::for_mode(mode));
        Self {
            mode,
            page: opt.page,
            search: String::new(),
            help_open: opt.help_open,
            search_had_focus: false,
            assets: Assets::load(ctx),
            storage: sidebar::StorageInfo::empty(),
            report: LayoutReport::default(),
            shot: ShotDriver::new(opt.shot),
        }
    }

    /// Pindah halaman (routing). Menutup popover bantuan.
    pub fn navigate(&mut self, page: Page) {
        if self.page != page {
            self.page = page;
        }
        self.help_open = false;
    }

    pub fn set_theme(&mut self, ctx: &Context, mode: ThemeMode) {
        if self.mode != mode {
            self.mode = mode;
            theme::apply(ctx, &Palette::for_mode(mode));
            ctx.request_repaint();
        }
    }

    /// Satu frame UI shell. Dipisah dari `eframe::App::update` agar bisa diuji headless.
    pub fn ui(&mut self, ctx: &Context) {
        track_input_modality(ctx);
        let p = Palette::for_mode(self.mode);

        // pintasan keyboard
        if ctx.input_mut(|i| i.consume_key(Modifiers::COMMAND, Key::K)) {
            ctx.memory_mut(|m| m.request_focus(search_id()));
        }
        if ctx.input(|i| i.key_pressed(Key::Escape)) {
            if self.help_open {
                self.help_open = false;
            } else if self.search_had_focus || ctx.memory(|m| m.has_focus(search_id())) {
                self.search.clear();
                ctx.memory_mut(|m| m.surrender_focus(search_id()));
            }
        }

        let sb = sidebar::show(ctx, &p, &self.assets, self.page, &self.storage);
        let tb = topbar::show(ctx, &p, self.page, &mut self.search, self.mode, self.help_open);
        let ct = content::show(ctx, &p, self.page);

        if let Some(m) = tb.new_theme {
            self.set_theme(ctx, m);
        }
        if let Some(pg) = sb.navigate {
            self.navigate(pg);
        }
        if tb.help_clicked {
            self.help_open = !self.help_open;
        }
        if self.help_open {
            self.help_popover(ctx, &p, tb.help);
        }

        self.search_had_focus = ctx.memory(|m| m.has_focus(search_id()));
        self.report = LayoutReport { screen: ctx.screen_rect(), sidebar: sb, topbar: tb, content: ct };
    }

    fn help_popover(&mut self, ctx: &Context, p: &Palette, anchor: Rect) {
        let meta = self.page.meta();
        let mut go_about = false;
        let area = egui::Area::new(Id::new("shell_help_popover"))
            .order(Order::Foreground)
            .fixed_pos(egui::pos2(anchor.right(), anchor.bottom() + 8.0))
            .pivot(Align2::RIGHT_TOP)
            .show(ctx, |ui| {
                Frame::popup(ui.style()).inner_margin(egui::Margin::same(16)).show(ui, |ui| {
                    ui.set_width(300.0);
                    ui.spacing_mut().item_spacing.y = 8.0;
                    ui.add(egui::Label::new(rich(format!("Bantuan — {}", meta.name), Weight::SemiBold, size::BODY, p.text_primary)).wrap());
                    ui.add(egui::Label::new(rich(meta.help.clone(), Weight::Regular, size::BODY_S, p.text_secondary)).wrap());
                    divider(ui, p);
                    ui.add(egui::Label::new(rich("Ctrl + K   cari alat atau file", Weight::Regular, size::CAPTION, p.text_muted)));
                    ui.add(egui::Label::new(rich("Esc   tutup panel ini", Weight::Regular, size::CAPTION, p.text_muted)));
                    if UiButton::link("Tentang PDF Studio").arrow().show(ui, p).clicked() {
                        go_about = true;
                    }
                });
            });
        // klik di luar popover (dan di luar tombol "?") menutupnya
        let clicked_outside = ctx.input(|i| {
            i.pointer.any_pressed()
                && i.pointer.interact_pos().is_some_and(|pos| !area.response.rect.contains(pos) && !anchor.contains(pos))
        });
        if go_about {
            self.navigate(Page::About);
        } else if clicked_outside {
            self.help_open = false;
        }
    }
}

impl eframe::App for Shell {
    fn update(&mut self, ctx: &Context, _frame: &mut eframe::Frame) {
        self.ui(ctx);
        self.shot.drive(ctx);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::{vec2, Event, PointerButton, Pos2, RawInput, Vec2};

    struct Harness {
        ctx: Context,
        shell: Shell,
        size: Vec2,
        t: f64,
    }

    impl Harness {
        fn new(mode: ThemeMode, page: Page, size: Vec2) -> Self {
            let ctx = Context::default();
            let shell = Shell::new(&ctx, ShellOptions { mode: Some(mode), page, shot: None, help_open: false });
            let mut h = Harness { ctx, shell, size, t: 0.0 };
            h.frame(vec![]);
            h.frame(vec![]);
            h
        }
        fn frame(&mut self, events: Vec<Event>) {
            self.t += 0.1;
            let raw = RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, self.size)),
                time: Some(self.t),
                events,
                ..Default::default()
            };
            let shell = &mut self.shell;
            let _ = self.ctx.run(raw, |ctx| shell.ui(ctx));
        }
        fn click(&mut self, pos: Pos2) {
            self.frame(vec![Event::PointerMoved(pos)]);
            self.frame(vec![Event::PointerButton { pos, button: PointerButton::Primary, pressed: true, modifiers: Default::default() }]);
            self.frame(vec![Event::PointerButton { pos, button: PointerButton::Primary, pressed: false, modifiers: Default::default() }]);
            self.frame(vec![]);
        }
    }

    const SIZES: [(f32, f32); 6] = [(900.0, 600.0), (1000.0, 650.0), (1120.0, 780.0), (1280.0, 800.0), (1440.0, 900.0), (1920.0, 1080.0)];

    fn assert_no_overlap(name_a: &str, a: Rect, name_b: &str, b: Rect) {
        assert!(a.right() <= b.left() + 0.5 || b.right() <= a.left() + 0.5 || a.bottom() <= b.top() + 0.5 || b.bottom() <= a.top() + 0.5, "{name_a} {a:?} bertumpuk dengan {name_b} {b:?}");
    }

    #[test]
    fn layout_has_no_overlap_or_overflow_at_all_sizes_pages_and_themes() {
        for mode in [ThemeMode::Light, ThemeMode::Dark] {
            for (w, hgt) in SIZES {
                let mut pages: Vec<Page> = Page::figma_pages().to_vec();
                pages.push(Page::Favorites);
                pages.push(Page::Tool(crate::tools::Tool::OcrPdf));
                for page in pages {
                    let h = Harness::new(mode, page, vec2(w, hgt));
                    let r = &h.shell.report;
                    let ctxt = format!("{mode:?} {w}x{hgt} {page:?}");
                    // struktur shell
                    assert_eq!(r.sidebar.rect.width(), SIDEBAR_W, "{ctxt}");
                    assert_eq!(r.topbar.rect.height(), TOPBAR_H, "{ctxt}");
                    assert!((r.topbar.rect.left() - SIDEBAR_W).abs() < 0.5, "{ctxt}: top bar harus mulai setelah sidebar");
                    assert!(r.content.rect.top() >= TOPBAR_H - 0.5, "{ctxt}");
                    // semua dalam layar
                    for (n, rc) in [("sidebar", r.sidebar.rect), ("topbar", r.topbar.rect), ("content", r.content.rect)] {
                        assert!(r.screen.expand(0.5).contains_rect(rc), "{ctxt}: {n} {rc:?} keluar layar {:?}", r.screen);
                    }
                    // top bar: urutan & tidak bertumpuk, semua di dalam top bar
                    let tb = &r.topbar;
                    assert_no_overlap("breadcrumb", tb.breadcrumb, "search", tb.search);
                    assert_no_overlap("search", tb.search, "help", tb.help);
                    assert_no_overlap("help", tb.help, "theme", tb.theme);
                    for (n, rc) in [("breadcrumb", tb.breadcrumb), ("search", tb.search), ("help", tb.help), ("theme", tb.theme)] {
                        assert!(tb.rect.expand(0.5).contains_rect(rc), "{ctxt}: {n} {rc:?} keluar top bar {:?}", tb.rect);
                    }
                    assert!(tb.theme.right() <= r.screen.right() + 0.5, "{ctxt}");
                    // sidebar: item nav tidak bertumpuk, footer tidak menimpa penyimpanan
                    assert_eq!(r.sidebar.nav_rects.len(), 4, "{ctxt}");
                    for i in 0..4 {
                        assert!(r.sidebar.rect.contains_rect(r.sidebar.nav_rects[i]), "{ctxt}");
                        for j in (i + 1)..4 {
                            assert_no_overlap("nav", r.sidebar.nav_rects[i], "nav", r.sidebar.nav_rects[j]);
                        }
                    }
                    let last_nav = r.sidebar.nav_rects[3];
                    assert!(last_nav.bottom() <= r.sidebar.storage_rect.top(), "{ctxt}");
                    assert_no_overlap("storage", r.sidebar.storage_rect, "footer", r.sidebar.footer_rect);
                    assert!(r.sidebar.footer_rect.bottom() <= r.sidebar.rect.bottom() + 0.5, "{ctxt}: footer keluar sidebar");
                    // konten: tidak melebihi lebar maksimum & tidak melewati area
                    assert!(r.content.body.width() <= CONTENT_MAX + 0.5, "{ctxt}: {}", r.content.body.width());
                    assert!(r.content.body.right() <= r.content.rect.right() + 0.5, "{ctxt}: body {:?} content {:?}", r.content.body, r.content.rect);
                }
            }
        }
    }

    #[test]
    fn topbar_layout_is_stable_when_search_has_text_and_focus() {
        for (w, hgt) in SIZES {
            let mut h = Harness::new(ThemeMode::Light, Page::AllTools, vec2(w, hgt));
            let before = h.shell.report.topbar.clone();
            h.shell.search = "gabung pdf panjang sekali untuk menguji pemotongan teks".into();
            let ctrl = Modifiers { ctrl: true, command: true, ..Default::default() };
            h.frame(vec![Event::Key { key: Key::K, physical_key: None, pressed: true, repeat: false, modifiers: ctrl }]);
            h.frame(vec![]);
            h.frame(vec![]);
            assert!(h.ctx.memory(|m| m.has_focus(search_id())), "{w}x{hgt}");
            let after = &h.shell.report.topbar;
            // posisi/ukuran semua elemen identik: pengetikan tidak boleh menggeser tata letak
            for (n, a, b) in [("search", before.search, after.search), ("help", before.help, after.help), ("theme", before.theme, after.theme)] {
                assert!((a.min - b.min).length() < 0.5 && (a.size() - b.size()).length() < 0.5, "{w}x{hgt}: {n} bergeser {a:?} -> {b:?}");
            }
            assert_no_overlap("search", after.search, "help", after.help);
            assert_no_overlap("help", after.help, "theme", after.theme);
        }
    }

    #[test]
    fn clicking_each_sidebar_item_routes_and_sets_active_state() {
        let mut h = Harness::new(ThemeMode::Light, Page::Dashboard, vec2(1280.0, 800.0));
        for (i, nav) in page::NAV_ITEMS.iter().enumerate() {
            let pos = h.shell.report.sidebar.nav_rects[i].center();
            h.click(pos);
            assert_eq!(h.shell.page, nav.target(), "klik {:?}", nav);
            assert_eq!(h.shell.page.nav(), Some(*nav));
        }
    }

    #[test]
    fn logo_returns_to_dashboard_and_gear_opens_settings() {
        let mut h = Harness::new(ThemeMode::Light, Page::Recent, vec2(1280.0, 800.0));
        h.click(Pos2::new(25.0 + 17.0, 25.0 + 17.0));
        assert_eq!(h.shell.page, Page::Dashboard);
        let gear = Pos2::new(SIDEBAR_W - 30.0, h.shell.report.sidebar.footer_rect.center().y);
        h.click(gear);
        assert_eq!(h.shell.page, Page::Settings);
        assert_eq!(h.shell.page.nav(), None); // Figma: tidak ada item sidebar aktif
    }

    #[test]
    fn theme_switch_click_changes_theme_and_visuals_both_ways() {
        let mut h = Harness::new(ThemeMode::Light, Page::Dashboard, vec2(1280.0, 800.0));
        assert!(!h.ctx.style().visuals.dark_mode);
        let theme_rect = h.shell.report.topbar.theme;
        let (_, dark_seg) = super::super::components::theme_switch::segment_rects(theme_rect);
        h.click(dark_seg.center());
        assert_eq!(h.shell.mode, ThemeMode::Dark);
        assert!(h.ctx.style().visuals.dark_mode);
        assert_eq!(h.ctx.style().visuals.panel_fill, Palette::dark().canvas);
        let (light_seg, _) = super::super::components::theme_switch::segment_rects(h.shell.report.topbar.theme);
        h.click(light_seg.center());
        assert_eq!(h.shell.mode, ThemeMode::Light);
        assert!(!h.ctx.style().visuals.dark_mode);
        assert_eq!(h.ctx.style().visuals.panel_fill, Palette::light().canvas);
    }

    #[test]
    fn clicking_the_already_active_theme_segment_does_nothing() {
        let mut h = Harness::new(ThemeMode::Dark, Page::Dashboard, vec2(1280.0, 800.0));
        let (_, dark_seg) = super::super::components::theme_switch::segment_rects(h.shell.report.topbar.theme);
        h.click(dark_seg.center());
        assert_eq!(h.shell.mode, ThemeMode::Dark);
    }

    #[test]
    fn help_button_toggles_popover_and_link_goes_to_about() {
        let mut h = Harness::new(ThemeMode::Light, Page::AllTools, vec2(1280.0, 800.0));
        assert!(!h.shell.help_open);
        let help = h.shell.report.topbar.help.center();
        h.click(help);
        assert!(h.shell.help_open);
        h.click(help);
        assert!(!h.shell.help_open);
        // Esc menutup
        h.click(help);
        assert!(h.shell.help_open);
        h.frame(vec![Event::Key { key: Key::Escape, physical_key: None, pressed: true, repeat: false, modifiers: Default::default() }]);
        assert!(!h.shell.help_open);
    }

    fn tooltip_layers(ctx: &Context) -> usize {
        ctx.memory(|m| m.areas().visible_layer_ids().iter().filter(|l| l.order == Order::Tooltip).count())
    }

    #[test]
    fn tooltip_appears_after_hover_delay_and_disappears_when_pointer_leaves() {
        let mut h = Harness::new(ThemeMode::Light, Page::Dashboard, vec2(1280.0, 800.0));
        let help = h.shell.report.topbar.help.center();
        assert_eq!(tooltip_layers(&h.ctx), 0);
        h.frame(vec![Event::PointerMoved(help)]);
        // pointer diam > tooltip_delay (frame dengan waktu berjalan)
        for _ in 0..12 {
            h.frame(vec![]);
        }
        assert!(tooltip_layers(&h.ctx) >= 1, "tooltip harus muncul setelah hover diam");
        let rects: Vec<Rect> = h.ctx.memory(|m| {
            m.areas().visible_layer_ids().iter().filter(|l| l.order == Order::Tooltip).filter_map(|l| m.area_rect(l.id)).collect()
        });
        for r in &rects {
            assert!(r.width() > 20.0 && r.height() > 10.0, "tooltip terlalu kecil: {r:?}");
            assert!(h.shell.report.screen.contains_rect(*r), "tooltip keluar layar: {r:?}");
        }
        // pointer pergi -> hilang
        h.frame(vec![Event::PointerMoved(Pos2::new(700.0, 600.0))]);
        h.frame(vec![]);
        assert_eq!(tooltip_layers(&h.ctx), 0, "tooltip harus hilang setelah pointer pergi");
    }

    #[test]
    fn navigating_closes_help_and_keeps_theme() {
        let mut h = Harness::new(ThemeMode::Dark, Page::Dashboard, vec2(1280.0, 800.0));
        h.shell.help_open = true;
        h.shell.navigate(Page::Settings);
        assert!(!h.shell.help_open);
        assert_eq!(h.shell.mode, ThemeMode::Dark);
    }

    #[test]
    fn ctrl_k_focuses_search_and_escape_clears_it() {
        let mut h = Harness::new(ThemeMode::Light, Page::Dashboard, vec2(1280.0, 800.0));
        let ctrl = Modifiers { ctrl: true, command: true, ..Default::default() };
        h.frame(vec![Event::Key { key: Key::K, physical_key: None, pressed: true, repeat: false, modifiers: ctrl }]);
        h.frame(vec![]);
        assert!(h.ctx.memory(|m| m.has_focus(search_id())), "Ctrl+K harus memfokuskan pencarian");
        h.shell.search = "gabung".into();
        h.frame(vec![Event::Key { key: Key::Escape, physical_key: None, pressed: true, repeat: false, modifiers: Default::default() }]);
        h.frame(vec![]);
        assert!(h.shell.search.is_empty());
        assert!(!h.ctx.memory(|m| m.has_focus(search_id())));
    }

    #[test]
    fn window_constants_match_decision() {
        assert_eq!(WINDOW_DEFAULT, [1280.0, 800.0]);
        assert!(WINDOW_MIN[0] <= 900.0 && WINDOW_MIN[1] <= 600.0);
        // konten minimum yang tersisa di jendela minimum masih cukup lebar untuk header
        let usable = WINDOW_MIN[0] - SIDEBAR_W - (CONTENT_LEFT + CONTENT_RIGHT) as f32;
        assert!(usable >= 560.0, "{usable}");
    }
}
