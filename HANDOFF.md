# Handoff · development checkpoint

Native wizard and canonical review digest, full-disk disposable regular-file
GPT/EFI/Btrfs fixture, and sibling non-executable preview implemented.
No real installation, password UI, physical hardware choice or discovery,
mount, loop device, host services, EFI writes, bootloader, ISO or guest boot.
Full verification requires the QEMU/OVMF isolated guest acceptance gate;
fixtures are deliberately not bootable and their root is not an OS.
Use ./scripts/check for the private real CLI and GPUI verification.


## Reproduce

```sh
./scripts/check
# Or build and run only the disposable isolated CLI/GUI fixture:
cargo build --locked
./scripts/fixture-check
```

The isolated CLI proof produced `vesper-fixture.img` with logical size
1,073,741,824 bytes; one measured run allocated approximately 12 MiB.
`sgdisk --verify` reported a valid GPT and the partition geometry/type codes
matched the review. The actual FAT32 marker was read with mtools. Btrfs
read-only check reported no errors, the root tree contained `@`, `@home`,
`@log`, `@cache`, and the synthetic file showed a zstd compressed extent.
Both copied partitions matched exact source hashes. Receipt includes raw image
SHA-256 and `bootable: false`. Symlink/existing destination and stale digest
tests refused writes, and sibling mode is non-executable. No actual guest
boot is claimed: QEMU/OVMF and an actual bootable OS payload are still pending.

The real nested native reviewer was navigated through its accessibility
actions; the Create virtual image button remained disabled before confirmation.
The screenshot displays only the synthetic plan, and the output directory
did not exist.

Final `./scripts/check` passed: strict formatting, locked check, Clippy,
4 unit tests, Rustdoc, actual CLI fixture, and actual headless GPUI keyboard
selection, review, cancel, stale refusal and typed-confirmation image creation.
All fixture actions were inside a user/mount/net/PID namespace with fresh
tmpfs and disposable XDG directories. Both CLI and GUI artifacts were
verified regular-file images and removed with the private namespace.

The wizard now uses one 42px window header with a compact step indicator.
The centered content is unboxed except for the deliberate confirmation
review. Development-only scope remains prominent on every page, with
all plan fields, exact digest, confirmation, disabled Apply and status
preserved. Strict check passed, including all 4 unit tests and private
CLI/actual headless GPUI fixture creation. The new isolated visual smoke
mapped the initial target selection, captured the README screenshot and
verified the default output directory was not created. No host install,
physical devices, actual guest boot or physical input was tested.
