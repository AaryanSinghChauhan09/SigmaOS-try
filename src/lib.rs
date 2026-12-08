//! SigmaOS-try — live-session "try before install" launcher.
//!
//! Generates bootloader kernel cmdlines for live-demo modes
//! (ramdisk, toram, safe-graphics, direct-install), validates
//! the ISO/media layout, and produces a boot entry plan.
//! Inspired by archiso `archiso_boot` and casper conventions.

use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LiveSessionMode {
    LiveDemoRamdisk,
    DirectInstall,
    SafeGraphicsMode,
}

impl LiveSessionMode {
    pub fn label(&self) -> &'static str {
        match self {
            LiveSessionMode::LiveDemoRamdisk => "SigmaOS (Try)",
            LiveSessionMode::DirectInstall => "SigmaOS (Install)",
            LiveSessionMode::SafeGraphicsMode => "SigmaOS (Safe Graphics)",
        }
    }
    pub fn id(&self) -> &'static str {
        match self {
            LiveSessionMode::LiveDemoRamdisk => "sigmaos",
            LiveSessionMode::DirectInstall => "sigmaos-install",
            LiveSessionMode::SafeGraphicsMode => "sigmaos-safe",
        }
    }
}

#[derive(Debug, Clone)]
pub struct TryLauncherConfig {
    pub mode: LiveSessionMode,
    pub toram: bool,
    pub quiet: bool,
    pub debug: bool,
    pub extra_cmdline: String,
    pub arch: String,        // e.g. "x86_64"
    pub media_label: String, // e.g. "SIGMAOS_2026_01"
    pub kernel: String,      // e.g. "vmlinuz-linux"
    pub initrd: String,      // e.g. "initramfs-linux.img"
}

impl TryLauncherConfig {
    pub fn live_default() -> Self {
        Self {
            mode: LiveSessionMode::LiveDemoRamdisk,
            toram: true,
            quiet: true,
            debug: false,
            extra_cmdline: String::new(),
            arch: "x86_64".into(),
            media_label: "SIGMAOS".into(),
            kernel: "vmlinuz-linux".into(),
            initrd: "initramfs-linux.img".into(),
        }
    }

    /// Build the kernel cmdline for this mode.
    /// archiso-style: `archisobasedir`, `archisolabel`, `cow_*`.
    pub fn cmdline(&self) -> String {
        let mut parts: Vec<String> = vec![
            "archisobasedir=arch".to_string(),
            format!("archisolabel={}", self.media_label),
            "cow_spacesize=4G".to_string(),
        ];
        if self.toram {
            parts.push("copytoram".to_string());
        }
        if self.quiet {
            parts.push("quiet".to_string());
        }
        if self.debug {
            parts.push("debug".to_string());
        }
        match self.mode {
            LiveSessionMode::LiveDemoRamdisk => parts.push("sigmaos.session=live".into()),
            LiveSessionMode::DirectInstall => parts.push("sigmaos.session=install".into()),
            LiveSessionMode::SafeGraphicsMode => {
                parts.push("sigmaos.session=live".to_string());
                parts.push("nomodeset".to_string());
                parts.push("safegraphics".to_string());
            }
        }
        if !self.extra_cmdline.is_empty() {
            parts.push(self.extra_cmdline.clone());
        }
        parts.join(" ")
    }
}

/// Expected ISO layout under `arch/boot/<arch>/`.
pub fn iso_layout(arch: &str) -> (PathBuf, PathBuf, PathBuf) {
    let base = Path::new("arch/boot").join(arch);
    (
        base.join("vmlinuz-linux"),
        base.join("initramfs-linux.img"),
        base.join("syslinux"),
    )
}

/// Validate an extracted archiso tree: kernel + initrd present,
/// arch dir exists.
pub fn validate_tree(root: &Path, arch: &str) -> Vec<String> {
    let mut issues = Vec::new();
    let base = root.join("arch/boot").join(arch);
    if !base.is_dir() {
        issues.push(format!("missing arch dir: {}", base.display()));
        return issues;
    }
    for f in ["vmlinuz-linux", "initramfs-linux.img"] {
        if !base.join(f).exists() {
            issues.push(format!("missing {f} in {}", base.display()));
        }
    }
    // airootfs sanity
    if !root.join("arch/x86_64/airootfs").exists()
        && !root.join(format!("arch/{arch}/airootfs")).exists()
    {
        issues.push("no airootfs found".into());
    }
    issues
}

/// Menu entry lines for syslinux.cfg / grub.cfg.
pub fn menu_entries(cfg: &TryLauncherConfig) -> String {
    format!(
        "LABEL {}\n  MENU LABEL {}\n  LINUX /arch/boot/{}/vmlinuz-linux\n  APPEND initrd=/arch/boot/{}/initramfs-linux.img {}\n",
        cfg.mode.id(), cfg.mode.label(), cfg.arch, cfg.arch, cfg.cmdline()
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_try_launcher_config_aaa() {
        let cfg = TryLauncherConfig::live_default();
        assert_eq!(cfg.mode, LiveSessionMode::LiveDemoRamdisk);
        assert!(cfg.toram);
    }

    #[test]
    fn cmdline_modes() {
        let mut c = TryLauncherConfig::live_default();
        let cl = c.cmdline();
        assert!(cl.contains("archisolabel=SIGMAOS"));
        assert!(cl.contains("copytoram"));
        assert!(cl.contains("sigmaos.session=live"));
        c.mode = LiveSessionMode::SafeGraphicsMode;
        let cl2 = c.cmdline();
        assert!(cl2.contains("nomodeset"));
        assert!(cl2.contains("safegraphics"));
    }

    #[test]
    fn validate_tree_missing() {
        let issues = validate_tree(Path::new("/nonexistent-iso"), "x86_64");
        assert!(!issues.is_empty());
    }
}
