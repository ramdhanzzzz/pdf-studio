# F9 — Product Finalization Audit

Status: PARTIAL

## Tool inventory

- Detailed 32-tool status matrix: `F9_ACCEPTANCE_MATRIX.md`.

- 32 tools exist in `src/tools.rs::Tool` and `GROUPS`.
- Native shell/backend routing exists for the tool catalog.
- No placeholder/mock submit implementation was found in the 32-tool backend mapping.
- Legacy UI remains functional and default, preserving F0–F5 behavior.

## Audit results

- Export priority and overwrite protection: implemented and historically verified.
- History/favorites/settings persistence: implemented and evidenced.
- Error handling: backend/native exceptions largely map to job failure; no universal claim can be made without full F6 native matrix.
- About/help: implemented; dependency and limitation text exist.
- Create Forms: static form limitation explicitly documented.
- Job running states: no fake progress; indeterminate progress state is documented.

## Remaining F9 items

- Complete custom native UI evidence for Add Page Numbers; LO/Tesseract absence evidence is complete.
- Complete F7 native keyboard/focus/Narrator evidence and Figma final comparison.
- Complete F10 clean-machine packaging/test.

No F9 implementation change is justified by the current audit until a proven runtime defect is found.

## Latest verification

- Full locked test suite: 166 passed, 0 failed.
- Native Tab/Shift+Tab: 24 named, 0 unnamed, across 4 profiles.
- Native page numbers default: PASS.
- Custom page numbers backend: PASS independently; latest native UI attempt submitted 1/3 on page2 instead of expected Halaman7, so custom native UI remains PARTIAL.
- LibreOffice absence: PASS in genuine isolated guest for Word/PPT/Excel fallback and invalid ZIP.
- Tesseract absence: PASS in genuine isolated guest; OCR failed no output.
- F8 active-close and 7-cycle idle: PASS.
- Final installer and per-user install/uninstall smoke: PASS.
- Clean-machine VM: PARTIAL; installer install/uninstall and APPDATA preservation verified, full shell/legacy/shortcut/workflow evidence remains open.
