![TesseraGrid](hb-classic-banner.svg)

# TesseraGrid

A cellular automata simulator for exploring Conway's Game of Life and other rules. Draw patterns, run experiments and export results using the desktop app or command line.

![TesseraGrid](docs/screenshot.png)

```sh
./run-simulation.sh
```

[Downloads](https://github.com/HoneyBadgerUniverseLLC/TesseraGrid/releases) | [User guide](docs/user-guide.md) | [CLI](docs/cli.md) | [Experiments](docs/experiments.md) | [Platform ports](ports/) | [MIT license](LICENSE)

## Rule Explorer preview

Try [Rule Explorer](docs/rule-explorer.md) in this development build. Choose Collision, run until the board repeats, then rewind to see how two gliders settle into a block. Share a rule code or copy a board as RLE.

## Scientific validation

Phase 1 (December 16, 2026) compared the desktop Rust simulation engine and Rule Explorer with Golly 3.3, using exact cell states from independent Apple Silicon and Linux x86-64 reference builds.

- 10 experiments, 145 reference frames and 836,352 cell-state comparisons: no discrepancies.
- Tested Conway's Life, HighLife, Seeds and multistate rules on toroidal and fixed-dead boundaries.
- All 254 desktop tests passed; reference fixtures and reproducible generation scripts are included.

These results establish agreement for the tested conditions, not universal equivalence or validation of every platform. See [the full Golly validation report](docs/golly-validation.md) for the method, results, provenance, reproduction steps and limitations.

## Experimental Windows CE port

[Windows CE 2.0 / SH3](ports/windows-ce/README.md): experimental native port; see its build notes and qualification limits.
