export type SourceId = "apt" | "flatpak" | "snap" | "appimage";

export interface InstalledApp {
  /** Source-scoped unique id, e.g. "apt:firefox-esr". */
  id: string;
  name: string;
  version: string | null;
  source: SourceId;
  size_bytes: number | null;
  /** ISO date (YYYY-MM-DD) when known. */
  installed_at: string | null;
  /** True when the app is on the protected system list. */
  protected: boolean;
  /** True for best-effort detection (AppImage has no registry). */
  heuristic: boolean;
  scope?: string | null;
}

export interface SourceStatus {
  id: SourceId;
  display_name: string;
  /** Source tooling present on this machine. */
  available: boolean;
  /** Set when detection/listing failed; the rest of the inventory still loads. */
  error: string | null;
}

export interface Inventory {
  apps: InstalledApp[];
  sources: SourceStatus[];
  scanned_at: string;
}
