import type { Inventory } from "./types";

/**
 * Built-in preview data for browser/dev mode only. The UI labels it loudly
 * as sample data. Never shipped behind a real scan.
 */
export function sampleInventory(): Inventory {
  return {
    scanned_at: new Date().toISOString(),
    sources: [
      { id: "apt", display_name: "APT / dpkg", available: true, error: null },
      { id: "flatpak", display_name: "Flatpak", available: true, error: null },
      { id: "snap", display_name: "Snap", available: true, error: null },
      { id: "appimage", display_name: "AppImage (heuristic)", available: true, error: null },
    ],
    apps: [
      { id: "apt:firefox-esr", name: "firefox-esr", version: "128.5.0esr-1", source: "apt", size_bytes: 225_484_800, installed_at: "2026-09-02", protected: false, heuristic: false },
      { id: "apt:vlc", name: "vlc", version: "3.0.21-3", source: "apt", size_bytes: 78_643_200, installed_at: "2026-07-19", protected: false, heuristic: false },
      { id: "apt:gimp", name: "gimp", version: "2.10.38-1", source: "apt", size_bytes: 412_876_800, installed_at: "2026-10-30", protected: false, heuristic: false },
      { id: "apt:libreoffice-writer", name: "libreoffice-writer", version: "4:25.2.3-2", source: "apt", size_bytes: 365_690_880, installed_at: "2026-05-11", protected: false, heuristic: false },
      { id: "apt:gnome-shell", name: "gnome-shell", version: "47.2-1", source: "apt", size_bytes: 18_350_080, installed_at: "2026-01-15", protected: true, heuristic: false },
      { id: "flatpak:org.signal.Signal", name: "Signal", version: "7.36.0", source: "flatpak", size_bytes: 289_406_976, installed_at: "2026-11-08", protected: false, heuristic: false },
      { id: "flatpak:com.spotify.Client", name: "Spotify", version: "1.2.52", source: "flatpak", size_bytes: 601_882_624, installed_at: "2026-08-24", protected: false, heuristic: false },
      { id: "flatpak:org.telegram.desktop", name: "Telegram Desktop", version: "5.9.0", source: "flatpak", size_bytes: 176_160_768, installed_at: "2026-12-01", protected: false, heuristic: false },
      { id: "snap:code", name: "code (VS Code)", version: "1.96.0", source: "snap", size_bytes: 356_515_840, installed_at: "2026-06-17", protected: false, heuristic: false },
      { id: "snap:slack", name: "slack", version: "4.41.105", source: "snap", size_bytes: 298_844_160, installed_at: "2026-04-05", protected: false, heuristic: false },
      { id: "snap:core24", name: "core24", version: "20241112", source: "snap", size_bytes: 71_303_168, installed_at: "2026-01-15", protected: true, heuristic: false },
      { id: "appimage:obsidian", name: "Obsidian.AppImage", version: null, source: "appimage", size_bytes: 122_683_392, installed_at: null, protected: false, heuristic: true },
      { id: "appimage:kdenlive", name: "kdenlive-24.12.AppImage", version: "24.12", source: "appimage", size_bytes: 288_358_400, installed_at: null, protected: false, heuristic: true },
    ],
  };
}
