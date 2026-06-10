from __future__ import annotations

import json
from pathlib import Path

ROOT = Path(__file__).resolve().parent


def excalidraw_element(kind: str, x: int, y: int, w: int, h: int, text: str = "") -> dict:
    element = {
        "id": f"el-{abs(hash((kind, x, y, text))) % 10_000_000}",
        "type": kind,
        "x": x,
        "y": y,
        "width": w,
        "height": h,
        "angle": 0,
        "strokeColor": "#1e293b",
        "backgroundColor": "#f8fafc" if kind == "rectangle" else "transparent",
        "fillStyle": "solid",
        "strokeWidth": 2,
        "strokeStyle": "solid",
        "roughness": 1,
        "opacity": 100,
        "groupIds": [],
        "frameId": None,
        "roundness": {"type": 3} if kind == "rectangle" else None,
        "seed": abs(hash((x, y, kind))) % 2_147_483_647,
        "version": 1,
        "versionNonce": abs(hash((text, x))) % 2_147_483_647,
        "isDeleted": False,
        "boundElements": None,
        "updated": 1,
        "link": None,
        "locked": False,
    }
    if kind == "text":
        element.update(
            {
                "text": text,
                "fontSize": 18,
                "fontFamily": 1,
                "textAlign": "center",
                "verticalAlign": "middle",
                "containerId": None,
                "originalText": text,
                "lineHeight": 1.2,
            }
        )
    return element


def make_excalidraw():
    elements = []
    flows = [
        ("Seed Users", "Admin + James\nBond"),
        ("Admin Login", "Password ok\n2FA challenge"),
        ("Verify Admin", "Code checked\nJWT issued"),
        ("Create Tasks", "Admin creates\n5 tasks"),
        ("Assign Tasks", "3 tasks to\nJames Bond"),
        ("James Login", "2FA + JWT"),
        ("Staff Create", "POST /tasks\n403"),
        ("View Tasks 1", "DB read\ncache=false"),
        ("View Tasks 2", "Redis hit\ncache=true"),
    ]
    x, y = 40, 80
    for i, (title, body) in enumerate(flows):
        if i == 5:
            x, y = 40, 260
        elements.append(excalidraw_element("rectangle", x, y, 150, 80))
        elements.append(excalidraw_element("text", x + 8, y + 8, 134, 64, f"{title}\n{body}"))
        x += 190

    two_fa = [
        ("POST /auth/login", "Validate credentials"),
        ("Challenge", "Store code hash\nexpires in 5 min"),
        ("Email Log", "Dev endpoint\nreturns code"),
        ("Verify 2FA", "Reject wrong\nexpired reused"),
        ("JWT", "Issued only\nafter success"),
    ]
    x, y = 40, 470
    for title, body in two_fa:
        elements.append(excalidraw_element("rectangle", x, y, 150, 80))
        elements.append(excalidraw_element("text", x + 8, y + 8, 134, 64, f"{title}\n{body}"))
        x += 190

    payload = {
        "type": "excalidraw",
        "version": 2,
        "source": "task_system",
        "elements": elements,
        "appState": {"viewBackgroundColor": "#ffffff", "gridSize": None},
        "files": {},
    }
    (ROOT / "task_system_flow.excalidraw").write_text(json.dumps(payload, indent=2))


def pdf_escape(text: str) -> str:
    return text.replace("\\", "\\\\").replace("(", "\\(").replace(")", "\\)")


def draw_text(x: int, y: int, text: str, size: int = 10, bold: bool = False) -> str:
    font = "F2" if bold else "F1"
    return f"BT /{font} {size} Tf {x} {y} Td ({pdf_escape(text)}) Tj ET\n"


def draw_box(x: int, y: int, w: int, h: int, title: str, body: str) -> str:
    parts = [
        "0.95 0.97 1 rg\n",
        "0.12 0.18 0.28 RG\n",
        f"{x} {y} {w} {h} re B\n",
        "0 0 0 rg\n",
        draw_text(x + 10, y + h - 18, title, 9, True),
    ]
    for i, line in enumerate(body.split("\n")):
        parts.append(draw_text(x + 10, y + h - 34 - (i * 12), line, 8, False))
    return "".join(parts)


def draw_arrow(x1: int, y1: int, x2: int, y2: int) -> str:
    return f"0.15 0.39 0.92 RG 1.2 w {x1} {y1} m {x2} {y2} l S {x2 - 4} {y2 - 3} m {x2} {y2} l {x2 - 4} {y2 + 3} l S\n"


def make_pdf():
    width, height = 792, 612
    content = ["1 1 1 rg 0 0 792 612 re f\n"]
    content.append(draw_text(38, 575, "Task System Architecture and 2FA Flow", 18, True))
    content.append(draw_text(38, 548, "Validation User Flow", 13, True))

    boxes = [
        (38, 470, "Seed Users", "Admin + James\nBond"),
        (180, 470, "Admin Login", "Password ok\n2FA challenge"),
        (322, 470, "Verify Admin", "Code checked\nJWT issued"),
        (464, 470, "Create Tasks", "Admin creates\n5 tasks"),
        (606, 470, "Assign Tasks", "3 tasks to\nJames Bond"),
        (38, 360, "James Login", "2FA + JWT"),
        (180, 360, "Staff Create", "POST /tasks\n403 Forbidden"),
        (322, 360, "View Tasks 1", "DB read\ncache.hit=false"),
        (464, 360, "View Tasks 2", "Redis cache\ncache.hit=true"),
    ]
    for x, y, title, body in boxes:
        content.append(draw_box(x, y, 112, 58, title, body))
    for start_x, end_x in [(150, 180), (292, 322), (434, 464), (576, 606)]:
        content.append(draw_arrow(start_x, 499, end_x, 499))
    for start_x, end_x in [(150, 180), (292, 322), (434, 464)]:
        content.append(draw_arrow(start_x, 389, end_x, 389))

    content.append(draw_text(38, 320, "2FA Authentication Flow", 13, True))
    two_fa_boxes = [
        (38, 245, "POST /auth/login", "Validate credentials\nNo JWT returned"),
        (180, 245, "Challenge", "Hash code\nExpires in 5 min"),
        (322, 245, "Email Log", "Dev endpoint\nreturns code"),
        (464, 245, "POST /verify-2fa", "Reject wrong\nexpired reused"),
        (606, 245, "JWT", "Issued only\nafter success"),
    ]
    for x, y, title, body in two_fa_boxes:
        content.append(draw_box(x, y, 112, 58, title, body))
    for start_x, end_x in [(150, 180), (292, 322), (434, 464), (576, 606)]:
        content.append(draw_arrow(start_x, 274, end_x, 274))

    content.append(draw_text(38, 190, "Cache: Redis per-user key view-my-tasks:{user_id} stores assigned task payloads.", 10))
    content.append(draw_text(38, 173, "Invalidation: task assignment/update deletes the affected assignee Redis key.", 10))
    content.append(draw_text(38, 156, "Response metadata: cache.hit=false on DB load, cache.hit=true on Redis hit.", 10))

    stream = "".join(content).encode()
    objects = [
        b"<< /Type /Catalog /Pages 2 0 R >>",
        b"<< /Type /Pages /Kids [3 0 R] /Count 1 >>",
        f"<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {width} {height}] /Resources << /Font << /F1 4 0 R /F2 5 0 R >> >> /Contents 6 0 R >>".encode(),
        b"<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica >>",
        b"<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica-Bold >>",
        b"<< /Length " + str(len(stream)).encode() + b" >>\nstream\n" + stream + b"endstream",
    ]
    pdf = [b"%PDF-1.4\n"]
    offsets = [0]
    for i, obj in enumerate(objects, 1):
        offsets.append(sum(len(part) for part in pdf))
        pdf.append(f"{i} 0 obj\n".encode() + obj + b"\nendobj\n")
    xref_offset = sum(len(part) for part in pdf)
    pdf.append(f"xref\n0 {len(objects) + 1}\n".encode())
    pdf.append(b"0000000000 65535 f \n")
    for offset in offsets[1:]:
        pdf.append(f"{offset:010d} 00000 n \n".encode())
    pdf.append(
        f"trailer << /Size {len(objects) + 1} /Root 1 0 R >>\nstartxref\n{xref_offset}\n%%EOF\n".encode()
    )
    (ROOT / "task_system_flow.pdf").write_bytes(b"".join(pdf))


if __name__ == "__main__":
    make_excalidraw()
    make_pdf()
    print(ROOT / "task_system_flow.excalidraw")
    print(ROOT / "task_system_flow.pdf")
