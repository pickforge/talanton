# Goals

A coding agent finishes with code that people can read, and never gets stuck because of Talanton.

Principles say how to choose. This file says whether it worked. Update a baseline only with a new measurement.

| Subsystem | Goal | Measure | Baseline | Target | Guardrail |
| --- | --- | --- | --- | --- | --- |
| Session gate | Blocks only debt the session added | Share of blocks on real sessions that a reviewer calls wrong | not measured | set after the first measurement | Known violations still block |
| Measurement | The same code always gets the same score | `corpus` CI job | 0 changed values across 56,306 functions in 14 repositories | 0 unexplained changes | A snapshot update explains its diff in the PR |
| Robustness | No input aborts or hangs the process | `fuzz` CI job and `crates/core/tests/robustness.rs` | Both pass. One known abort is open: [#66](https://github.com/pickforge/talanton/issues/66) | 0 known aborts | Files too deep to measure stay `UNVERIFIED` |
| Hook speed | The agent does not notice the gate | `Stop` hook, p95 of 30 runs | 21 ms with 1 changed file, 28 ms with 10, 92 ms with 50 | at most 100 ms with 50 | Same report as a full run |
| Install and update | A failed update leaves a working command | Tests on Linux x64 and arm64, macOS and Windows in CI | All four pass their tests | All four pass | No change without a request |
| Design system | Terminal output looks like the rest of the studio | `design` CI job | 0 findings. The checker does not see ANSI color codes, the `.sh` and `.ps1` installers, or that `FAIL` uses ember where the system reserves red for errors | 0 findings | Exceptions carry a reason |

## Conditions

Measured on 2026-12-28. CI baselines come from [run 52297494516](https://github.com/pickforge/talanton/actions/runs/52297494516) on `69cc322`. The `rust` job of that run fails in clippy, after its tests pass.

The design baseline comes from the `design` job of [#137](https://github.com/pickforge/talanton/pull/137), merged the same day.

Hook times use the installed 0.7.0 binary on Linux x64 with 6 cores, in a clone of this repository. Each changed file got one small function without violations. Blocking runs were not timed.
