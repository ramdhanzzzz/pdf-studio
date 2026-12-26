# F7 Accessibility Acceptance

Checkpoint: 23 December 2026

| Check | Status | Evidence | Remaining |
|---|---|---|---|
| UIA Dashboard names/roles | PASS for captured Dashboard | `design_reference/acceptance/f7-narrator-uia/dashboard-uia.txt` | This is not full-page or Narrator audio PASS |
| Overwrite modal keyboard/focus | PASS for native evidence | `design_reference/acceptance/f7-modals/` | Full dialog coverage remains open |
| Search UIA name | PASS for captured Split state | Historical F7 UIA evidence | Not generalized to all controls |
| Tab/Shift+Tab/focus ring | PARTIAL | Tab and Shift+Tab native 24 controls × 4 profiles; 24 named/0 unnamed in both directions | Focus ring visuals and activation across all states remain open |
| Narrator real audio | NOT TESTED | Narrator process 11584 started and Dashboard UIA captured | No audio/transcript evidence |
| Light/Dark 1280×800 | PARTIAL | Captures and interaction evidence | Native full-state/focus audit open |
| Light/Dark 900×600 | PARTIAL | Captures and interaction evidence | Native full-state/focus audit open |
| Populated Favorites/Recent/Settings | PARTIAL | Existing native captures | Complete keyboard/focus and missing-output actions remain open |

## Acceptance rule

Narrator PASS requires audible or transcript-backed verification across navigation, controls, dialogs, status changes, and errors. UIA capture alone is not Narrator PASS.
