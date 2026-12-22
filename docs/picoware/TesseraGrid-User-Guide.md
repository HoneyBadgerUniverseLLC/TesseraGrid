# TesseraGrid 0.1.2 — User Guide

TesseraGrid is a 64 × 64 cellular automata laboratory. It begins with a five-cell Conway glider, paused at generation zero. You can experiment with three rule sets, individual cells, boundary behavior, seeded random starting patterns and speed. No network access is needed.

## Quick start

Open TesseraGrid from the PicoWare custom applications list. Press N once: the generation should become 1 while the five-cell glider remains at population 5. Press Space to animate; press Space again to stop. H opens the built-in help screen; Back closes help and returns to the same grid (paused). Q exits the app.

## Controls

| Key | Action |
|---|---|
| Arrows or W/A/S/D | Move cursor (wraps around the grid) |
| Enter, Center or E | Toggle selected cell; pauses animation |
| Space | Run/pause |
| N | Pause and advance one generation |
| R | Seeded random board; starts at generation zero, paused |
| C | Clear board and counters; pause |
| P | Restore five-cell glider and center cursor; pause |
| M | Cycle Life, HighLife, Seeds |
| B | Toggle Wrap / Edge |
| + or = | Increase speed |
| - or _ | Decrease speed |
| H | Open/close Help; pausing on entry |
| Back / Escape | Close Help, or exit from the grid |
| Q | Exit, including from Help |

## Reading the display

Gen is the number of simulated steps; Pop is the count of currently living cells. Speed is shown in eight positions (1 slowest, 8 fastest). Actual timing depends on the device and drawing load. RUN means continuous evolution and PAUSE means stopped. Wrap connects opposite sides of the board; Edge treats cells outside the board as empty. Colors identify the selected rule and distinguish recently born cells from established living cells. A colored cursor marks the cell you are editing.

## The three rules

| Rule | Birth if dead | Survive if alive |
|---|---|---|
| Conway Life (B3/S23) | 3 living neighbors | 2 or 3 |
| HighLife (B36/S23) | 3 or 6 | 2 or 3 |
| Seeds (B2/S) | 2 | Never |

Each cell has eight possible neighbors. All updates occur together. Try the same starting pattern with each rule; it may evolve very differently.

## Experiments

1. Restore a glider with P; step four times with N and observe its movement under Life.
2. Clear with C, draw a line of three living cells, and step twice under Life. Observe the alternating orientation.
3. Clear, randomize with R, and compare Life with HighLife and Seeds. Restore a glider with P whenever you want a known starting pattern.
4. Set Wrap versus Edge with B and observe patterns near a boundary.

## Troubleshooting and limitations

If nothing changes, ensure a pattern exists and RUN is active, or use N. If Shift-minus does not produce the expected key on your firmware, use plain minus. Use = to speed up if + is difficult to enter. Q exits from the Help screen too; use Back or H to close Help without exiting.

The application does not save boards or support external pattern files in this version. Exiting or relaunching resets the board. It is free and MIT licensed.
