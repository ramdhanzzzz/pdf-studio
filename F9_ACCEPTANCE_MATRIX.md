# F9 — 32-Tool End-to-End Acceptance

Checkpoint: 23 December 2026. Unit test and backend evidence does not by itself equal native end-to-end PASS.

| # | Tool | Status | Native/independent evidence | Remaining native gap |
|---|---|---|---|---|
| 1 | Gabung PDF | PASS | F6.1 native/overwrite/history | — |
| 2 | Pisah PDF | PASS | Native ranges and split outputs | — |
| 3 | Hapus Halaman | PASS | Native page 2 removal and conflict | — |
| 4 | Ekstrak Halaman | PASS | Native 1,3 extraction | — |
| 5 | Organisasi PDF | PASS | Native order/duplicate/range checks | — |
| 6 | Scan ke PDF | PASS | Independent image/color/page checks | — |
| 7 | Kompres PDF | PASS | Native lossless submit/reopen | — |
| 8 | Perbaiki PDF | PASS | Repair evidence plus regression | — |
| 9 | OCR PDF | PASS | Native output independent text verification; genuine executable absence guest failed no output | — |
| 10 | JPG ke PDF | PASS | Native image/page verification | — |
| 11 | Word ke PDF | PASS | Genuine guest LO absence; valid DOCX text fallback; broken ZIP failed no output | Text-only limitation |
| 12 | PowerPoint ke PDF | PASS | Genuine guest LO absence; 3-page text fallback; broken ZIP failed no output | Text-only limitation |
| 13 | Excel ke PDF | PASS | Genuine guest LO absence; text fallback; broken ZIP failed no output | One worksheet limitation |
| 14 | HTML ke PDF | PASS | Browser/fallback/read-failure evidence | — |
| 15 | PDF ke JPG | PASS | Three JPEG native output | — |
| 16 | PDF ke Word | PASS | DOCX structure/text evidence | — |
| 17 | PDF ke PPT | PASS | PPTX structure/text evidence | — |
| 18 | PDF ke Excel | PASS | XLSX structure/text evidence | — |
| 19 | PDF ke PDF/A | PASS | Native Ghostscript and veraPDF evidence | — |
| 20 | Putar PDF | PASS | Native 90/180/270 checks | — |
| 21 | Tambah Nomor Halaman | PARTIAL | Default native PASS; custom backend PASS; latest native attempt submitted wrong independent PDF (`1/3`) | Custom native UI incomplete; format/start harness unreliability not a backend PASS
| 22 | Tambah Watermark | PASS | Native default/subset evidence | — |
| 23 | Edit PDF | PASS | Native preview/save evidence | — |
| 24 | Crop PDF | PASS | Native CropBox/MediaBox evidence | — |
| 25 | Buka Proteksi PDF | PASS | Round-trip and inline-encryption evidence | — |
| 26 | Proteksi PDF | PASS | Native password/owner evidence | — |
| 27 | Tanda Tangani PDF | PASS | Native visual signature evidence | — |
| 28 | Bandingkan PDF | PASS | Native different/identical/three-input evidence | — |
| 29 | Redaksi PDF | PASS | Native bounds/raster independent evidence | — |
| 30 | Buat Formulir | PASS | Native static forms evidence | — |
| 31 | Validasi PDF | PASS | Native verdict/history evidence | — |
| 32 | Terjemahkan PDF | PASS | Native EN/ID and failure evidence | — |

## Summary

- PASS: 31 workflows including true LibreOffice absence for Word/PPT/Excel.
- PARTIAL: 1 workflow: Add Page Numbers custom native UI.
- FAIL: 0 recorded.
- NOT TESTED: true executable-absence environment and custom native Add Page Numbers UI remain open.
