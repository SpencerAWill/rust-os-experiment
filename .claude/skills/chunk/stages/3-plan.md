# Stage 3: plan

Goal: `plan.md`, from `docs/chunks/_template/plan.md`, with one step per commit. A pause follows, so the work starts in a clean context.

1. Start from the `lessons:` line stage 1 logged. If the accepted spec touches paths it lacks, dispatch `lessons-researcher` with only those (and their topics); if `log.md` has no such line, with every path the spec touches plus `docs/chunks/**`. Log the added IDs the same way.
2. Write the plan. Record only what a builder cannot decide alone: files, names and signatures, the test that fails first and how, the verify command and its expected output, the commit message. Do not restate the spec. Order steps so paths are final before files are written at them. When the plan names a path the list lacks, dispatch `lessons-researcher` for it as in step 1. Put every ID in the plan's Lessons section as followed or deviated (with the reason); "None apply" if none.
3. For each step, say who does it: `builder` for product and test code, scripts and spikes; `researcher` for the sections of a research note (research chunks); main session for documentation, ADRs, skills, agent files and configuration. In a research chunk a step's "test first" is the evidence that would settle its question, and its verify is that every claim in the section has a citation or a logged command.
4. Self-check against the spec: every requirement in §5 has a step; every step's verify can fail.
5. Set the plan `Accepted (<date>)`; log; commit (`docs: add the <title> plan (#<issue>)`).
6. **Pause.** Say, filling in the chunk number: "Plan committed. To start the work in a clean context: `/rename <NNN> spec and plan`, then `/clear`, then `/model sonnet`, then `/chunk resume`. Or say continue to go on in this session." Then stop. On "continue", go to [stage 4](4-work.md); `/chunk resume` in a new context also lands there (spec `Accepted`, plan with unticked steps).
