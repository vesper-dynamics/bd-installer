# Knight Linux Installer

<img align="right" src="assets/repo-mark.svg" width="96" height="96" alt="Knight Linux installer development mark">

**A native Knight Linux installer wizard, currently for development only.**

Review installation intent for a synthetic virtual disk, configure a proposed
timezone, keyboard layout and account name, and explicitly confirm a new
nonbootable regular-file fixture. No device discovery, mount, loop device,
privilege escalation, bootloader, password or actual OS installation exists.

Uses the graphical toolkit from [Baby Dragon](https://github.com/vesper-dynamics/baby-dragon).
**Do not use this as a production OS installer.** A real QEMU/OVMF guest boot
and installation acceptance gate is still pending.

![Knight Linux Installer offering its two synthetic installation plans](assets/screenshots/main.png)

*The native wizard (under its original name) running in an isolated nested Wayland session. The first step offers the two virtual plans without writing anything; creation remains disabled until exact review and typed confirmation.*

## Run

Use the pinned Rust compiler, Linux GPUI build/runtime dependencies, and
the [Baby Dragon sibling checkouts](https://github.com/vesper-dynamics/baby-dragon#run-something).
Build from this checkout:

```sh
cargo build --locked
./target/debug/kl-installer
```

The wizard has four stages: synthetic target, proposed configuration, review
with SHA-256 digest and typed confirmation, and verification results.
Full-disk mode only creates a new directory named
`/tmp/kl-installer-NAME` and a sparse 1 GiB regular-file image. Existing
files and paths (including symlinks and device paths) are refused.
Sibling mode is **preview-only**, with independent subvolumes and no
partition, EFI or existing system changes.

## Reviewable layout

| Mode | Root | Home | Log | Cache | EFI |
|---|---|---|---|---|---|
| Full virtual fixture | `@` | `@home` | `@log` | `@cache` | New FAT32 ESP, mounted at `/efi` in proposed fstab |
| Sibling (preview only) | `@knight` | `@knight-home` | `@knight-log` | `@knight-cache` | Existing EFI and boot order untouched |

GPT uses a 128 MiB ESP and a 894 MiB Btrfs partition in a fixed 1024 MiB
synthetic disk. Btrfs uses zstd level 1 on the fixture data and proposed mounts.
The root seed is synthetic: marker, proposed fstab, keymap and plan metadata.
No login account or real passwords are created. The FAT32 partition contains a
nonbootable notice only, never an EFI executable.

## Inspect a plan from CLI

```sh
./target/debug/kl-installer --plan full /tmp/kl-installer-example UTC us knight
./target/debug/kl-installer --plan sibling /tmp/kl-installer-example UTC us knight
```

The explicit fixture command takes the exact review digest printed by the
full-disk plan:

```sh
./target/debug/kl-installer --fixture /tmp/kl-installer-example UTC us knight REVIEWED_SHA256
```

Dependencies for fixture construction are `sgdisk`, `mkfs.fat`, mtools
(`mmd`, `mcopy`, `mtype`), and Btrfs tools (`mkfs.btrfs`, `btrfs`).
Their input is a pinned descriptor for a newly created, bounded regular
file, not a user-supplied device. The new directory is private (0700);
the raw image and receipt are create-new (0600), and sparse image assembly is
validated using GPT geometry, FAT marker, a read-only Btrfs check, named
subvolumes, an actual zstd extent, and hashes of both partitions after
copying. The receipt explicitly sets `bootable: false`. On interruption a
new partial directory may remain, never overwrite it; use another name.
A 1 GiB image is not an OS or bootable disk.

## Verify

`./scripts/check` runs formatting, strict Clippy, tests, documentation, and
a private Linux user/mount/net/PID namespace smoke with its own tmpfs and
XDG directories. The smoke tests real CLI fixture and GPUI selection,
review, cancellation, stale rejection, confirmation, and image creation.
No actual user config or system/EFI state is modified.

[Architecture](docs/architecture.md) · [Handoff](HANDOFF.md) · [Roadmap](ROADMAP.md) · [Security](SECURITY.md)
