# Security

Report problems to the project maintainers. Treat all images as development
fixtures, never an installed or bootable system. Existing target files and
symlinks must be refused. No OS credentials, disk inventory, device path,
mount, loop, bootloader, privileged install or network lookup are allowed.
Tool commands only consume held regular files created in a private directory.
An adversarial same-UID filesystem actor is not contained by path checks;
testing uses isolated private namespaces. Do not expand the execution scope.
