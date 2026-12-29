# Roadmap

1. Keep current virtual file fixture reproducible; no real disk path.
2. Parent project: validate actual payload and EFI boot in a disposable QEMU/
   OVMF guest with explicit gates, including independent sibling home and
   preservation checks. No host installation.
3. Only after reviewed VM verification and a separate explicit user request,
   design production installer authorization, target identity and recovery,
   account setup and bootloader handling. Not implemented here.
