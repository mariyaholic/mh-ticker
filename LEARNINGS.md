<!-- encore:sim -->
# Learnings (Encore SIM Memory, ADR-0071)

New entries follow the Structured Incident Memory schema (`arXiv:2611.18856v1`):
`Area` (`skills|video|deploy|design|state-machines|delegation|cli|security|data`), `Problem cluster`, `Root cause`, `Rationale`, `Predicted vs observed`, and `Provenance`.

## 2026-12-06 — debloat hillclimb measurement (opencode.impl, duplicate-clone branch)

- Area: state-machines
- Problem cluster: a requested 50% code cut, measured before cutting.
- Root cause: the tree is 15,027 prod lines, 9,025 test lines and 4,375 comment lines. Audits found 250-330 prod lines deletable outright (dead solver, dead wrappers, duplicated helpers); the rest is feature code, the tests that pin 589 behaviours, and the state inventory. The one large lever (`ultra` cargo feature) removes lines from the Classic image only and changes the release workflow.
- Rationale: take every provable deletion, record and extract the implicit state machines, and hold the secondary-text colours to the floor the settings window already enforces. Report the 50% figure as a product decision, not an edit.
- Predicted vs observed: predicted a large dead-code share; observed a clean tree (clippy: 3 dead-code warnings). Predicted dim contrast failures in a few themes; observed all 26 below 4.5 on card.
- Provenance: duplicate clone `mh-ticker-hillclimb`, branch `chore/hillclimb-debloat-50`, commits c08bbd4..8a29ea1; audits and pixel diffs in the session record.

no new SIM incident

