use std::path::PathBuf;
use std::process::{Command, Stdio};

/// Shows a notification, replacing `previous` if given, and returns its id.
pub fn notify(title: &str, body: &str, icon: &str, previous: Option<&str>) -> Option<String> {
    let mut cmd = Command::new("notify-send");
    cmd.args(["-a", "Convext", "-i", icon, "-p"]);
    if let Some(id) = previous {
        cmd.args(["-r", id]);
    }
    let output = cmd.arg("--").arg(title).arg(escape(body)).output().ok()?;
    let id = String::from_utf8_lossy(&output.stdout).trim().to_string();
    (!id.is_empty()).then_some(id)
}

/// Notification bodies are parsed as markup.
fn escape(text: &str) -> String {
    text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}

/// Selects the created files in the file manager.
pub fn reveal(paths: &[PathBuf]) {
    let uris: Vec<String> = paths.iter().map(|p| format!("'{}'", file_uri(p))).collect();
    let _ = Command::new("gdbus")
        .args([
            "call",
            "--session",
            "--dest=org.freedesktop.FileManager1",
            "--object-path=/org/freedesktop/FileManager1",
            "--method=org.freedesktop.FileManager1.ShowItems",
        ])
        .arg(format!("[{}]", uris.join(", ")))
        .arg("")
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();
}

fn file_uri(path: &std::path::Path) -> String {
    use std::os::unix::ffi::OsStrExt;
    let mut uri = String::from("file://");
    for &byte in path.as_os_str().as_bytes() {
        if byte.is_ascii_alphanumeric() || b"/-._~".contains(&byte) {
            uri.push(byte as char);
        } else {
            uri.push_str(&format!("%{byte:02X}"));
        }
    }
    uri
}

#[cfg(test)]
mod tests {
    #[test]
    fn uri_escapes_quotes_and_unicode() {
        let uri = super::file_uri(std::path::Path::new("/a/ş 'x'.png"));
        assert_eq!(uri, "file:///a/%C5%9F%20%27x%27.png");
    }
}
