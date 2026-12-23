import os
import shutil
import gi

try:
    gi.require_version("Nautilus", "4.1")
except ValueError:
    try:
        gi.require_version("Nautilus", "4.0")
    except ValueError:
        pass

try:
    gi.require_version("Gtk", "4.0")
except ValueError:
    pass

from gi.repository import Gio, GLib, GObject, Gtk, Nautilus


def enable_cascading_dropdowns_on_widget(widget) -> None:
    """
    Walks the GTK4 widget tree inside Nautilus and sets Gtk.PopoverMenuFlags.NESTED
    on every Gtk.PopoverMenu so submenus cascade out as separate dropdown popovers
    instead of replacing the menu page in-place.
    """
    if widget is None:
        return
    try:
        if isinstance(widget, Gtk.PopoverMenu):
            if widget.get_flags() != Gtk.PopoverMenuFlags.NESTED:
                widget.set_flags(Gtk.PopoverMenuFlags.NESTED)
        child = widget.get_first_child()
        while child is not None:
            enable_cascading_dropdowns_on_widget(child)
            child = child.get_next_sibling()
    except Exception:
        pass


def patch_all_nautilus_menus() -> bool:
    try:
        for toplevel in Gtk.Window.list_toplevels():
            enable_cascading_dropdowns_on_widget(toplevel)
    except Exception:
        pass
    return False


def resolve_binary() -> str | None:
    local = os.path.expanduser("~/.local/bin/convext")
    if os.access(local, os.X_OK):
        return local
    return shutil.which("convext")


IMAGE_EXTS = {"png", "jpg", "jpeg", "webp", "gif", "bmp", "tiff", "tif", "svg", "heic", "heif", "avif", "ico"}
VIDEO_EXTS = {"mp4", "mov", "mkv", "webm", "avi", "wmv", "flv", "m4v"}
AUDIO_EXTS = {"mp3", "wav", "flac", "m4a", "aac", "ogg", "opus", "aiff", "wma"}
PDF_EXTS = {"pdf"}
DOC_EXTS = {"docx", "doc", "odt", "pages", "md", "markdown", "txt", "rtf", "html", "htm", "epub"}
SHEET_EXTS = {"csv", "xlsx", "xls", "ods", "numbers", "tsv"}
SLIDES_EXTS = {"pptx", "ppt", "odp", "key"}
SUB_EXTS = {"srt", "vtt", "ass", "sub"}


# Category -> (action prefix, [(target format, menu label)])
CONVERSIONS = {
    "image": ("IMG_CONVERT", [
        ("png", "PNG Formatına Dönüştür (.png)"),
        ("jpg", "JPG Formatına Dönüştür (.jpg)"),
        ("webp", "WEBP Formatına Dönüştür (.webp)"),
        ("avif", "AVIF Formatına Dönüştür (.avif)"),
        ("heic", "HEIC Formatına Dönüştür (.heic)"),
        ("gif", "GIF Formatına Dönüştür (.gif)"),
        ("bmp", "BMP Formatına Dönüştür (.bmp)"),
        ("tiff", "TIFF Formatına Dönüştür (.tiff)"),
        ("ico", "ICO İkona Dönüştür (.ico)"),
        ("pdf", "PDF Belgesine Dönüştür (.pdf)"),
    ]),
    "video": ("VID_CONVERT", [
        ("mp4", "MP4 Formatına Dönüştür (.mp4)"),
        ("mov", "MOV Formatına Dönüştür (.mov)"),
        ("mkv", "MKV Formatına Dönüştür (.mkv)"),
        ("webm", "WEBM Formatına Dönüştür (.webm)"),
        ("avi", "AVI Formatına Dönüştür (.avi)"),
        ("gif", "GIF Animasyona Dönüştür (.gif)"),
        ("mp3", "Sesi Ayıkla — MP3 (.mp3)"),
    ]),
    "audio": ("AUD_CONVERT", [
        ("mp3", "MP3 Formatına Dönüştür (.mp3)"),
        ("wav", "WAV Formatına Dönüştür (.wav)"),
        ("flac", "FLAC Formatına Dönüştür (.flac)"),
        ("m4a", "M4A Formatına Dönüştür (.m4a)"),
        ("aac", "AAC Formatına Dönüştür (.aac)"),
        ("ogg", "OGG Formatına Dönüştür (.ogg)"),
        ("opus", "OPUS Formatına Dönüştür (.opus)"),
        ("aiff", "AIFF Formatına Dönüştür (.aiff)"),
    ]),
    "pdf": ("PDF_CONVERT", [
        ("docx", "Word Belgesine Dönüştür (.docx)"),
        ("txt", "Düz Metne Dönüştür (.txt)"),
        ("md", "Markdown'a Dönüştür (.md)"),
        ("html", "HTML Sayfasına Dönüştür (.html)"),
        ("epub", "EPUB E-Kitaba Dönüştür (.epub)"),
        ("png", "Sayfaları PNG Görsele Dönüştür (.png)"),
        ("jpg", "Sayfaları JPG Görsele Dönüştür (.jpg)"),
    ]),
    "doc": ("DOC_CONVERT", [
        ("pdf", "PDF Belgesine Dönüştür (.pdf)"),
        ("docx", "Word Belgesine Dönüştür (.docx)"),
        ("odt", "LibreOffice ODT'ye Dönüştür (.odt)"),
        ("epub", "EPUB E-Kitaba Dönüştür (.epub)"),
        ("md", "Markdown'a Dönüştür (.md)"),
        ("txt", "Düz Metne Dönüştür (.txt)"),
        ("html", "HTML Sayfasına Dönüştür (.html)"),
        ("png", "PNG Görsele Dönüştür (.png)"),
        ("jpg", "JPG Görsele Dönüştür (.jpg)"),
    ]),
    "sheet": ("SHEET_CONVERT", [
        ("xlsx", "Excel Tablosuna Dönüştür (.xlsx)"),
        ("csv", "CSV Tablosuna Dönüştür (.csv)"),
        ("ods", "LibreOffice ODS'ye Dönüştür (.ods)"),
        ("pdf", "PDF Belgesine Dönüştür (.pdf)"),
        ("html", "HTML Tablosuna Dönüştür (.html)"),
        ("md", "Markdown Tablosuna Dönüştür (.md)"),
    ]),
    "slides": ("SLIDES_CONVERT", [
        ("pdf", "PDF Belgesine Dönüştür (.pdf)"),
        ("pptx", "PowerPoint'e Dönüştür (.pptx)"),
        ("odp", "LibreOffice ODP'ye Dönüştür (.odp)"),
        ("png", "Slaytları PNG Görsele Dönüştür (.png)"),
        ("jpg", "Slaytları JPG Görsele Dönüştür (.jpg)"),
    ]),
    "sub": ("SUB_CONVERT", [
        ("vtt", "WebVTT Formatına Dönüştür (.vtt)"),
        ("srt", "SubRip Formatına Dönüştür (.srt)"),
        ("txt", "Düz Metne Dönüştür (.txt)"),
    ]),
}


def detect_category(path: str) -> str:
    lower = path.lower()
    ext = os.path.splitext(lower)[1].lstrip(".")
    if ext in IMAGE_EXTS:
        return "image"
    if ext in VIDEO_EXTS:
        return "video"
    if ext in AUDIO_EXTS:
        return "audio"
    if ext in PDF_EXTS:
        return "pdf"
    if ext in DOC_EXTS:
        return "doc"
    if ext in SHEET_EXTS:
        return "sheet"
    if ext in SLIDES_EXTS:
        return "slides"
    if ext in SUB_EXTS:
        return "sub"
    return "generic"


def get_ext(path: str) -> str:
    lower = path.lower()
    return os.path.splitext(lower)[1].lstrip(".")


def send_convext_command(action_code: str, paths: list[str]) -> None:
    binary = resolve_binary()
    if binary is None:
        return
    # Gio reaps the finished process, so no zombies pile up in Nautilus.
    Gio.Subprocess.new([binary, "--convext", action_code, *paths], Gio.SubprocessFlags.NONE)


class ConvextMenuExtension(GObject.GObject, Nautilus.MenuProvider):
    def __init__(self):
        super().__init__()
        self._counter = 0
        GLib.idle_add(patch_all_nautilus_menus)

    def _make_item(self, label: str, action_code: str, paths: list[str], tip: str = "") -> Nautilus.MenuItem:
        self._counter += 1
        safe_id = f"Convext::Item_{self._counter}_{action_code.replace(':', '_')}"
        item = Nautilus.MenuItem(name=safe_id, label=label, tip=tip or label)
        item.connect("activate", self._on_activate, action_code, paths)
        return item

    def _on_activate(self, _menu_item, action_code: str, paths: list[str]):
        send_convext_command(action_code, paths)

    def get_file_items(self, *args):
        # Ensure all Nautilus context menu popovers use Gtk.PopoverMenuFlags.NESTED
        # so every submenu opens in its own separate cascading dropdown!
        patch_all_nautilus_menus()
        GLib.idle_add(patch_all_nautilus_menus)

        files = args[-1] if args else []
        if not files:
            return []

        paths = []
        for f in files:
            try:
                loc = f.get_location()
                if loc is not None:
                    p = loc.get_path()
                    if p:
                        paths.append(p)
            except Exception:
                pass

        if not paths:
            return []

        # Only offer conversions when every selected file is of the same kind.
        categories = {detect_category(p) for p in paths}
        if len(categories) != 1 or any(os.path.isdir(p) for p in paths):
            return []
        # EPUB input needs pandoc; LibreOffice cannot read it.
        if any(get_ext(p) == "epub" for p in paths) and shutil.which("pandoc") is None:
            return []
        conversion = CONVERSIONS.get(categories.pop())
        if conversion is None:
            return []
        prefix, targets = conversion
        current_exts = {get_ext(p) for p in paths}

        self._counter += 1
        root_item = Nautilus.MenuItem(
            name=f"Convext::RootMenu_{self._counter}",
            label="Convext Menü",
            tip="Dosyayı başka bir formata dönüştür",
        )
        root_menu = Nautilus.Menu()
        root_item.set_submenu(root_menu)
        for fmt, label in targets:
            if current_exts != {fmt}:
                root_menu.append_item(self._make_item(label, f"{prefix}:{fmt}", paths))

        return [root_item]
