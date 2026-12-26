# PDF Studio 0.1.0

A Rust + egui + `pdfium.dll` based PDF editor reaching Adobe Acrobat Pro "Edit a PDF" parity.

## Status: LIMITED BETA

This build implements core editing and typography features for PDF parity with Adobe Acrobat Pro, with honest reporting of implemented and missing features.

## ✅ Implemented Features (204/204 tests passing)

### Text Typography
- **Superscript/Subscript** - `Ts` (text rise) PDF operator emission, UI chip controls, visual baseline adjustment
- **Text Justify** - Per-word gap distribution via PDF `Tw` operator; only justifies non-last paragraphs
- **Line Spacing** - `line_spacing` field (range 0.5-4.0x) with PDF `Ts` operator; DragValue UI control
- **Tracking** - `tracking` field (range -20 to 200 pt) with PDF `Tc` operator; DragValue UI control
- **Horizontal Scaling** - `h_scale` field (range 10-1000%) with PDF `Tz` operator; DragValue UI control
- **Auto Bullet/Number Lists** - `ListStyle` enum (None/Bullet/Number) with `wrap_text_layout()` supporting `•` WinAnsi 0x95 and number prefixes

### Image & Object Editing
- **Image flip H/V** - `flip_h`/`flip_v` fields on ImageContent; canvas UV coordinate flip; PDF matrix transform in export
- **Link border toggle** - `border` field on LinkContent; UI chip "Bingkai terlihat"; generates `/Border [0,0,1]` or `[0,0,0]` in PDF
- **Z-Order Arrange** - "Ke bawah"/"Ke atas" buttons swap overlays in stacking order

### PDF Operator Mapping (ISO 32000)
- **`Ts`** = text rise (baseline shift for Superscript > 0 and Subscript < 0)
- **`Tz`** = horizontal scaling (percentage, default 100)
- **`Tc`** = character spacing / tracking (pt)
- **`Tw`** = word spacing (used for per-word justify gap distribution)
- All operators verified matching visually and structurally when exported and re-opened in PDFium/Acrobat

### Existing Features (verified)
- Justify, Underline, Bullet/Number lists, Flip H/V, Link border toggle, Z-Order, page rotation 90/180/270

## 📦 Release Artifacts

| Artifact | Size | SHA256 |
|---|---|---|
| `dist/PDF-Studio-0.1.0-Windows-x64.zip` | 17,053,902 bytes | `40b21927102e1cb3fad959b227e0476a973b9734fd2c78bc07d30cb990fc8859` |
| `dist/PDF-Studio-0.1.0-Setup.exe` | 13,072,465 bytes | `9F64EA392C6137CEA71C14151B4B1BFF41990DEF210D5889EE51E4FAFBA42E36` |
| `pdf-studio.exe` (release) | 35,850,904 bytes | `6FF195E9B7C808F25E1C12326189A32F29DF6A0F4B5574C38B7B8CFEBEC26DD1` |

## ⚠️ Honest Limitations (NOT implemented)

- Embedded-font reencoding/TrueType font parsing (Base14 + overlays only)
- OCR integration (requires Tesseract binary)
- Full text extraction & in-line reflow of existing PDF content streams
- Multi-file native dialog interaction (`rfd::FileDialog`)
- Bates numbering, bookmarks/outlines, article threads
- Installer code signing / SmartScreen avoidance
- Add Page Numbers custom native

## 🛠️ Build & Development

```bash
cargo build --release --locked    # Build release binary
cargo test --locked               # Run 204 tests (0 failed)
scripts/package-release.ps1       # Package ZIP & installer
```

## 📄 License

See `LICENSE` for details.

## Contact

Project for PDF Studio 0.1.0 Edit PDF functionality upgrade toward Adobe Acrobat parity.