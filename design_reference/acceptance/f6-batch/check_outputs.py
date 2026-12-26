"""Verify artifacts produced by the Windows UI runs recorded beside this script."""

import json
from pathlib import Path

import pymupdf

ROOT = Path(__file__).parent
SOURCE_TEXT = ["FIRST SOURCE", "SECOND SOURCE", "THIRD SOURCE"]


def record(name):
    return json.loads((ROOT / f"{name}.json").read_text(encoding="utf-8-sig"))["record"]


def check_pdf(name, doc):
    if name == "protect_pdf":
        import os

        assert doc.needs_pass
        assert not doc.authenticate("incorrect-test-password")
        assert doc.authenticate(os.environ["F6_FIXTURE_PASSWORD"])
    else:
        assert not doc.needs_pass

    texts = [page.get_text().strip() for page in doc]
    result = {"pages": len(doc), "text": texts}
    if name in ("remove_pages", "extract_pages"):
        assert texts == SOURCE_TEXT[::2]
    elif name == "organize_pdf":
        assert texts == [SOURCE_TEXT[2], *SOURCE_TEXT[:2]]
    elif name in ("scan_to_pdf", "jpg_to_pdf"):
        assert len(doc) == 2
        colors = [page.get_pixmap().pixel(int(page.rect.width / 2), int(page.rect.height / 2))
                  for page in doc]
        red, blue = colors
        assert red[0] > 200 and red[2] < 30 and blue[2] > 200 and blue[0] < 30
        sizes = [[round(page.rect.width, 2), round(page.rect.height, 2)] for page in doc]
        assert sizes == ([[595.28, 841.89]] * 2 if name == "scan_to_pdf" else [[240, 150], [150, 240]])
        result.update(dimensions=sizes, center_rgb=colors)
    elif name in ("word_to_pdf", "ppt_to_pdf", "excel_to_pdf"):
        assert len(doc) == 1 and "NATIVE ACCEPTANCE" in texts[0]
    elif name == "html_to_pdf":
        assert any("HTML ACCEPTANCE" in text and "Sample contents" in text for text in texts)
    elif name == "add_page_numbers":
        assert texts == [f"{text}\n{i} / 3" for i, text in enumerate(SOURCE_TEXT, 1)]
        boxes = [list(page.search_for(f"{i} / 3")[0]) for i, page in enumerate(doc, 1)]
        assert all(y > 800 and abs((left + right) / 2 - 297.5) < 5 for left, y, right, _ in boxes)
        result["number_rectangles"] = boxes
    elif name == "add_watermark":
        assert len(doc) == 3
        for page in doc:
            lines = [line for block in page.get_text("dict")["blocks"]
                     for line in block.get("lines", [])]
            matches = [(line["dir"], span["alpha"]) for line in lines for span in line["spans"]
                       if span["text"] == "RAHASIAF6 WATERMARK"]
            assert len(matches) == 1
            direction, alpha = matches[0]
            assert alpha == 51 and abs(direction[0] - 0.707) < 0.01 and direction[1] < 0
        result.update(opacity=0.2, rotation_degrees=45)
    elif name == "crop_pdf":
        assert texts == SOURCE_TEXT
        assert all(tuple(page.cropbox) == (20, 0, 575, 802) for page in doc)
        result["cropbox"] = list(doc[0].cropbox)
        result["mediabox"] = list(doc[0].mediabox)
    elif name in ("protect_pdf", "unlock_pdf-roundtrip", "sign_pdf"):
        assert texts == SOURCE_TEXT
        if name == "sign_pdf":
            assert [len(page.get_image_info()) for page in doc] == [0, 0, 1]
            box = pymupdf.Rect(doc[2].get_image_info()[0]["bbox"])
            assert box.x0 > doc[2].rect.width / 2 and box.y0 > doc[2].rect.height / 2
            result["signature_rectangle"] = list(box)
    elif name == "redact_pdf":
        assert texts == ["", "", ""] and all(len(page.get_images()) == 1 for page in doc)
        assert doc[0].get_pixmap().pixel(120, 100) == (0, 0, 0)
        result["black_sample_at"] = [120, 100]
    elif name == "translate_pdf":
        assert texts == ["Halo dunia."]
    elif name == "create_forms-fixed":
        assert len(doc) == 1 and all(label in texts[0] for label in
                                    ("F6 Sample Form", "Applicant Name", "Reference Code", "Halaman 1 dari 1"))
        assert len([drawing for drawing in doc[0].get_drawings()
                    if any(item[0] == "re" for item in drawing["items"])]) == 2
        assert not list(doc[0].widgets())
        result["static_boxes"] = 2
    return result


def main():
    names = """remove_pages extract_pages organize_pdf scan_to_pdf jpg_to_pdf word_to_pdf
        ppt_to_pdf excel_to_pdf html_to_pdf add_page_numbers add_watermark crop_pdf protect_pdf
        unlock_pdf-roundtrip sign_pdf compare_pdf redact_pdf translate_pdf""".split()
    if (ROOT / "create_forms-fixed.json").exists():
        names.append("create_forms-fixed")
    results = {}
    for name in names:
        row = record(name)
        output = Path(row["output_path"])
        assert row["status"] == "success" and output.stat().st_size == row["output_size_bytes"], name
        if name == "compare_pdf":
            report = output.read_text(encoding="utf-8")
            assert all(text in report for text in ("- FIRST SOURCE", "+ Hello world.", "- THIRD SOURCE"))
            details = {"contains_expected_diff": True}
        else:
            with pymupdf.open(output) as doc:
                details = check_pdf(name, doc)
        results[name] = {"history": f"{name}.json", "bytes": output.stat().st_size, **details}

    wrong = record("unlock_pdf-wrong-password")
    assert wrong["status"] == "failed" and "Password salah" in wrong["message"]
    assert not Path(wrong["output_path"]).exists()
    results["unlock_pdf-wrong-password"] = {"history": "unlock_pdf-wrong-password.json", "published": False}
    (ROOT / "checks.json").write_text(json.dumps(results, indent=2) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
