# Working on kl-installer

Simulate installing Knight Linux into disposable image files.

Follow the [shared rules](../baby-dragon/AGENTS.md). [HANDOFF.md](HANDOFF.md) says what is true now.

**Start in** [docs/architecture.md](docs/architecture.md).

**Rules here**

- Keep the typed plan, regular-file executor and GPUI wizard separate.
- Do not enumerate physical disks, expose a block-device path, use sudo, mount or losetup, change EFI
  or host settings, install packages or build an ISO.
- Never overwrite an existing target. No credentials.
- Sibling mode stays plan-only until a real isolated VM is verified.
