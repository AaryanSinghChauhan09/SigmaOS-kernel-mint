# SigmaOS-kernel-mint

Linux Mint kernel meta-component for SigmaOS fallback compatibility.

**Status:** Stable · rust · GPL-3.0-or-later

## Component Contract

- **Provides:** `kernel`
- **Depends on:** none declared
- **Test evidence:** `Component builds and functions correctly`
- **Next milestone:** Integration with system profile

## Modules

- `profile`

## Overview

Linux Mint kernel meta-component for SigmaOS fallback compatibility.
Mint tracks the Ubuntu kernel archive, so the profile models the
apt package plan (`linux-image-generic`, `linux-headers-generic`,
`linux-modules-extra`, `initramfs-tools`, `grub-*`, `linux-firmware`),
the initramfs-tools `modules` file, kernel command-line construction
(`ro` default), and an ordered install plan. Mechanism layer only —
it emits plans and commands; it does not run apt.

The real kernel work lives in
[SigmaOS-kernel](https://github.com/AaryanSinghChauhan09/SigmaOS-kernel)
(build) and
[SigmaOS-ISO](https://github.com/AaryanSinghChauhan09/SigmaOS-ISO)
(image assembly). This repo provides the Mint distro-compat profile.

## CLI

`sigmaos-kernel-mint params|plan <root> [--rw] [--extra K=V]... |
modules|conf|packages|meta|demo | --version`

## Library

- `profile::kernel_params` — validated `KernelParams` → cmdline
- `profile::install_plan` — ordered `InstallStep`s (apt, initramfs
  modules, update-initramfs, update-grub, bootloader entry)
- `profile::{INITRAMFS_MODULES,MINT_KERNEL_PACKAGES}` — module and
  package sets

## Build & Test

```sh
cargo build
cargo test
cargo clippy -- -D warnings
cargo fmt --check
```

Part of the SigmaOS multi-repository component ecosystem.

## What's next

- Declared next milestone: Integration with system profile
- Regression-watch: keep parity audits green, respond to fleet issues, and document behavior changes in `wiki/`.
- Agent entry points: `AGENTS.md` (rules), `STATUS.md` (current state + fleet connections), `COMPONENT.toml` (contract), `wiki/` (full docs).

## See Also

- [SigmaOS-kernel](https://github.com/AaryanSinghChauhan09/SigmaOS-kernel) — Kernel interface for SigmaOS userspace — read-only inspection: release/version, boot cmdline, loaded modules, sysctl params, feature probes (namespaces, cgroups, eBPF, io_uring, LSM)
- [SigmaOS-system-profile](https://github.com/AaryanSinghChauhan09/SigmaOS-system-profile) — system profiles
- [SigmaOS-ISO](https://github.com/AaryanSinghChauhan09/SigmaOS-ISO) — bootable images + installers

## Links

- [Repository](https://github.com/AaryanSinghChauhan09/SigmaOS-kernel-mint)
- [README](../README.md) · [AGENTS](../AGENTS.md) · [COMPONENT.toml](../COMPONENT.toml)
- [SigmaOS Fleet Registry](https://github.com/AaryanSinghChauhan09/SigmaOS)
- [SigmaOS Documentation](https://github.com/AaryanSinghChauhan09/SigmaOS/wiki)
