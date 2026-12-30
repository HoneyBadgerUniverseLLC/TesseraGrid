![TesseraGrid](hb-classic-banner.svg)

# TesseraGrid

<!-- hbu-portfolio-badges -->
[![Ci](https://github.com/HoneyBadgerUniverseLLC/TesseraGrid/actions/workflows/ci.yml/badge.svg?branch=master)](https://github.com/HoneyBadgerUniverseLLC/TesseraGrid/actions/workflows/ci.yml) [![Release](https://img.shields.io/github/v/release/HoneyBadgerUniverseLLC/TesseraGrid?include_prereleases)](https://github.com/HoneyBadgerUniverseLLC/TesseraGrid/releases) [![License](https://img.shields.io/github/license/HoneyBadgerUniverseLLC/TesseraGrid)](https://github.com/HoneyBadgerUniverseLLC/TesseraGrid/blob/master/LICENSE)
<!-- /hbu-portfolio-badges -->

[Project Wiki](https://github.com/HoneyBadgerUniverseLLC/TesseraGrid/wiki)

A cellular automata simulator for exploring Conway's Game of Life and other rules. Draw patterns, run experiments and export results using the desktop app or command line.

![TesseraGrid](docs/screenshot.png)

```sh
./run-simulation.sh
```

[Downloads](https://github.com/HoneyBadgerUniverseLLC/TesseraGrid/releases) | [User guide](docs/user-guide.md) | [CLI](docs/cli.md) | [Experiments](docs/experiments.md) | [Platform ports](ports/) | [MIT license](LICENSE)

For Apple platforms, see [TesseraGrid Lab](https://github.com/HoneyBadgerUniverseLLC/Tessera_Grid_Apple). [Tessera Bloom](https://github.com/HoneyBadgerUniverseLLC/Tessera_Bloom) is a separate casual living-pattern garden, not the scientific edition. See the personal [TempleOS](https://github.com/James-HoneyBadger/TesseraGrid_TempleOS), [Debian GNU/Hurd](https://github.com/James-HoneyBadger/TesseraGrid_Debian_GNU_Hurd), and [OS/2 Warp](https://github.com/James-HoneyBadger/TesseraGrid_OS2) ports, and the personal [KIM Uno](https://github.com/James-HoneyBadger/TesseraGrid_KIMUno) validation port.

## TesseraGrid Nano — Arduino UNO R3

TesseraGrid Nano is a tiny, native C implementation of Conway's Game of Life for the ATmega328P and a single MAX7219 8 × 8 LED matrix. It runs on 64 physical pixels with 2 KiB of SRAM; the Life board and next-generation buffer use eight bytes each. It includes glider, still life, oscillator, random and edge patterns, adjustable generation speed, wrapping and a USB serial console.

https://github.com/user-attachments/assets/ea119dcc-7d1b-4dc5-b7ee-d24c7d458feb

*12-second original recording (trimmed only) of Conway's Game of Life on the physical UNO R3 and MAX7219.*

Originally released as part of [Nimble/OS 1.0.0](https://github.com/James-HoneyBadger/Nimble_OS/releases/tag/v1.0.0), a separate personal MIT-licensed project. Both the MAX7219 and hardened 1602 LCD keypad profiles passed owner-confirmed physical functional tests, 30-minute endurance runs and three cold boots each on Arduino UNO R3. LCD qualification used a 1 kΩ series resistor on D10; consult the wiring guide before connecting a shield.

- [Nimble/OS source and documentation](https://github.com/James-HoneyBadger/Nimble_OS)
- [Nimble/OS 1.0.0 original release](https://github.com/James-HoneyBadger/Nimble_OS/releases/tag/v1.0.0)
- [Nimble/OS 1.0.1 maintenance release and Arduino firmware](https://github.com/James-HoneyBadger/Nimble_OS/releases/tag/v1.0.1)
- [Download the 12-second original hardware demonstration (MP4)](https://github.com/James-HoneyBadger/Nimble_OS/releases/download/v1.0.1/Nimble-OS-TesseraGrid-Nano-Original-Demo.mp4)
- [Watch on the personal project website](https://james-honeybadger.github.io/#tesseragrid-nano)

The Nano implementation is maintained in Nimble/OS, not duplicated in this repository.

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

Maintained by Honey Badger Universe LLC. Existing copyright, license grants and third-party notices remain in effect.

## Community

Join the [Honey Badger Universe Discord](https://discord.gg/Vu2sq8WYbN) for informal project discussion. Please use GitHub for reproducible bug reports and source changes.
