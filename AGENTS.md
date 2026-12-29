# Working on bd-installer

Read README, architecture, and HANDOFF first. Keep typed plan, regular-file
executor, and GPUI wizard separate. This is a development-only simulator with
real filesystem metadata in newly created disposable regular files.
Do not enumerate physical disks, expose a block-device path, use sudo,
mount, losetup, change EFI or host settings, install packages, or build an
ISO. Sibling mode remains plan-only until a real isolated VM is verified.
No credentials. Never overwrite any existing target. Use synthetic files and
private user/mount/net/PID namespaces with a fresh tmpfs for testing.
Run ./scripts/check, record actual verification and gaps. Commit as system.
