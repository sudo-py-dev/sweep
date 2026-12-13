# Sweep (working title)

A Linux desktop inventory with a terminal-style interface. Milestone 1 is
read-only: no request for administrator access, no package removal, and no
file cleanup. The name, license and first repository push are separate decisions.

## What it sees

| Source | Coverage |
| --- | --- |
| APT / dpkg | Installed Debian packages, including libraries and other non-GUI packages. Excludes entries that only have residual configuration. |
| Flatpak | Apps, including user and system installations. Same app in two scopes can appear twice. |
| Snap | Entries returned by `snap list` when the client and daemon are available. |
| AppImage | Files with an `.AppImage` extension (case-insensitive) directly inside `~/Applications`, `~/.local/bin` and `/opt`. This is a filename heuristic, not a registry or validation of executable contents. |

Search, filter by source and sort by name, size or source. Unknown metadata
stays unknown. No provider extracts installation dates yet. The displayed sum
counts known sizes only and is not a disk-space recovery estimate. This is not
an exhaustive inventory of manually installed software or other package managers.

## Source and verification

- `src/`: Svelte/TypeScript user interface; outside the Tauri shell it shows labeled sample data.
- `src-tauri/`: Tauri v2 shell with one inventory command.
- `src-tauri/core/`: read-only providers and parser tests. Package tools are called directly, without a shell or arbitrary frontend-supplied arguments.
- `.github/workflows/ci.yml`: proposed Ubuntu CI. Checks TypeScript and Rust, runs parser tests and compiles the desktop app. No release upload or publication step. Verify and compile through GitHub CI, not locally. No CI run exists for this snapshot.

## Next milestones

1. Use package-manager simulations to preview the complete uninstall transaction,
   including indirect removals. Validate protected packages using metadata and
   platform-specific rules; inventory badges alone do not determine removability.
   Re-check the full plan at execution time and require a new confirmation if it
   changed. Only request system authorization when explicitly confirmed.
2. Add a separate, opt-in Cleanup view. Start with APT autoremove simulation,
   distinguish unused runtimes and disabled Snap revisions from simple caches,
   and explain the effect of removing rollback revisions. No unattended actions.
3. Preview old caches, temporary files and specific app leftovers only under
   dedicated, approved roots. Age and filename alone do not qualify a file.
   Keep uncertain matches informational, skip user data and configuration by
   default, and verify ownership, path, mount and file identity again before
   sending selected files to Trash. If Trash is unavailable, skip; do not unlink.

Future inventory integrations can add RPM/dnf, pacman or language package managers.
