---
name: sigmaos-debian-mint-parity
description: Debian trixie and Linux Mint parity rules for SigmaOS-try (system, Rust).
---

# SigmaOS-try — Debian & Linux Mint Parity Skill

Apply this skill when aligning `SigmaOS-try` (`Virtualization, Containers & App Environments`) with Debian `trixie` and Linux Mint (`LMDE`/`Wilma`) engineering quality while preserving strict SigmaOS identity.

## 1. Domain Parity Benchmarks (Internal Reference Only)

- **Debian Benchmark:** Debian unprivileged user namespaces, `qemu-system`/`libvirt`, and OCI container isolation
- **Linux Mint Benchmark:** Qubes OS compartment/disposable-VM isolation (`sys-net`/`sys-firewall`/`qrexec`), Fedora Toolbox/Podman, and Mint sandboxed app-runner ergonomics
- **Contract:** `provides`: none · `depends_on`: none

## 2. Packaging, FHS & Identity Rules

- Drop capabilities by default, validate image digests/paths, and clean up overlay/namespace state on failure.
- Follow Debian Policy / `usrmerge` FHS paths (`/usr/bin`, `/usr/lib`, `/etc/sigmaos`) and support `SOURCE_DATE_EPOCH` for reproducible builds.
- Use `deb822` `.sources` with `signed-by=` keyrings (never `apt-key`) and pin `trixie` (never floating `stable`).
- **SigmaOS Identity Only:** Never emit external distro or upstream project names in shipped code, CLI `--help`/`--version`, UI, `README.md`, `STATUS.md`, or `wiki/Home.md`.
- Keep `COMPONENT.toml` and `tools-sigmaos.sh` synchronized with `SigmaOS/COMPONENTS.toml`.
