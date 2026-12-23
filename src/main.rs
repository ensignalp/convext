mod config;
mod convert;
mod desktop;
mod output;
mod text;

use std::path::{Path, PathBuf};
use std::process::ExitCode;

const USAGE: &str = "Kullanım: convext [--quiet] --convext <TÜR>_CONVERT:<format> DOSYA...
Örnek:    convext --convext IMG_CONVERT:webp foto.png
--quiet   Bildirim gösterme, dosya yöneticisini açma";

fn main() -> ExitCode {
    let mut args: Vec<_> = std::env::args_os().skip(1).collect();
    let quiet = args.first().is_some_and(|a| a == "--quiet");
    if quiet {
        args.remove(0);
    }
    if args.len() < 3 || args[0] != "--convext" {
        eprintln!("{USAGE}");
        return ExitCode::from(2);
    }
    let code = args[1].to_string_lossy();
    let Some((kind, format)) = convert::parse_action(&code) else {
        eprintln!("Bilinmeyen işlem: {code}\n{USAGE}");
        return ExitCode::from(2);
    };

    let config = config::Config::load();
    let files = &args[2..];
    let started = if quiet {
        None
    } else {
        let body = match files {
            [one] => format!("{} → {}", file_name(Path::new(one)), format.to_uppercase()),
            many => format!("{} dosya → {}", many.len(), format.to_uppercase()),
        };
        desktop::notify("Dönüştürülüyor…", &body, "document-send-symbolic", None)
    };

    let mut created: Vec<PathBuf> = Vec::new();
    let mut errors: Vec<String> = Vec::new();
    for file in files {
        let result = std::path::absolute(file)
            .map_err(|e| e.to_string())
            .and_then(|p| convert::convert(&p, kind, format, &config.default_output_suffix));
        match result {
            Ok(mut outputs) => created.append(&mut outputs),
            Err(e) => errors.push(format!("{}: {e}", file_name(Path::new(file)))),
        }
    }

    for path in &created {
        println!("{}", path.display());
    }
    for error in &errors {
        eprintln!("{error}");
    }
    if !quiet {
        let (title, icon) = match (created.is_empty(), errors.is_empty()) {
            (_, true) => ("Dönüştürüldü", "emblem-ok-symbolic"),
            (false, false) => ("Bazı dosyalar dönüştürülemedi", "dialog-warning-symbolic"),
            (true, false) => ("Dönüştürülemedi", "dialog-error-symbolic"),
        };
        let body = match (errors.is_empty(), created.as_slice()) {
            (true, [one]) => file_name(one),
            (true, many) => format!("{} dosya hazır", many.len()),
            _ => errors.join("\n"),
        };
        desktop::notify(title, &body, icon, started.as_deref());
        if config.auto_reveal_in_file_manager && !created.is_empty() {
            desktop::reveal(&created);
        }
    }
    if errors.is_empty() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

fn file_name(path: &Path) -> String {
    path.file_name().unwrap_or_default().to_string_lossy().into_owned()
}
