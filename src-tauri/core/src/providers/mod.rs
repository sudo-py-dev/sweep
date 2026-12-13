pub mod appimage;
pub mod apt;
pub mod flatpak;
pub mod snap;

use crate::models::{now_iso8601, InstalledApp, Inventory, ProviderError, SourceId, SourceStatus};

/// One adapter per install source. Add dnf/rpm, cargo, pipx… by implementing
/// this trait and pushing the provider in `all_providers`.
pub trait Provider: Send + Sync {
    fn id(&self) -> SourceId;
    /// Source tooling present on this machine (no snapd, no section).
    fn detect(&self) -> bool;
    fn list(&self) -> Result<Vec<InstalledApp>, ProviderError>;
}

pub fn all_providers() -> Vec<Box<dyn Provider>> {
    vec![
        Box::new(apt::AptProvider::system()),
        Box::new(flatpak::FlatpakProvider::system()),
        Box::new(snap::SnapProvider::system()),
        Box::new(appimage::AppImageProvider::system()),
    ]
}

/// Read-only scan across every detected source. A source that fails to list
/// is reported in its SourceStatus; it never sinks the whole inventory.
pub fn inventory() -> Inventory {
    let mut apps = Vec::new();
    let mut sources = Vec::new();
    for provider in all_providers() {
        let id = provider.id();
        let available = provider.detect();
        let mut error = None;
        if available {
            match provider.list() {
                Ok(mut list) => apps.append(&mut list),
                Err(e) => error = Some(e.to_string()),
            }
        }
        sources.push(SourceStatus {
            id,
            display_name: id.display_name(),
            available,
            error,
        });
    }
    apps.sort_by_cached_key(|app| app.name.to_lowercase());
    Inventory {
        apps,
        sources,
        scanned_at: now_iso8601(),
    }
}
