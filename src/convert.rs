use crate::output::{WorkDir, publish};
use crate::text;
use std::ffi::OsStr;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

type Result<T> = std::result::Result<T, String>;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Kind {
    Image,
    Video,
    Audio,
    Pdf,
    Document,
    Sheet,
    Slides,
    Subtitle,
}

/// Parses a menu action such as `IMG_CONVERT:webp`.
pub fn parse_action(code: &str) -> Option<(Kind, &str)> {
    let (prefix, format) = code.split_once("_CONVERT:")?;
    let (kind, formats): (Kind, &[&str]) = match prefix {
        "IMG" => (
            Kind::Image,
            &["png", "jpg", "webp", "avif", "heic", "gif", "bmp", "tiff", "ico", "pdf"],
        ),
        "VID" => (Kind::Video, &["mp4", "mov", "mkv", "webm", "avi", "gif", "mp3"]),
        "AUD" => (
            Kind::Audio,
            &["mp3", "wav", "flac", "m4a", "aac", "ogg", "opus", "aiff"],
        ),
        "PDF" => (Kind::Pdf, &["docx", "txt", "md", "html", "epub", "png", "jpg"]),
        "DOC" => (
            Kind::Document,
            &["pdf", "docx", "odt", "epub", "md", "txt", "html", "png", "jpg"],
        ),
        "SHEET" => (Kind::Sheet, &["xlsx", "ods", "csv", "pdf", "html", "md"]),
        "SLIDES" => (Kind::Slides, &["pdf", "pptx", "odp", "png", "jpg"]),
        "SUB" => (Kind::Subtitle, &["vtt", "srt", "txt"]),
        _ => return None,
    };
    formats.contains(&format).then_some((kind, format))
}

/// Converts one file and returns the created files, placed next to it.
pub fn convert(input: &Path, kind: Kind, format: &str, suffix: &str) -> Result<Vec<PathBuf>> {
    if !input.is_file() {
        return Err("Dosya bulunamadı.".to_string());
    }
    let work = WorkDir::new()?;
    let job = Job { input, format, work: &work };
    match kind {
        Kind::Image => job.image()?,
        Kind::Video => job.video()?,
        Kind::Audio => job.audio()?,
        Kind::Pdf => job.pdf()?,
        Kind::Document => job.document()?,
        Kind::Sheet => job.sheet()?,
        Kind::Slides => job.slides()?,
        Kind::Subtitle => job.subtitle()?,
    }

    let mut results: Vec<PathBuf> = fs::read_dir(work.out())
        .map_err(|e| e.to_string())?
        .flatten()
        .map(|entry| entry.path())
        .filter(|p| p.metadata().is_ok_and(|m| m.is_file() && m.len() > 0))
        .collect();
    results.sort();
    if results.is_empty() {
        return Err("Dönüştürme çıktı üretmedi.".to_string());
    }

    let dir = input.parent().unwrap_or(Path::new("/"));
    let stem = input.file_stem().unwrap_or_default().to_string_lossy();
    let several = results.len() > 1;
    results
        .iter()
        .map(|result| {
            let page = result.file_stem().unwrap_or_default().to_string_lossy();
            let name = if several {
                format!("{stem}{suffix}_{page}")
            } else {
                format!("{stem}{suffix}")
            };
            publish(result, dir, &name, format)
        })
        .collect()
}

struct Job<'a> {
    input: &'a Path,
    format: &'a str,
    work: &'a WorkDir,
}

impl Job<'_> {
    fn out_file(&self) -> PathBuf {
        self.work.out().join(format!("out.{}", self.format))
    }

    fn input_ext(&self) -> String {
        extension(self.input)
    }

    fn image(&self) -> Result<()> {
        // ImageMagick gives characters such as ':' '%' '[' a meaning in file
        // names, so it only sees a neutral link.
        let link = self.work.path().join(format!("input.{}", self.input_ext()));
        std::os::unix::fs::symlink(self.input, &link).map_err(|e| e.to_string())?;
        let mut source = link.into_os_string();
        let animated = matches!(self.input_ext().as_str(), "gif" | "webp")
            && matches!(self.format, "gif" | "webp");
        if !animated {
            source.push("[0]");
        }

        // ImageMagick 6 (older Debian and Ubuntu) has no `magick` command.
        let has_magick = Command::new("magick")
            .arg("-version")
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .is_ok();
        let mut cmd = Command::new(if has_magick { "magick" } else { "convert" });
        cmd.args(["-background", "none"]).arg(source).arg("-auto-orient");
        match self.format {
            "jpg" => {
                cmd.args(["-background", "white", "-alpha", "remove", "-quality", "92"]);
            }
            "pdf" | "bmp" => {
                cmd.args(["-background", "white", "-alpha", "remove"]);
            }
            "ico" => {
                cmd.args(["-resize", "256x256>"]);
            }
            _ => {}
        }
        run(cmd.arg(self.out_file()))
    }

    fn video(&self) -> Result<()> {
        // H.264 in yuv420p needs even dimensions.
        const EVEN: &str = "scale=trunc(iw/2)*2:trunc(ih/2)*2";
        let args: &[&str] = match self.format {
            "mp4" | "mov" => &[
                "-vf", EVEN, "-c:v", "libx264", "-preset", "fast", "-crf", "20", "-pix_fmt",
                "yuv420p", "-c:a", "aac", "-b:a", "192k", "-movflags", "+faststart",
            ],
            "mkv" => &[
                "-vf", EVEN, "-c:v", "libx264", "-preset", "fast", "-crf", "20", "-pix_fmt",
                "yuv420p", "-c:a", "aac", "-b:a", "192k",
            ],
            "webm" => &[
                "-c:v", "libvpx-vp9", "-crf", "30", "-b:v", "0", "-row-mt", "1", "-cpu-used", "3",
                "-c:a", "libopus", "-b:a", "128k",
            ],
            "avi" => &["-c:v", "mpeg4", "-q:v", "4", "-c:a", "libmp3lame", "-q:a", "2"],
            "gif" => &[
                "-filter_complex",
                "fps=12,scale='min(480,iw)':-1:flags=lanczos,split[a][b];[a]palettegen[p];[b][p]paletteuse",
            ],
            _ => &["-vn", "-c:a", "libmp3lame", "-q:a", "2"],
        };
        self.ffmpeg(&[], args)
    }

    fn audio(&self) -> Result<()> {
        // These containers can carry the album cover along.
        const COVER: &[&str] = &[
            "-map", "0:a:0", "-map", "0:v?", "-c:v", "copy", "-disposition:v", "attached_pic",
        ];
        const PLAIN: &[&str] = &["-map", "0:a:0", "-vn"];
        let codec: &[&str] = match self.format {
            "mp3" => &["-c:a", "libmp3lame", "-q:a", "2"],
            "m4a" | "aac" => &["-c:a", "aac", "-b:a", "192k"],
            "wav" => &["-c:a", "pcm_s16le"],
            "flac" => &["-c:a", "flac"],
            "ogg" => &["-c:a", "libvorbis", "-q:a", "6"],
            "opus" => &["-c:a", "libopus", "-b:a", "128k"],
            _ => &["-c:a", "pcm_s16be"],
        };
        if matches!(self.format, "mp3" | "m4a" | "flac")
            && self.ffmpeg(&[], &[COVER, codec].concat()).is_ok()
        {
            return Ok(());
        }
        self.ffmpeg(&[], &[PLAIN, codec].concat())
    }

    fn ffmpeg(&self, before: &[&str], after: &[&str]) -> Result<()> {
        let mut cmd = Command::new("ffmpeg");
        cmd.args(["-nostdin", "-v", "error", "-y"]).args(before);
        // The file: prefix keeps names with a colon from being read as a URL.
        cmd.arg("-i").arg(file_url(self.input));
        run(cmd.args(after).arg(self.out_file()))
    }

    fn pdf(&self) -> Result<()> {
        match self.format {
            "png" | "jpg" => self.render_pages(self.input),
            "txt" | "md" => run(Command::new("pdftotext")
                .args(["-enc", "UTF-8", "-nopgbrk"])
                .arg(self.input)
                .arg(self.out_file()))
            .and_then(|()| {
                let text = fs::read_to_string(self.out_file()).unwrap_or_default();
                if text.trim().is_empty() {
                    return Err("PDF içinde metin yok (taranmış belge olabilir).".to_string());
                }
                Ok(())
            }),
            "html" => run(Command::new("pdftohtml")
                .args(["-s", "-i", "-noframes", "-enc", "UTF-8", "-q"])
                .arg(self.input)
                .arg(self.out_file())),
            _ => self.office(self.input, self.format, Some("writer_pdf_import")),
        }
    }

    fn document(&self) -> Result<()> {
        if self.input_ext() == "epub" {
            return self.epub();
        }
        self.document_from(self.input)
    }

    /// LibreOffice cannot read EPUB, so pandoc turns it into DOCX first.
    fn epub(&self) -> Result<()> {
        let docx = self.work.path().join("book.docx");
        run(Command::new("pandoc").arg(self.input).arg("-o").arg(&docx))?;
        if self.format == "docx" {
            return fs::rename(&docx, self.out_file()).map_err(|e| e.to_string());
        }
        self.document_from(&docx)
    }

    fn document_from(&self, source: &Path) -> Result<()> {
        // Without this, HTML opens in a web mode that cannot export to DOCX.
        let in_filter = match extension(source).as_str() {
            "html" | "htm" => Some("HTML (StarWriter)"),
            "txt" => Some("Text (encoded):UTF8"),
            _ => None,
        };
        match self.format {
            "png" | "jpg" => self.render_pages(&self.office_pdf(source, in_filter)?),
            "html" => self.office(source, "html:HTML (StarWriter):EmbedImages", in_filter),
            "txt" => {
                self.office(source, "txt:Text (encoded):UTF8", in_filter)?;
                self.strip_bom()
            }
            format => self.office(source, format, in_filter),
        }
    }

    fn sheet(&self) -> Result<()> {
        let in_filter = match self.input_ext().as_str() {
            "csv" | "tsv" => {
                let bytes = fs::read(self.input).map_err(|e| e.to_string())?;
                let sep = text::csv_separator(&text::decode(&bytes)) as u32;
                // LibreOffice charset ids: 76 = UTF-8, 35 = Windows-1254.
                let charset = if std::str::from_utf8(&bytes).is_ok() { 76 } else { 35 };
                Some(format!("Text - txt - csv (StarCalc):{sep},34,{charset}"))
            }
            _ => None,
        };
        let in_filter = in_filter.as_deref();
        const CSV: &str = "csv:Text - txt - csv (StarCalc):44,34,76";
        match self.format {
            "csv" => self.office(self.input, CSV, in_filter),
            "html" => self.office(self.input, "html:HTML (StarCalc):EmbedImages", in_filter),
            "md" => {
                let dir = self.work.path().join("csv");
                let csv = office_to(self.input, CSV, in_filter, &dir, self.work)?;
                let bytes = fs::read(csv).map_err(|e| e.to_string())?;
                let table = text::csv_to_markdown(&text::decode(&bytes));
                fs::write(self.out_file(), table).map_err(|e| e.to_string())
            }
            format => self.office(self.input, format, in_filter),
        }
    }

    fn slides(&self) -> Result<()> {
        match self.format {
            "png" | "jpg" => self.render_pages(&self.office_pdf(self.input, None)?),
            format => self.office(self.input, format, None),
        }
    }

    fn subtitle(&self) -> Result<()> {
        let bytes = fs::read(self.input).map_err(|e| e.to_string())?;
        let source = self.work.path().join(format!("input.{}", self.input_ext()));
        fs::write(&source, text::decode(&bytes)).map_err(|e| e.to_string())?;
        let to_text = self.format == "txt";
        let target = if to_text {
            self.work.path().join("plain.srt")
        } else {
            self.out_file()
        };
        run(Command::new("ffmpeg")
            .args(["-nostdin", "-v", "error", "-y", "-i"])
            .arg(&source)
            .arg(&target))?;
        if to_text {
            let srt = fs::read_to_string(&target).map_err(|e| e.to_string())?;
            fs::write(self.out_file(), text::srt_to_text(&srt)).map_err(|e| e.to_string())?;
        }
        Ok(())
    }

    fn strip_bom(&self) -> Result<()> {
        let bytes = fs::read(self.out_file()).map_err(|e| e.to_string())?;
        if let Some(rest) = bytes.strip_prefix(b"\xef\xbb\xbf") {
            fs::write(self.out_file(), rest).map_err(|e| e.to_string())?;
        }
        Ok(())
    }

    fn render_pages(&self, pdf: &Path) -> Result<()> {
        let flag = if self.format == "jpg" { "-jpeg" } else { "-png" };
        run(Command::new("pdftoppm")
            .args([flag, "-r", "200"])
            .arg(pdf)
            .arg(self.work.out().join("sayfa")))
    }

    fn office_pdf(&self, source: &Path, in_filter: Option<&str>) -> Result<PathBuf> {
        office_to(source, "pdf", in_filter, &self.work.path().join("pdf"), self.work)
    }

    /// Converts with LibreOffice and stores the result as the job's output.
    fn office(&self, source: &Path, target: &str, in_filter: Option<&str>) -> Result<()> {
        let dir = self.work.path().join("office");
        let made = office_to(source, target, in_filter, &dir, self.work)?;
        fs::rename(made, self.out_file()).map_err(|e| e.to_string())
    }
}

fn office_to(
    source: &Path,
    target: &str,
    in_filter: Option<&str>,
    dir: &Path,
    work: &WorkDir,
) -> Result<PathBuf> {
    // A private profile works even while the user has LibreOffice open.
    let mut profile = std::ffi::OsString::from("-env:UserInstallation=file://");
    profile.push(work.path().join("profile"));
    let mut cmd = Command::new("libreoffice");
    cmd.arg(profile).arg("--headless");
    if let Some(filter) = in_filter {
        cmd.arg(format!("--infilter={filter}"));
    }
    cmd.args(["--convert-to", target, "--outdir"]).arg(dir).arg(source);
    run(&mut cmd)?;
    let ext = target.split(':').next().unwrap_or(target);
    // LibreOffice can exit with 0 without writing anything.
    fs::read_dir(dir)
        .ok()
        .and_then(|entries| entries.flatten().map(|e| e.path()).find(|p| extension(p) == ext))
        .ok_or_else(|| "LibreOffice bu dosyayı dönüştüremedi.".to_string())
}

fn extension(path: &Path) -> String {
    path.extension()
        .and_then(OsStr::to_str)
        .unwrap_or_default()
        .to_ascii_lowercase()
}

fn file_url(path: &Path) -> std::ffi::OsString {
    let mut url = std::ffi::OsString::from("file:");
    url.push(path);
    url
}

fn run(cmd: &mut Command) -> Result<()> {
    let program = cmd.get_program().to_string_lossy().into_owned();
    let output = cmd
        .stdin(Stdio::null())
        .output()
        .map_err(|e| match e.kind() {
            std::io::ErrorKind::NotFound => format!("{program} kurulu değil."),
            _ => format!("{program}: {e}"),
        })?;
    if output.status.success() {
        return Ok(());
    }
    let stderr = String::from_utf8_lossy(&output.stderr);
    let last = stderr.lines().rev().find(|l| !l.trim().is_empty());
    Err(format!("{program}: {}", last.unwrap_or("bilinmeyen hata")))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_known_conversions_are_accepted() {
        assert_eq!(parse_action("IMG_CONVERT:webp"), Some((Kind::Image, "webp")));
        assert_eq!(parse_action("IMG_CONVERT:../x"), None);
        assert_eq!(parse_action("ACT_MOVE_ORGANIZED"), None);
        assert_eq!(parse_action("ARC_CONVERT:zip"), None);
    }
}
