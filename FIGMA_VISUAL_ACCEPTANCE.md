# Figma Visual Acceptance

Source of truth: https://www.figma.com/design/CFMRGUEZZUoCn55SJjLlWa/

Status represents evidence currently available in the repository; it does not imply untested pages or states PASS.

| Page / item | 1280×800 | 900×600 | Light/Dark | Status | Evidence / limitation |
|---|---|---|---|---|---|
| Dashboard | Captured | Captured | Both | PASS | Home picker to Editor and F5 fixture evidence: `design_reference/acceptance/f7-final-followup/` |
| All Tools | Captured | Captured | Both | PARTIAL | Grid/category captured; favorite add/remove and complete keyboard coverage remain open |
| Merge PDF | Captured | Captured | Both | PARTIAL | F6.1 native overwrite evidence; full keyboard/loading/error state coverage remains open |
| Split PDF | Captured | Captured | Both | PARTIAL | `1-2,3` and split outputs verified; other modes and full keyboard remain open |
| Compress PDF | Captured | Captured | Both | PASS | Native lossless submit and reopened output verified |
| Editor | Captured | Captured | Both | PARTIAL | Preview/page navigation/save verified; focus order remains open |
| Convert | Captured | Captured | Both | PARTIAL | PDF→Word verified; routing persistence and remaining routes remain open |
| Recent | Captured | Captured | Both | PARTIAL | Success/failure/missing/no-output fixtures captured; row actions are not implemented |
| Settings | Captured | Captured | Both | PARTIAL | Theme and export-folder persistence evidence exists; complete focus/state coverage remains open |
| About | Captured | Captured | Both | PASS | Native captures and Figma comparison evidence |
| Favorites | Captured | Captured | Both | PARTIAL | Empty/populated/add/remove/restart verified; keyboard/focus remains open |

## Interaction/evidence

- Modal overwrite: PASS in 1280×800 and 900×600 × Light/Dark at `design_reference/acceptance/f7-modals/`.
- Favorite/settings/split/editor/convert interaction: PASS for captured scenarios at `design_reference/acceptance/f7-interaction/`.
- Split/editor evidence: `design_reference/acceptance/f7-split-editor/`.
- Visual captures/comparison: `design_reference/acceptance/f7-final-followup/` and `design_reference/acceptance/shell-900/`.
- Contrast remediation: token audit at `design_reference/acceptance/f7-contrast-remediation/contrast-tokens.csv`; token scope PASS as recorded, but full native state audit remains open.

## Accessibility limitations

- Tab/Shift+Tab order and focus ring: PARTIAL.
- Focus trap: overwrite modal has native keyboard evidence; full dialog coverage remains open.
- Narrator actual audio: NOT TESTED; Narrator process started and Dashboard UIA captured, but no audio/transcript evidence.
- UIA names: PARTIAL to the controls evidenced in captures/traces.

## Logo

- Original source: `assets/ui/logo.svg`.
- Runtime PNG: `assets/ui/logo.png`; masked/resize implementation: `src/ui/assets.rs`.
- The supplied original filename `About logo(1).svg` was not found in the workspace. No equivalent source was replaced or retraced.
- App/window icon: implemented in `src/main.rs` using `assets/ui/logo.png`; installer icon: `assets/ui/logo.ico` in Inno Setup; exact SVG source remains `assets/ui/logo.svg`.

## Pembaruan 25 Desember 2026 — halaman Semua Alat (desain 02)

- Halaman **Semua Alat** di Shell UI sudah disesuaikan dengan desain 02: baris filter 5 tab, 12 kartu unggulan pada tab Semua, dan 20 tool backend lain lewat tab kategori.
- Bukti visual build 25-12-2026: `D:\Semester 5\PAI\beta-evidence\screens\tools.png`, `tools_dark.png` (dari exe ZIP), serta capture 1440 request dan perbandingan target di `D:\Semester 5\PAI\beta-evidence\all-tools-release\`.
- Interaksi (klik tab, filter, klik kartu, toggle favorit) lulus test harness `ui::shell::tests::all_tools_page_layout_tabs_navigation_and_favorites`; status native manual/Narrator tetap **PARTIAL / NOT TESTED** (lihat `BETA_RELEASE_REPORT.md`).
- Keputusan yang dipertahankan: sidebar/topbar Shell saat ini, breadcrumb tanpa nomor frame, penyimpanan terhitung otomatis, bintang favorit tersembunyi saat istirahat.
