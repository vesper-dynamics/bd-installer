# bd-installer · handoff

Updated 2026-12-31.

## True now

- A wizard and CLI that build a 1 GiB test image: GPT, EFI and Btrfs with
  `@`, `@home`, `@log` and `@cache`.
- A reviewed digest and typed confirmation are required. Existing files are refused.

## Broken or untested

- The image does not boot, and no real installation exists.
- Installing beside another system is plan-only.

## Next

- Put a real system in the image and boot it in an isolated VM. See the map's
  [installer boundaries](../baby-dragon/docs/operations/installers.md).
