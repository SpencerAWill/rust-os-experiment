# Security policy

## Reporting a vulnerability

Report vulnerabilities privately through GitHub's [private vulnerability reporting](https://github.com/SpencerAWill/rust-os-experiment/security/advisories/new), not in public issues. You will get a reply within a week.

## Scope

This is an experiment that runs under QEMU and is not meant to run anything you depend on. In scope:

- All kernel code (`crates/`): any memory-safety or isolation problem, including gaps already documented as not yet built.
- The repository's own tooling: `xtask`, the Claude Code hooks and skills, the GitHub workflows and settings.

Do not rely on the kernel for isolation. Its page tables keep the user-mode test program out of kernel memory on the three architectures, but the only access anything has attempted is that program's one read of a kernel address, under QEMU, and no guests exist yet. The [book](book/src/index.md) describes what is built.
