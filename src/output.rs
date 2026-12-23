use std::fs::{self, OpenOptions};
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};

/// A private work folder that is deleted when it goes out of scope.
pub struct WorkDir(PathBuf);

impl WorkDir {
    pub fn new() -> Result<Self, String> {
        static COUNTER: AtomicU32 = AtomicU32::new(0);
        let base = dirs::cache_dir()
            .unwrap_or_else(std::env::temp_dir)
            .join("convext");
        let name = format!(
            "work-{}-{}",
            std::process::id(),
            COUNTER.fetch_add(1, Ordering::Relaxed)
        );
        let path = base.join(name);
        // A leftover from a crashed process that had the same id.
        let _ = fs::remove_dir_all(&path);
        fs::create_dir_all(path.join("out")).map_err(|e| e.to_string())?;
        Ok(Self(path))
    }

    pub fn path(&self) -> &Path {
        &self.0
    }

    /// Folder that holds only finished results.
    pub fn out(&self) -> PathBuf {
        self.0.join("out")
    }
}

impl Drop for WorkDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// Moves `result` to `dir/stem.ext` and never replaces an existing file:
/// when the name is taken it tries `stem-2.ext`, `stem-3.ext` and so on.
pub fn publish(result: &Path, dir: &Path, stem: &str, ext: &str) -> Result<PathBuf, String> {
    for n in 1..10_000 {
        let name = if n == 1 {
            format!("{stem}.{ext}")
        } else {
            format!("{stem}-{n}.{ext}")
        };
        let target = dir.join(name);
        // create_new reserves the name atomically.
        match OpenOptions::new().write(true).create_new(true).open(&target) {
            Ok(_) => {}
            Err(e) if e.kind() == ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(format!("{}: {e}", target.display())),
        }
        let moved = fs::rename(result, &target)
            .or_else(|_| fs::copy(result, &target).map(|_| ()));
        if let Err(e) = moved {
            let _ = fs::remove_file(&target);
            return Err(format!("{}: {e}", target.display()));
        }
        return Ok(target);
    }
    Err("Boş dosya adı bulunamadı.".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn publish_keeps_existing_files() {
        let work = WorkDir::new().unwrap();
        let dir = work.out();
        for n in 0..3 {
            let src = work.path().join("src");
            fs::write(&src, format!("{n}")).unwrap();
            publish(&src, &dir, "a", "txt").unwrap();
        }
        assert_eq!(fs::read_to_string(dir.join("a.txt")).unwrap(), "0");
        assert_eq!(fs::read_to_string(dir.join("a-2.txt")).unwrap(), "1");
        assert_eq!(fs::read_to_string(dir.join("a-3.txt")).unwrap(), "2");
    }
}
