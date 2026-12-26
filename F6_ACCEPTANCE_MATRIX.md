# F6 Acceptance Matrix

Checkpoint: 23 December 2026

| Area | Status | Evidence | Limitation |
|---|---|---|---|
| 31 workflow evidence rows | PASS | `F6_F8_VERIFICATION_MATRIX.md` and acceptance evidence, with genuine guest LO/Tesseract absence | Historical PASS retained; no rerun required without change |
| Word to PDF | PASS | Genuine guest absence; valid DOCX text-only fallback; broken ZIP failed no output | Text-only limitation |
| PowerPoint to PDF | PASS | Genuine guest absence; PPTX 3-page text fallback; broken ZIP failed no output | Text-only limitation |
| Excel to PDF | PASS | Genuine guest absence; XLSX text fallback; broken ZIP failed no output | One worksheet limitation |
| Add Page Numbers default | PASS native | Default 1/3–3/3 bottom-center history and independent PDF verification | `design_reference/acceptance/f6-add-page-numbers-final/` |
| Add Page Numbers custom | PARTIAL | Backend custom page=2, format=Halaman 1, start=7, top-right; PyMuPDF verification; latest native run submitted page2/top-right but output remained 1/3 and could not prove format/start | Native custom UI run incomplete; harness could not reliably set format/start, no PASS claim
| LibreOffice executable unavailable | PASS | Guest `where soffice` exit 1; fixed paths false; valid/invalid Office evidence | Text-only fallback and Excel one worksheet limitation accepted


## Backend custom verification

- Output: `custom_nomor_backend.pdf`
- Pages: 3
- Label: `Halaman 7` only on page 2
- Position: top-right
- Source changed: no
