![TesseraGrid](hb-classic-banner.svg)

# TesseraGrid

A cellular automata simulator for exploring Conway's Game of Life and other rules. Draw patterns, run experiments and export results using the desktop app or command line.

![TesseraGrid](docs/screenshot.png)

```sh
./run-simulation.sh
```

[Downloads](https://github.com/HoneyBadgerUniverseLLC/TesseraGrid/releases) | [User guide](docs/user-guide.md) | [CLI](docs/cli.md) | [Experiments](docs/experiments.md) | [Platform ports](ports/) | [MIT license](LICENSE)

For Apple platforms, see [TesseraGrid Lab](https://github.com/James-HoneyBadger/Tessera_Grid_Apple). [Tessera Bloom](https://github.com/James-HoneyBadger/Tessera_Bloom) is a separate casual living-pattern garden, not the scientific edition. See the [project directory](https://github.com/HoneyBadgerUniverseLLC/.github/blob/main/PROJECTS.md) for standalone retro ports.

## Rule Explorer preview

Try [Rule Explorer](docs/rule-explorer.md) in this development build. Choose Collision, run until the board repeats, then rewind to see how two gliders settle into a block. Share a rule code or copy a board as RLE.

## Scientific validation

Phase 1 (December 16, 2026) compared the desktop Rust simulation engine and Rule Explorer with Golly 3.3, using exact cell states from independent Apple Silicon and Linux x86-64 reference builds.

**836,352 exact cell-state comparisons against Golly — zero discrepancies.**

| Engine | Cell-state comparisons | Discrepancies |
| --- | ---: | ---: |
| Main Simulation (built-in and Custom Rules) | 562,176 | 0 |
| Rule Explorer | 274,176 | 0 |
| **Total** | **836,352** | **0** |

The reference dataset contains 145 complete 48 × 48 frames (334,080 oracle cell states) across 10 experiments. The tests cover Conway's Life, HighLife, Seeds and multistate rules; fixed-dead boundaries were tested for Conway's Life in Main Simulation, while Rule Explorer uses toroidal boundaries. All 254 desktop tests passed at the Phase 1 baseline.

These results establish agreement for the tested conditions, not universal equivalence or validation of every platform.

Phase 2 (December 18, 2026) adds **869,410 exact cell-state comparisons with zero discrepancies**, using rectangular Golly cases, literal finite B0 trajectories (with complementary-rule Golly cross-checks for wrap), and exhaustive binary states on every 1–3 × 1–3 board across wrap, fixed and reflecting boundaries. The combined total is 1,705,762 comparisons. The added evidence is not entirely Golly-derived; see the [Phase 2 report](docs/golly-validation-phase2.md) for the separate oracle counts and limitations.

### Reproduce the results

- [Full validation report](docs/golly-validation.md) — method, provenance, results and limitations.
- [Reference fixtures](tessera-grid-rs/tests/fixtures/golly-vectors.json) and [Golly vector generator](scripts/generate_golly_vectors.py).
- [Rust regression tests](tessera-grid-rs/tests/golly_reference.rs).

Run the checked-in reference tests from the repository root:

```sh
cd tessera-grid-rs
cargo test --locked --test golly_reference -- --nocapture
```

No Golly installation is needed to run the stored-fixture tests. The report explains how to regenerate and verify the independent reference data.

## Experimental Windows CE port

[Windows CE 2.0 / SH3](ports/windows-ce/README.md): experimental native port; see its build notes and qualification limits.
