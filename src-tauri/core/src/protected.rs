/// Packages and base snaps that Sweep must never remove.
/// Removing any of these can break the desktop or the system itself.
const PROTECTED: &[&str] = &[
    // core system
    "bash",
    "coreutils",
    "systemd",
    "systemd-sysv",
    "libc6",
    "apt",
    "apt-utils",
    "dpkg",
    "sudo",
    "login",
    "passwd",
    "mount",
    "util-linux",
    "init",
    "base-files",
    "base-passwd",
    // boot
    "grub2",
    "grub-efi-amd64",
    "grub-efi-amd64-signed",
    "shim-signed",
    // desktop / display
    "gdm3",
    "gnome-shell",
    "gnome-session",
    "gnome-session-bin",
    "plasma-desktop",
    "sddm",
    "lightdm",
    "xorg",
    "xserver-xorg-core",
    "wayland",
    "network-manager",
    // the sources themselves
    "snapd",
    "flatpak",
    "bare",
];

/// True when a package/base-snap name is system-critical.
pub fn is_protected(name: &str) -> bool {
    if PROTECTED.contains(&name) {
        return true;
    }
    if name.starts_with("linux-image") || name.starts_with("linux-headers") {
        return true;
    }
    // Snap base snaps: "core", "core16" ... "core24".
    if let Some(rest) = name.strip_prefix("core") {
        if rest.is_empty() || rest.chars().all(|c| c.is_ascii_digit()) {
            return true;
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn protects_system_and_desktop() {
        for n in [
            "systemd",
            "libc6",
            "gnome-shell",
            "snapd",
            "flatpak",
            "gdm3",
        ] {
            assert!(is_protected(n), "{n} should be protected");
        }
    }

    #[test]
    fn protects_kernels_and_base_snaps() {
        assert!(is_protected("linux-image-6.11.5-amd64"));
        assert!(is_protected("linux-headers-generic"));
        assert!(is_protected("core"));
        assert!(is_protected("core22"));
        assert!(is_protected("core24"));
    }

    #[test]
    fn leaves_normal_apps_alone() {
        for n in ["firefox-esr", "vlc", "code", "coreutils-extra", "discord"] {
            assert!(!is_protected(n), "{n} should not be protected");
        }
    }
}
