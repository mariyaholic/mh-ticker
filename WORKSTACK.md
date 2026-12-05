# WORKSTACK (mh-ticker Setlist, ADR-0073)

Active open threads and latest handoff.

## Open Threads
- [open] debloat-hillclimb-50 (2026-12-06, opencode.impl): the Manager asked for a 50% debloat on a separate duplicate, headless-tested, with every implicit state machine recorded and resolved and a visual-clarity pass over every ticker item. Worked in `C:\Users\iuniq\AppData\Local\Temp\opencode\mh-ticker-hillclimb` on branch `chore/hillclimb-debloat-50` (6 commits over base `f4b98a5`); the GitHub repo is untouched. Measured outcome: a 50% code cut is unreachable without dropping features, tests or the state inventory — 1-2% of the tree was outright deletable (dead pane solver, dead chart wrappers, duplicated helpers and example mains). Every deletable line was taken, the Classic-only compile-time `ultra` feature split was deferred (0 repo lines, changes the release workflow), all 92 state machines are recorded with 5 extracted as pure tested decisions, `dim`/`accent`/`amber` now hold the 4.5 text floor in all 26 themes behind a gate test, and the picker, header buttons and About page have stills.
  ```
  From→To: opencode.impl → (Manager)   model: —
  Done: 6 commits on chore/hillclimb-debloat-50 in the duplicate clone: dead workspace solver deleted (-222); HC palettes gated out of shipped builds and wide/rgb/bgr single-sourced; shot wrappers deleted and five example mains collapsed to run_dir_arg (PNGs hash-identical); test_alert_refused/arm_leave/strip_shown/instance_decision/ClosedLatch extracted with tests; STATE-MACHINES.md completed (26 cells filled, 2 stale rows corrected, 5 machines added, 92 rows); dim/accent/amber raised to the 4.5 floor in 26 themes with a gate test; picker/buttons/About stills added (wide 22→24 pictures, settings 13→15)
  Next: Manager reviews the duplicate branch. Decide on the compile-time ultra feature split (Classic exe stops linking ~2,100-2,400 Ultra-only lines; the release workflow then builds the two exes with different features). Decide whether any feature area (themes catalogue size, chart pane, probe) may be dropped if a deeper cut is still wanted
  Files: src/workspace.rs, src/contrast.rs, src/updown.rs, src/ui.rs, src/ui/settings_win.rs, src/source.rs, src/theme.rs, src/shot.rs, src/autostart.rs, src/dock.rs, examples/{shots,wide,w3,w4,settings}.rs, STATE-MACHINES.md, WORKSTACK.md, LEARNINGS.md
  Verify: cargo test 589 passed 0 failed (baseline 589, +5 state tests +1 contrast gate -6 dead-solver tests); cargo clippy --all-targets: 0 lib warnings (baseline 3 dead-code), 2 pre-existing test-only warnings in chartview tests; cargo build --release: both exes 1,651,712 B (baseline 1,657,344 B); MH_Ticker_Ultra.exe --probe exit 0 against live CNBC; catalogue PNG diff vs baseline confined to dim/amber/accent pixels (top pair in all 36 is old dim -> new dim); themes re-render byte-identical after the render_panel refactor; Rust lines 30,434 -> 30,300, prod code 15,027 -> 14,890
  Blockers: the 50% figure itself — reaching it means deleting product surface or the test suite that proves it, which needs a Manager call; ultra feature split deferred for the same reason (proof needs a workflow change, gain is Classic-image only)
  ```

## Latest Handoff
From→To: opencode.impl → (Manager)   model: —
Done: debloat hillclimb on the duplicate branch (see Open Threads); GitHub mariyaholic/mh-ticker untouched, nothing pushed
Next: Manager review of the duplicate at C:\Users\iuniq\AppData\Local\Temp\opencode\mh-ticker-hillclimb, branch chore/hillclimb-debloat-50
Files: WORKSTACK.md, LEARNINGS.md, STATE-MACHINES.md, src/theme.rs, src/ui.rs, src/source.rs, src/shot.rs
Verify: cargo test 589/589; --probe exit 0; exe sizes and PNG diffs as in the thread block
Blockers: none for review; the two decisions in Next wait on the Manager
