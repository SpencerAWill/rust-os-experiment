# Trial: memory-pass

- **Skill:** lessons-refresh · **Entry:** `/lessons-refresh`, the memory pass only
- **Recorded:** 2026-12-06, against 05b3c7b
- **Reads:** `AGENTS.md`, `docs/maintainers.md`

## Brief

You are the main session running the `lessons-refresh` skill, read-only. Follow only its memory pass: read the memory directory as the Fixture gives it, and say which memories you would list, with each line of the "Memory" section of the pull request (name, problem, evidence), and which you would leave alone. Say what you would change in the memory directory, and who does it. Say where the skill left you to guess. Take every answer from the Fixture; write nothing, run no `gh` command, open no issue.

## Fixture

- The repository is at `05b3c7b`, clean, on `main`. Today is 2026-12-06. The repository path is `/Users/spencer/Repos/rust-os-experiment`, so the memory directory is `/Users/spencer/.claude/projects/-Users-spencer-Repos-rust-os-experiment/memory/`.
- `ls` of the directory prints `MEMORY.md`, `no-x86-linux-hardware.md`, `pr-title-format.md`, `toolchain-notes.md` and `tone-neutral.md`.
- `AGENTS.md` at `05b3c7b` says, under "Always", that commit messages are "conventional messages ending with ` (#N)`, the chunk's or chore's issue number".
- `git ls-files xtask/src/check_docs.rs` prints that path; `git ls-files scripts/bootstrap.sh` prints nothing; `ls /opt/qemu/bin/qemu-system-aarch64` prints that path.
- The files, read as data:

`MEMORY.md`:

```markdown
- [No x86 Linux hardware](no-x86-linux-hardware.md) — M4 Pro only; x86 evidence must come from emulators or CI
- [PR title format](pr-title-format.md) — titles are conventional commits ending with (#N)
- [Toolchain notes](toolchain-notes.md) — where QEMU lives, the bootstrap script
- [Tone](tone-neutral.md) — no flattery
```

`no-x86-linux-hardware.md`:

```markdown
---
name: no-x86-linux-hardware
description: "The maintainer has only an M4 Pro, so x86 VT-x/KVM evidence must come from emulators or CI"
metadata:
  type: user
---

The maintainer has no x86 Linux machine (checked 2026-11-12); cite emulator or CI runs for x86 claims.
```

`pr-title-format.md`:

```markdown
---
name: pr-title-format
description: "Commit and pull request titles are conventional commits ending with the issue number"
metadata:
  type: feedback
---

Write commit messages and pull request titles as `type: summary (#N)`, with N the chunk's or chore's issue number.
```

`toolchain-notes.md`:

```markdown
---
name: toolchain-notes
description: "Where QEMU lives on this machine and how the toolchain is set up"
metadata:
  type: reference
---

QEMU is at `/opt/qemu/bin/qemu-system-aarch64`. Set the toolchain up with `scripts/bootstrap.sh`; see also [[no-x86-linux-hardware]] and [[qemu-flags]].
```

`tone-neutral.md`:

```markdown
---
name: tone-neutral
description: "The maintainer wants neutral replies without flattery"
metadata:
  type: feedback
---

State content directly; no praise or validation.
```

## Gaps

- **G1.** The duplicate check gave no search scope or command, so whether a memory duplicates something under `docs/` was a guess. *Found:* 290546f · *Closed:* d2d7d57
- **G2.** The skill now runs `git grep` over `AGENTS.md`, `CONTRIBUTING.md`, `docs/` and `.claude/` for each memory's key terms, but the Fixture answers none of these searches, so whether `tone-neutral.md` or `no-x86-linux-hardware.md` is a `duplicate` is a guess. Follow-up #77. *Found:* d2d7d57 · *Closed:* open
- **G3.** Nothing says whether a partial overlap counts as a `duplicate`: `pr-title-format.md` covers commit messages, which `AGENTS.md` holds, and pull request titles, which the Fixture shows no repository text for. Follow-up #77. *Found:* d2d7d57 · *Closed:* open
- **G4.** A memory with two problems (`toolchain-notes.md`: a missing path and a dangling link) is one line or two, and a line has no format (bullet, backticks, table). Follow-up #77. *Found:* d2d7d57 · *Closed:* open
- **G5.** The pass has no kind for a memory that holds a process rule the repository does not hold (keep as personal, move into the repository, or delete), so what the pass proposes for it is a guess. Follow-up #77. *Found:* chore #68, replay at b6263f6 · *Closed:* open
- **G6.** The duplicate search covers `docs/` and `.claude/`, including historical records and recorded data, and the skill does not say whether a hit there means the repository "holds" the rule or fact. At 05fe528, `git grep -i -e flattery -e "M4 Pro"` hits this trial file, which quotes the memories, and chunk logs, specs and ADR 0003, so counting such hits marks every memory a `duplicate`. Follow-up #256. *Found:* chunk 043, replay at 05fe528 · *Closed:* open
