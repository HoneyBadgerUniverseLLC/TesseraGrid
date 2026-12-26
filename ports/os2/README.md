# TesseraGrid/OS2

Native 32-bit Presentation Manager port of TesseraGrid for OS/2 Warp.
The MIT-licensed classic engine is based on TesseraGrid Windows 2000
(upstream revision 276fac8320f436641828655532f5dcc84b56cf65).
The original copyright and MIT license are retained.

## Build and run

Set WATCOM to Open Watcom v2 (tested with 2026-12-05 Linux x64) and run
./build.sh. It builds TESSERA.EXE (GUI), TGTEST.EXE (engine tests), and
TGFEAT.EXE (new feature tests). Run the tests in a writable guest folder.

Copy TESSERA.EXE to HPFS and run it. Use the native menus:
- File: open/save TGC sessions or import binary Life RLE.
- Simulation: run/pause, step, clear, randomize, Fast/Slow.
- Automaton: 11 modes. Edit rules for custom B/S, Generations (3-16
  states) and elementary (0-255) automata. In other modes applying
  the rule dialog switches to custom B/S and maps occupied cells to live.
- Pattern: glider, blinker, block, row, Wireworld circuit.
- Grid: 32 through 512 cells per side, wrap, dead boundary or clamp;
  Hex and Ant retain their engine-specific wrapping behavior.
- History: back/forward through the most recent 100 snapshots;
  changing after going back discards future history. Analysis shows
  population, state counts, entropy, occupied bounds and cycle period;
  the optional population chart tracks retained snapshots. A rule
  change, edit or history navigation resets cycle detection.
- Mouse click cycles a cell's state and pauses execution.

RLE import accepts standard binary b/o/$/! patterns with x/y header,
optional B/S rule or legacy survival/birth notation, max 512x512.
The pattern is centered in a power-of-two square. Invalid input leaves
the grid unchanged. Extended multistate RLE is not supported.
TGC sessions retain auxiliary state and custom rules. History is
in-memory only and is not stored in TGC. The native engine is serial.

Version 1.0.0 targets OS/2 Warp 4.52. Native qualification is on an
x86 virtual machine; physical 486 hardware has not been tested.
See QA.md for qualification evidence and limitations.
