use crate::models::{InstalledApp, ProviderError, SourceId};
use crate::runner::{CommandRunner, SystemRunner};
use std::path::Path;

pub struct FlatpakProvider {
    runner: Box<dyn CommandRunner>,
}

impl FlatpakProvider {
    pub fn system() -> Self {
        Self {
            runner: Box::new(SystemRunner),
        }
    }

    pub fn with_runner(runner: Box<dyn CommandRunner>) -> Self {
        Self { runner }
    }
}

impl super::Provider for FlatpakProvider {
    fn id(&self) -> SourceId {
        SourceId::Flatpak
    }

    fn detect(&self) -> bool {
        Path::new("/usr/bin/flatpak").exists()
    }

    fn list(&self) -> Result<Vec<InstalledApp>, ProviderError> {
        let out = self
            .runner
            .output(
                "/usr/bin/flatpak",
                &[
                    "list",
                    "--app",
                    "--columns=name,ref,installation,version,size",
                ],
            )
            .map_err(|e| ProviderError::CommandFailed {
                program: "flatpak".into(),
                message: e.to_string(),
            })?;
        Ok(parse_flatpak_list(&out))
    }
}

/// Parses `flatpak list --app --columns=name,ref,installation,version,size` (tab-separated).
pub fn parse_flatpak_list(output: &str) -> Vec<InstalledApp> {
    output
        .lines()
        .filter_map(|line| {
            let mut fields = line.split('\t');
            let name = fields.next()?.trim();
            let app_ref = fields.next()?.trim();
            let scope = fields.next()?.trim();
            if app_ref.split('/').count() < 3 || scope.is_empty() {
                return None;
            }
            let name = if name.is_empty() { app_ref } else { name };
            let version = fields
                .next()
                .map(str::trim)
                .filter(|v| !v.is_empty())
                .map(str::to_string);
            let size_bytes = fields.next().and_then(parse_human_size);
            let mut app = InstalledApp::new(
                format!("flatpak:{scope}:{app_ref}"),
                name.to_string(),
                SourceId::Flatpak,
            );
            app.version = version;
            app.scope = Some(scope.to_string());
            app.size_bytes = size_bytes;
            Some(app)
        })
        .collect()
}

/// Parses flatpak's human-readable sizes ("1.1 MB", "946.3 kB") into bytes.
pub fn parse_human_size(s: &str) -> Option<u64> {
    let s = s.trim();
    let mut parts = s.split_whitespace();
    let value: f64 = parts.next()?.parse().ok()?;
    let unit = parts.next().unwrap_or("B").to_ascii_lowercase();
    let multiplier = match unit.as_str() {
        "b" | "byte" | "bytes" => 1.0,
        "kb" => 1_000.0,
        "kib" => 1024.0,
        "mb" => 1_000_000.0,
        "mib" => 1_048_576.0,
        "gb" => 1_000_000_000.0,
        "gib" => 1_073_741_824.0,
        _ => return None,
    };
    (value.is_finite() && value >= 0.0 && parts.next().is_none())
        .then_some((value * multiplier).round() as u64)
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = "Signal\torg.signal.Signal/x86_64/stable\tuser\t7.36.0\t276.0 MB\n\
        Spotify\tcom.spotify.Client/x86_64/stable\tsystem\t1.2.52\t574.0 MB\n\
        Telegram Desktop\torg.telegram.desktop/x86_64/stable\tsystem\t5.9.0\t168.0 MB\n";

    #[test]
    fn parses_flatpak_rows() {
        let apps = parse_flatpak_list(SAMPLE);
        assert_eq!(apps.len(), 3);
        let signal = &apps[0];
        assert_eq!(signal.id, "flatpak:user:org.signal.Signal/x86_64/stable");
        assert_eq!(signal.name, "Signal");
        assert_eq!(signal.version.as_deref(), Some("7.36.0"));
        assert_eq!(signal.size_bytes, Some(276_000_000));
        assert!(!signal.heuristic);
        assert_eq!(signal.scope.as_deref(), Some("user"));
        let twins = parse_flatpak_list("Signal\torg.signal.Signal/x86_64/stable\tuser\t\t\nSignal\torg.signal.Signal/x86_64/stable\tsystem\t\t\n");
        assert_eq!(twins.len(), 2);
        assert_ne!(twins[0].id, twins[1].id);
    }

    #[test]
    fn parses_human_sizes() {
        assert_eq!(parse_human_size("946.3 kB"), Some(946_300));
        assert_eq!(parse_human_size("1.1 MB"), Some(1_100_000));
        assert_eq!(parse_human_size("2.0 GiB"), Some(2_147_483_648));
        assert_eq!(parse_human_size("512"), Some(512));
        assert_eq!(parse_human_size("junk"), None);
    }
}
