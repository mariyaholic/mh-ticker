<!-- encore:sim -->
# Learnings (Encore SIM Memory, ADR-0071)

New entries follow the Structured Incident Memory schema (`arXiv:2611.18856v1`):
`Area` (`skills|video|deploy|design|state-machines|delegation|cli|security|data`), `Problem cluster`, `Root cause`, `Rationale`, `Predicted vs observed`, and `Provenance`.

## 2026-12-06 debloat hillclimb measurement (opencode.impl, duplicate branch)

- Area: state-machines
- Problem cluster: The Manager requested a 50% source reduction while preserving product features and test coverage.
- Root cause: The initial audit found 250 to 330 production lines that could be removed outright, including the dead pane solver, chart wrappers, and duplicated helpers. Runtime profile checks kept Ultra code reachable in Classic. The lean build could exclude that code once the `ultra` feature gated the theme catalogue, alert engine, candle pane, and ranges worker, `Profile::is_ultra()` folded to `false`, and lean `config::profile()` returned Classic without `OnceLock`.
- Rationale: The branch removed dead code, recorded 92 state machines, extracted five decisions into pure functions with tests, and enforced the 4.5 secondary-text contrast floor in 26 themes. It retained the full Ultra feature set and compacted the catalogue with `theme_of`. Windows CI builds both release variants and tests and lints both feature configurations. The repaired Linux harness runs both configurations with an alerts stub limited to `hhmm` and `local_hhmm`, and uses `watch_stub.rs` without `retry.rs` in the lean run. The auditor patch closes the remaining still-helper feature-gate mismatch and makes the profile flag private.
- Predicted vs observed: The audit expected a large share of dead code. Git tracked 48 Rust files with 30,434 lines at `f4b98a5` and 50 Rust files with 30,890 lines after the auditor patch. At `e13cc10`, lean Classic measured 1,540,608 B, 111,104 B smaller than full Ultra at 1,651,712 B and 23,552 B smaller than the earlier 1,564,160 B lean split. The full default and lean suites passed 589 and 507 tests respectively, each with zero failures. Both strict Clippy runs exited 0 with zero warnings after the two `chartview` test warnings were fixed. Both live CNBC probes exited 0. Default stills matched `mh-after-contrast` by SHA-256 for 36/36 themes, 24/24 wide stills, and 15/15 settings stills.
- Provenance: The duplicate clone `mh-ticker-hillclimb` contains branch `chore/hillclimb-debloat-50`. Commits `c08bbd4` through `e13cc10` are the first 15 commits over `f4b98a5`. The auditor patch is prepared for the 16th commit. The branch measurements come from the Windows verification runs at `e13cc10`, and the file and line counts include the auditor patch.

no new SIM incident
