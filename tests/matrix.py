#!/usr/bin/python3
"""Runs every conversion the menu offers on generated sample files.

usage: tests/matrix.py PATH_TO_CONVEXT [CATEGORY...]
"""

import concurrent.futures
import os
import pathlib
import subprocess
import sys
import tempfile

ROOT = pathlib.Path(__file__).resolve().parent.parent
sys.path.insert(0, str(ROOT / "assets"))
sys.dont_write_bytecode = True
import convext_menu as menu  # noqa: E402

binary = os.path.abspath(sys.argv[1])
wanted = sys.argv[2:] or list(menu.CONVERSIONS)
# A name with characters that trip careless tools.
STEM = "ör'nek 100%: [ş]"

MAGIC = {
    "png": b"\x89PNG", "jpg": b"\xff\xd8\xff", "webp": b"RIFF", "gif": b"GIF8", "bmp": b"BM",
    "ico": b"\0\0\1\0", "pdf": b"%PDF", "docx": b"PK", "xlsx": b"PK", "pptx": b"PK", "odt": b"PK",
    "ods": b"PK", "odp": b"PK", "epub": b"PK", "mkv": b"\x1aE\xdf\xa3", "webm": b"\x1aE\xdf\xa3",
    "avi": b"RIFF", "wav": b"RIFF", "flac": b"fLaC", "ogg": b"OggS", "opus": b"OggS",
    "aiff": b"FORM", "vtt": b"WEBVTT",
}
TEXT = {"txt", "md", "html", "csv", "srt", "vtt"}


def sh(*args):
    subprocess.run(args, check=True, stdin=subprocess.DEVNULL, capture_output=True)


def convert(code, path):
    run = subprocess.run([binary, "--quiet", "--convext", code, path], capture_output=True,
                         text=True, timeout=100)
    return run.stdout.splitlines(), run.stderr.strip()


def samples(d):
    def p(ext):
        return str(d / f"{STEM}.{ext}")

    made = {}
    if "image" in wanted:
        sh("magick", "-size", "61x41", "xc:#ff000080", "png:" + p("png"))
        made["image"] = p("png")
    if "video" in wanted:
        sh("ffmpeg", "-y", "-f", "lavfi", "-i", "testsrc=d=1:s=321x241", "-f", "lavfi", "-i",
           "sine=d=1", "-c:v", "ffv1", "-c:a", "flac", "file:" + p("mkv"))
        made["video"] = p("mkv")
    if "audio" in wanted:
        sh("ffmpeg", "-y", "-f", "lavfi", "-i", "sine=d=1", "file:" + p("wav"))
        made["audio"] = p("wav")
    if {"doc", "pdf", "slides"} & set(wanted):
        pathlib.Path(p("html")).write_text(
            "<meta charset=utf-8><h1>Başlık</h1><p>ğüşiöç yazı</p>", encoding="utf-8")
        made["doc"] = p("html")
    if "pdf" in wanted:
        os.rename(convert("DOC_CONVERT:pdf", p("html"))[0][0], p("pdf"))
        made["pdf"] = p("pdf")
    if "sheet" in wanted:
        pathlib.Path(p("csv")).write_text("ad;not\n\"Ali; Veli\";ğş5\n", encoding="utf-8")
        made["sheet"] = p("csv")
    if "slides" in wanted:
        # A minimal flat ODP is enough for LibreOffice.
        fodp = d / "deck.fodp"
        ns = "urn:oasis:names:tc:opendocument:xmlns:"
        fodp.write_text(
            '<?xml version="1.0" encoding="UTF-8"?>\n'
            f'<office:document xmlns:office="{ns}office:1.0" xmlns:draw="{ns}drawing:1.0" '
            f'xmlns:text="{ns}text:1.0" xmlns:svg="{ns}svg-compatible:1.0" office:version="1.3" '
            'office:mimetype="application/vnd.oasis.opendocument.presentation"><office:body>'
            "<office:presentation>" + "".join(
                f'<draw:page draw:name="s{i}"><draw:frame svg:x="2cm" svg:y="2cm" svg:width="9cm" '
                f'svg:height="3cm"><draw:text-box><text:p>Slayt {i}</text:p></draw:text-box>'
                "</draw:frame></draw:page>" for i in (1, 2))
            + "</office:presentation></office:body></office:document>", encoding="utf-8")
        sh("libreoffice", f"-env:UserInstallation=file://{d}/profile", "--headless",
           "--convert-to", "ppt", "--outdir", str(d), str(fodp))
        os.rename(d / "deck.ppt", p("ppt"))
        made["slides"] = p("ppt")
    if "sub" in wanted:
        pathlib.Path(p("ass")).write_text(
            "[Script Info]\nScriptType: v4.00+\n\n[Events]\nFormat: Layer, Start, End, Style, "
            "Name, MarginL, MarginR, MarginV, Effect, Text\n"
            "Dialogue: 0,0:00:01.00,0:00:02.00,Default,,0,0,0,,Şu ığdır\n", encoding="cp1254")
        made["sub"] = p("ass")
    return made


def check(cat, code, path):
    fmt = code.split(":")[1]
    outputs, error = convert(code, path)
    if not outputs:
        return code, "FAIL", error
    for out in outputs:
        data = pathlib.Path(out).read_bytes()
        if not data.startswith(MAGIC.get(fmt, b"")):
            return code, "FAIL", f"wrong content {data[:12]!r}"
        if fmt in TEXT and not any(c in data.decode() for c in "ğşŞ"):
            return code, "FAIL", "Turkish text lost"
        if fmt in {"mp4", "mov", "mkv", "webm", "avi", "mp3", "m4a", "aac"}:
            streams = subprocess.run(
                ["ffprobe", "-v", "error", "-show_entries", "stream=codec_type", "-of", "csv=p=0",
                 "file:" + out], capture_output=True, text=True).stdout.split()
            need = {"audio"} if cat == "audio" or fmt == "mp3" else {"audio", "video"}
            if set(s.strip(",") for s in streams) != need:
                return code, "FAIL", f"streams {streams}"
    return code, "ok", f"{len(outputs)} file(s)"


def main():
    with tempfile.TemporaryDirectory(dir=os.environ.get("MATRIX_TMP")) as tmp:
        made = samples(pathlib.Path(tmp))
        jobs = [(c, f"{menu.CONVERSIONS[c][0]}:{fmt}", made[c]) for c in wanted
                for fmt, _ in menu.CONVERSIONS[c][1]]
        with concurrent.futures.ThreadPoolExecutor(4) as pool:
            results = list(pool.map(lambda job: check(*job), jobs))
        for code, status, note in results:
            print(f"{status:4} {code:22} {note}")
        failed = sum(status != "ok" for _, status, _ in results)
        print(f"{len(results) - failed}/{len(results)} ok")
        for category, source in made.items():
            assert os.path.exists(source), f"{category} source vanished"
        sys.exit(bool(failed))


main()
