# WORKSTACK (mh-ticker Setlist, ADR-0073)

## Debloat hillclimb

The Manager requested a 50% source reduction in a duplicate clone, headless verification, an inventory of state machines, and a visual clarity pass. The branch removed the dead pane solver, chart wrappers, and duplicate helpers and example mains. It records 92 state machines, extracts five decisions into pure functions with tests, and enforces a 4.5 contrast floor for `dim`, `accent`, and `amber` across 26 themes. The stills cover the picker, header buttons, and About page.

At `f4b98a5`, Git tracked 48 Rust files with 30,434 lines. After the auditor fix commit `086d7f0`, the branch holds 50 Rust files with 30,890 lines (16 commits over `f4b98a5`), followed by the `v2.0.0` version bump and changelog prep commit for PR squash merge into `main`.

The Manager resolved the open decisions in favor of overall performance. `.github/workflows/verify.yml` builds and uploads the lean Classic release with `--no-default-features --bin MH_Ticker` and full Ultra with `--bin MH_Ticker_Ultra`. Windows CI tests with all features and with no default features, and runs strict Clippy for default and lean builds. Ultra retains its full feature set, including the themes, chart pane, and `--probe`, and keeps the one-`theme_of`-call-per-palette compaction.

Cargo gates `MH_Ticker_Ultra` on `required-features = ["ultra"]`. The compiler folds `Profile::is_ultra()` to `false` in lean Classic, and `config::profile()` returns `Profile::classic()` without `OnceLock`. The auditor patch makes `Profile::ultra` private and aligns the still helpers and fixture with `#[cfg(all(feature = "shots", feature = "ultra"))]`. `scripts/check-state-linux.sh` runs both feature configurations. It uses the two-function alerts stub in both runs and uses `watch_stub.rs` and excludes `retry.rs` in the lean run.

## Branch measurements at `e13cc10`

- `cargo test` passed 589 tests. `cargo test --no-default-features` passed 507 tests. Both had zero failures.
- `cargo clippy --all-targets -- -D warnings` and `cargo clippy --no-default-features --all-targets -- -D warnings` both exited 0 with zero warnings. The branch fixed the two pre-existing `chartview` test warnings.
- `MH_Ticker_Ultra.exe` measured 1,651,712 B. Lean `MH_Ticker.exe` measured 1,540,608 B, 111,104 B smaller than the default build and 23,552 B smaller than the earlier 1,564,160 B lean build. The final size reduction followed constant folding of `Profile::is_ultra()` and removal of `OnceLock` from lean `config::profile()`.
- `MH_Ticker_Ultra.exe --probe` and lean `MH_Ticker.exe --probe` both exited 0 against live CNBC.
- The default-build stills matched `mh-after-contrast` byte for byte by SHA-256. The matches covered 36/36 themes, 24/24 wide stills, and 15/15 settings stills.
- `cargo check --no-default-features` exited 101 when explicitly targeting `MH_Ticker_Ultra` or any of the six shot examples. The examples require both `shots` and `ultra`.

## Auditor patch verification

Both screenshot build checks exited 0. The `shots`-only library check reported unused `HC_BLACK` and `HC_WHITE` constants in `src/contrast.rs`. The default-feature shot targets and both strict Clippy runs had zero warnings. The Ultra binary and all six shot examples failed with exit 101 when checked without `ultra`.

The default and lean library suites passed 588 and 506 tests respectively, with zero failures. Each run filtered out `autostart_registry_round_trip_under_a_throwaway_name`. `cargo fmt --check` reported existing formatting differences. Rustfmt proposed the same edits at `e13cc10` and after the patch in each of the three changed Rust files.

## Files changed since `f4b98a5`

The branch with the auditor patch changes these 32 files.

- `.github/workflows/verify.yml`, `Cargo.toml`, `LEARNINGS.md`, `STATE-MACHINES.md`, `WORKSTACK.md`
- `examples/{chart,perf,settings,shots,w3,w4,wide}.rs`
- `scripts/check-state-linux.sh`
- `src/{alerts_stub,autostart,chartview,config,contrast,dock,lib,panel,ranges,shot,source,theme,ui,updown,watch_stub,workspace}.rs`
- `src/bin/classic.rs`, `src/ui/{settings_view,settings_win}.rs`

## Latest handoff

```
From→To: codex.impl → mariyaholic (Manager)
Done: Committed the auditor fixes at `086d7f0` (589 default / 507 lean tests passing, 0 Clippy warnings, 36/24/15 stills SHA-256 identical), passed Astra re-verification, bumped `Cargo.toml`/`Cargo.lock` to `2.0.0`, and prepared `CHANGELOG.md` for release.
Next: Push `chore/hillclimb-debloat-50`, open PR against `main`, wait for `verify.yml` CI, squash-merge, tag `v2.0.0`, and publish GitHub Release with `MH_Ticker.exe` and `MH_Ticker_Ultra.exe`.
Files: Cargo.toml, Cargo.lock, CHANGELOG.md, WORKSTACK.md, LEARNINGS.md
Verify: cargo test --locked --all-features && cargo test --locked --no-default-features && cargo clippy --locked --all-targets -- -D warnings && cargo clippy --locked --no-default-features --all-targets -- -D warnings
Blockers: none
```
