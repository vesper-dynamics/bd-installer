# Architecture

- `src/plan.rs` derives a canonical versioned plan from an explicit draft.
  No block-device target type exists. Destination is one direct new
  `/tmp/vesper-installer-NAME` directory, fixed synthetic ID/size, bounded
  static timezone and keymap lists, and a proposed ASCII username. All
  derived fields are recomputed before review/confirmation and digested.
- `src/fixture.rs` is the only writing boundary. It refuses sibling mode,
  digest mismatch, noncanonical plans, and any existing destination.
  Fixed tool paths and fixed flags operate on held regular-file descriptors
  via `/proc/PID/fd/FD`; file size/type is checked and no physical path is
  accepted. Tool environment is cleared, timeouts bounded, and the root seed
  is app-authored synthetic data only. Partition source images and seed
  live under the newly created private directory, removed on success.
  Image publication is create-new via a temporary file, then receipt.
- `src/view/` owns GPUI controls and the Target → Configuration → Review →
  Verification workflow. No implicit save. Review derives the exact digest
  and Apply requires both identical draft and confirmation phrase. The
  worker runs outside the UI thread; cancellation before Apply writes
  nothing and busy execution cannot be replayed or closed from the app.
- CLI accepts the same plan/digest path. A future real installer would need
  a new, separately reviewed physical-device trust boundary; do not weaken
  this one.

The image verification is not a VM boot test. A future QEMU/OVMF acceptance
gate must provide actual OS payload, bootloader, mount/boot and account
verification in a disposable guest, then prove sibling preservation.
