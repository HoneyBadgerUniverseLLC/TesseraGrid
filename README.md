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

## Scientific validation (development)

See [independent Golly cross-validation](docs/golly-validation.md) for reproducible reference comparisons and the limits of those results.

## Experimental Windows CE port

[Windows CE 2.0 / SH3](ports/windows-ce/README.md): experimental native port; see its build notes and qualification limits.
