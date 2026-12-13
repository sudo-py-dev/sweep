use serde::Serialize;
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum SourceId {
    Apt,
    Flatpak,
    Snap,
    AppImage,
}

impl SourceId {
    pub fn as_str(&self) -> &'static str {
        match self {
            SourceId::Apt => "apt",
            SourceId::Flatpak => "flatpak",
            SourceId::Snap => "snap",
            SourceId::AppImage => "appimage",
        }
    }

    pub fn display_name(&self) -> &'static str {
        match self {
            SourceId::Apt => "APT / dpkg",
            SourceId::Flatpak => "Flatpak",
            SourceId::Snap => "Snap",
            SourceId::AppImage => "AppImage (heuristic)",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct InstalledApp {
    /// Source-scoped unique id, e.g. "apt:firefox-esr".
    pub id: String,
    pub name: String,
    pub version: Option<String>,
    pub source: SourceId,
    pub size_bytes: Option<u64>,
    /// ISO date (YYYY-MM-DD) when known.
    pub installed_at: Option<String>,
    /// Identified as a protected system component. This marker is not a safety clearance.
    pub protected: bool,
    /// Best-effort detection (AppImages have no registry).
    pub heuristic: bool,
    pub scope: Option<String>,
}

impl InstalledApp {
    pub fn new(id: String, name: String, source: SourceId) -> Self {
        Self {
            id,
            name,
            version: None,
            source,
            size_bytes: None,
            installed_at: None,
            protected: false,
            heuristic: false,
            scope: None,
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct SourceStatus {
    pub id: SourceId,
    pub display_name: &'static str,
    /// Source tooling present on this machine.
    pub available: bool,
    /// Listing failed; the rest of the inventory still loads.
    pub error: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Inventory {
    pub apps: Vec<InstalledApp>,
    pub sources: Vec<SourceStatus>,
    pub scanned_at: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProviderError {
    NotAvailable,
    CommandFailed { program: String, message: String },
    Parse(String),
}

impl std::fmt::Display for ProviderError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ProviderError::NotAvailable => write!(f, "source not available"),
            ProviderError::CommandFailed { program, message } => {
                write!(f, "{program} failed: {message}")
            }
            ProviderError::Parse(m) => write!(f, "parse error: {m}"),
        }
    }
}

impl std::error::Error for ProviderError {}

pub fn now_iso8601() -> String {
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    format_epoch_utc(secs)
}

/// Formats seconds since the Unix epoch as an ISO-8601 UTC timestamp.
pub fn format_epoch_utc(secs: u64) -> String {
    let days = (secs / 86_400) as i64;
    let rem = secs % 86_400;
    let (h, m, s) = (rem / 3600, (rem % 3600) / 60, rem % 60);
    let (y, mo, d) = civil_from_days(days);
    format!("{y:04}-{mo:02}-{d:02}T{h:02}:{m:02}:{s:02}Z")
}

// Howard Hinnant's civil_from_days (public-domain algorithm).
fn civil_from_days(z: i64) -> (i64, u64, u64) {
    let z = z + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    (if m <= 2 { y + 1 } else { y }, m, d)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn epoch_zero_is_unix_epoch() {
        assert_eq!(format_epoch_utc(0), "1970-01-01T00:00:00Z");
    }

    #[test]
    fn known_timestamp_2026() {
        // 2026-01-01T00:00:00Z
        assert_eq!(format_epoch_utc(1_767_225_600), "2026-01-01T00:00:00Z");
    }

    #[test]
    fn known_timestamp_with_time() {
        // 2024-02-29T12:34:56Z (leap day)
        assert_eq!(format_epoch_utc(1_709_210_096), "2024-02-29T12:34:56Z");
    }
}
