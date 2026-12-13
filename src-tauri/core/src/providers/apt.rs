use crate::models::{InstalledApp, ProviderError, SourceId};
use crate::protected::is_protected;
use crate::runner::{CommandRunner, SystemRunner};
use std::path::Path;

pub struct AptProvider {
    runner: Box<dyn CommandRunner>,
}

impl AptProvider {
    pub fn system() -> Self {
        Self {
            runner: Box::new(SystemRunner),
        }
    }

    pub fn with_runner(runner: Box<dyn CommandRunner>) -> Self {
        Self { runner }
    }
}

impl super::Provider for AptProvider {
    fn id(&self) -> SourceId {
        SourceId::Apt
    }

    fn detect(&self) -> bool {
        Path::new("/usr/bin/dpkg-query").exists()
    }

    fn list(&self) -> Result<Vec<InstalledApp>, ProviderError> {
        let out = self
            .runner
            .output(
                "/usr/bin/dpkg-query",
                &["-W", "-f=${binary:Package}\t${db:Status-Status}\t${Version}\t${Installed-Size}\t${Essential}\t${Protected}\n"],
            )
            .map_err(|e| ProviderError::CommandFailed {
                program: "dpkg-query".into(),
                message: e.to_string(),
            })?;
        Ok(parse_dpkg_query(&out))
    }
}

/// Parses `dpkg-query -W -f=${binary:Package}\t${db:Status-Status}\t${Version}\t${Installed-Size}\t${Essential}\t${Protected}\n`.
/// Installed-Size is KiB; missing/invalid sizes become None.
pub fn parse_dpkg_query(output: &str) -> Vec<InstalledApp> {
    output
        .lines()
        .filter_map(|line| {
            let mut fields = line.split('\t');
            let name = fields.next()?.trim();
            if name.is_empty() || fields.next()? != "installed" {
                return None;
            }
            let version = fields
                .next()
                .map(str::trim)
                .filter(|v| !v.is_empty())
                .map(str::to_string);
            let size_kib: Option<u64> = fields.next().and_then(|s| s.trim().parse().ok());
            let mut app = InstalledApp::new(format!("apt:{name}"), name.to_string(), SourceId::Apt);
            app.version = version;
            app.size_bytes = size_kib.and_then(|k| k.checked_mul(1024));
            app.protected = is_protected(name.split(':').next().unwrap_or(name))
                || fields.any(|field| field == "yes");
            Some(app)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::providers::Provider;
    use crate::runner::FakeRunner;

    const SAMPLE: &str = "firefox-esr\tinstalled\t128.5.0esr-1\t220160\n\
        vlc\tinstalled\t3.0.21-3\t76800\n\
        gnome-shell\tinstalled\t47.2-1\t17920\n\
        weird-pkg\tinstalled\t\t\n\
        retired\tconfig-files\t1.0\t20\n\
        essential-example:amd64\tinstalled\t1.0\t2\tyes\tno\n";

    #[test]
    fn parses_packages_versions_sizes() {
        let apps = parse_dpkg_query(SAMPLE);
        assert_eq!(apps.len(), 5);
        let ff = &apps[0];
        assert_eq!(ff.id, "apt:firefox-esr");
        assert_eq!(ff.version.as_deref(), Some("128.5.0esr-1"));
        assert_eq!(ff.size_bytes, Some(220160 * 1024));
        assert!(!ff.protected);
    }

    #[test]
    fn marks_system_packages_protected() {
        let apps = parse_dpkg_query(SAMPLE);
        let shell = apps.iter().find(|a| a.name == "gnome-shell").unwrap();
        assert!(shell.protected);
        assert!(apps
            .iter()
            .any(|a| a.id == "apt:essential-example:amd64" && a.protected));
        assert!(!apps.iter().any(|a| a.name == "retired"));
    }

    #[test]
    fn tolerates_missing_fields() {
        let apps = parse_dpkg_query(SAMPLE);
        let weird = apps.iter().find(|a| a.name == "weird-pkg").unwrap();
        assert_eq!(weird.version, None);
        assert_eq!(weird.size_bytes, None);
    }

    #[test]
    fn lists_through_injected_runner() {
        let provider = AptProvider::with_runner(Box::new(FakeRunner {
            stdout: SAMPLE.to_string(),
        }));
        let apps = provider.list().unwrap();
        assert_eq!(apps.len(), 5);
    }
}
