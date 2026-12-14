
<!-- uika:law:begin -->
## Uika estate law (generated — do not edit inside the markers)

This repo is part of the Uika estate. The estate layer lives in the harness homes; this
block carries only what every session here must obey. Edit the source (Uika `estate.json`),
never this block; `uika docs render` regenerates it.

- **Session start:** freshness scan (mtime-first), then read `WORKSTACK.md` and `LEARNINGS.md` before heavy builds or tool runs.
- **Handoff:** one 6-line block in the WORKSTACK thread — `From→To / Done / Next / Files / Verify / Blockers` (skills/handoff-protocol).
- **Names:** handle `<harness>.<role>`; harness ∈ {claude, codex, opencode, cline, gemini, commandcode, dsh, freebuff, mimo, hermes}; role ∈ {tower, scout, impl, review, judge}. Model is a field, never a name.
- **Branches:** `<feat|fix|docs|chore>/<kebab-topic>`, ≤ 4 words, no agent names. Never push or rewrite main.
- **Posture:** near-autopilot, secrets egress-locked, self-edit lock full.
- **Find things:** `uika find` / `uika where` before exploring; `uika path` / `uika layout` for where a file goes.
- **Incidents (Encore SIM, ADR-0071):** on unexpected failure, OOM (`exit 137`), timeout (`600s`), CI/audit failure, or non-obvious workaround, append a structured SIM entry (`Area`, `Problem cluster`, `Root cause`, `Rationale`, `Predicted vs observed`, `Provenance`) to `LEARNINGS.md` in the same PR (never only in `WORKSTACK.md` or scratch notes); if none occurred, note `no new SIM incident`.
- **Prose:** in chat replies, files, code comments, commits and product text, never write a negation-first reveal, significance designation, abstraction agency, deferred noun, coy or thesis-shaped header, aphoristic closer, straw-man knockdown, fragment cadence, dressed metaphor or label-first framing (skills/plain-prose, ADR-0062).
- **Native rendering (ADR-0077):** use Chromium and WebView2 only for UI prototyping and testing; rewrite production rendering in the app's native language; never adopt or ship Chromium, WebView2, Electron, or any Chromium-based framework in any live build or update (skills/native-rendering).
- **Finish:** run the wrap checklist (`uika session check` / `uika encore lint`); update `WORKSTACK.md` and `LEARNINGS.md`.

Full laws: Uika `AGENTS.md` and `register/adr/`. Skills: skills/handoff-protocol, find-fast, estate-sync, plain-prose, native-rendering.
<!-- uika:generated from estate.json; edit the source, not this file -->
<!-- uika:docs v1 · sha256:d31be9213273 -->
<!-- uika:law:end -->
