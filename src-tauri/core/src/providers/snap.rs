use crate::models::{InstalledApp, ProviderError, SourceId};
use crate::protected::is_protected;
use crate::runner::{CommandRunner, SystemRunner};
use std::path::Path;

pub struct SnapProvider {
    runner: Box<dyn CommandRunner>,
}

impl SnapProvider {
    pub fn system() -> Self {
        Self {
            runner: Box::new(SystemRunner),
        }
    }

    pub fn with_runner(runner: Box<dyn CommandRunner>) -> Self {
        Self { runner }
    }
}

impl super::Provider for SnapProvider {
    fn id(&self) -> SourceId {
        SourceId::Snap
    }

    fn detect(&self) -> bool {
        Path::new("/usr/bin/snap").exists()
    }

    fn list(&self) -> Result<Vec<InstalledApp>, ProviderError> {
        let out = self
            .runner
            .output("/usr/bin/snap", &["list"])
            .map_err(|e| ProviderError::CommandFailed {
                program: "snap".into(),
                message: e.to_string(),
            })?;
        Ok(parse_snap_list(&out))
    }
}

/// Parses `snap list`: header line, then whitespace-separated rows
/// "Name Version Rev Tracking Publisher Notes".
pub fn parse_snap_list(output: &str) -> Vec<InstalledApp> {
    output
        .lines()
        .skip_while(|line| line.starts_with("Name") || line.trim().is_empty())
        .filter_map(|line| {
            let mut fields = line.split_whitespace();
            let name = fields.next()?;
            if name.is_empty() || name == "Name" {
                return None;
            }
            let version = fields.next().map(str::to_string);
            let mut app =
                InstalledApp::new(format!("snap:{name}"), name.to_string(), SourceId::Snap);
            app.version = version;
            app.protected = is_protected(name)
                || fields.nth(3).is_some_and(|notes| {
                    notes
                        .split(',')
                        .any(|note| matches!(note, "base" | "kernel" | "gadget" | "snapd"))
                });
            Some(app)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = "Name    Version    Rev   Tracking       Publisher   Notes\n\
        code    1.96.0     176   latest/stable  vscode*     classic\n\
        core24  20241112   716   latest/stable  canonical*  base\n\
        slack   4.41.105   192   latest/stable  slack*      -\n";

    #[test]
    fn parses_snap_rows_and_skips_header() {
        let apps = parse_snap_list(SAMPLE);
        assert_eq!(apps.len(), 3);
        assert_eq!(apps[0].id, "snap:code");
        assert_eq!(apps[0].version.as_deref(), Some("1.96.0"));
        assert!(!apps[0].protected);
    }

    #[test]
    fn marks_base_snaps_protected() {
        let apps = parse_snap_list(SAMPLE);
        let core = apps.iter().find(|a| a.name == "core24").unwrap();
        assert!(core.protected);
    }
}
