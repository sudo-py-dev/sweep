use crate::models::{InstalledApp, ProviderError, SourceId};
use std::fs;
use std::os::unix::ffi::OsStrExt;
use std::path::{Path, PathBuf};

/// AppImages have no registry: detection is a best-effort scan of common
/// locations, always labeled heuristic in the UI.
pub struct AppImageProvider {
    scan_dirs: Vec<PathBuf>,
}

impl AppImageProvider {
    pub fn system() -> Self {
        let mut dirs = Vec::new();
        if let Some(home) = std::env::var_os("HOME") {
            let home = PathBuf::from(home);
            dirs.push(home.join(".local/bin"));
            dirs.push(home.join("Applications"));
        }
        dirs.push(PathBuf::from("/opt"));
        Self { scan_dirs: dirs }
    }

    pub fn with_dirs(scan_dirs: Vec<PathBuf>) -> Self {
        Self { scan_dirs }
    }
}

impl super::Provider for AppImageProvider {
    fn id(&self) -> SourceId {
        SourceId::AppImage
    }

    fn detect(&self) -> bool {
        self.scan_dirs.iter().any(|d| d.is_dir())
    }

    fn list(&self) -> Result<Vec<InstalledApp>, ProviderError> {
        Ok(scan_appimages(&self.scan_dirs))
    }
}

pub fn scan_appimages(dirs: &[PathBuf]) -> Vec<InstalledApp> {
    let mut apps = Vec::new();
    for dir in dirs {
        let entries = match fs::read_dir(dir) {
            Ok(e) => e,
            Err(_) => continue,
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if !entry.file_type().is_ok_and(|kind| kind.is_file()) {
                continue;
            }
            let is_appimage = path
                .extension()
                .and_then(|e| e.to_str())
                .map(|e| e.eq_ignore_ascii_case("appimage"))
                .unwrap_or(false);
            if !is_appimage {
                continue;
            }
            let file_name = entry.file_name().to_string_lossy().into_owned();
            let size_bytes = entry.metadata().ok().map(|m| m.len());
            let mut app = InstalledApp::new(path_id(&path), file_name.clone(), SourceId::AppImage);
            app.version = guess_version(&file_name);
            app.size_bytes = size_bytes;
            app.heuristic = true;
            apps.push(app);
        }
    }
    apps.sort_by_cached_key(|app| app.name.to_lowercase());
    apps
}

fn path_id(path: &Path) -> String {
    let mut id = String::from("appimage:");
    for &byte in path.as_os_str().as_bytes() {
        if byte.is_ascii_alphanumeric() || b"/._- ".contains(&byte) {
            id.push(char::from(byte));
        } else {
            use std::fmt::Write;
            let _ = write!(id, "%{byte:02X}");
        }
    }
    id
}

/// Best-effort version guess from names like "kdenlive-24.12.0-x86_64.AppImage".
pub fn guess_version(file_name: &str) -> Option<String> {
    let stem = Path::new(file_name).file_stem()?.to_str()?;
    for part in stem.split('-') {
        if !part.is_empty() && part.chars().next()?.is_ascii_digit() && part.contains('.') {
            return Some(part.to_string());
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_dir(tag: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "sweep-appimage-test-{}-{}",
            tag,
            std::process::id()
        ));
        fs::create_dir(&dir).unwrap();
        dir
    }

    #[test]
    fn finds_appimages_case_insensitively() {
        let dir = temp_dir("scan");
        fs::write(dir.join("Obsidian.AppImage"), b"fake").unwrap();
        fs::write(dir.join("kdenlive-24.12.0-x86_64.appimage"), b"fake2").unwrap();
        fs::write(dir.join("notes.txt"), b"nope").unwrap();

        std::os::unix::fs::symlink(dir.join("notes.txt"), dir.join("shortcut.AppImage")).unwrap();
        let apps = scan_appimages(std::slice::from_ref(&dir));
        assert_eq!(apps.len(), 2);
        assert!(apps.iter().all(|a| a.heuristic));
        let kd = apps.iter().find(|a| a.name.contains("kdenlive")).unwrap();
        assert_eq!(kd.version.as_deref(), Some("24.12.0"));
        assert_eq!(kd.size_bytes, Some(5));

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn missing_dirs_are_skipped() {
        let dirs = vec![PathBuf::from("/definitely/not/a/real/dir/sweep")];
        assert!(scan_appimages(&dirs).is_empty());
    }

    #[test]
    fn guesses_versions() {
        assert_eq!(guess_version("Obsidian.AppImage"), None);
        assert_eq!(
            guess_version("kdenlive-24.12.0-x86_64.AppImage"),
            Some("24.12.0".to_string())
        );
    }
}
