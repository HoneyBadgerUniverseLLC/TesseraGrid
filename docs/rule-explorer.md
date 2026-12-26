# Rule Explorer

On desktop choose **Simulation → Rule Explorer** or use the Automaton sidebar. On iPhone and iPad tap **Rule Explorer** below the model picker. The lab runs a separate 48 × 48 board with wrapping edges. Opening the lab pauses normal playback. The original board stays intact.

## Try a collision

Choose **Collision**, select **Repeat** (Exact repeat on desktop), then Run. Two gliders leave a block. Generation 23 matches generation 22. Drag History back to 21, then Step. There are four live cells in both generations 21 and 22, but the arrangement changes.

**Population** stops after five consecutive steps without a change in the number of nonzero cells. Try Glider to see why this does not imply a still life. **Repeat** compares every cell, including fading states, with the previous 256 boards at most. It detects period 1 and longer loops at the same coordinates. Exact Repeat does not compensate for motion. Blinker repeats after two steps.

On desktop, **Motion-aware repeat** also compares the entire multistate board after cyclic x/y translation. It reports the shortest detected period within the retained 256 generations, the first matching generation for that repeat, and the signed x/y displacement in cells (positive x right, positive y down). A zero shift at period 1 identifies a still life (or an empty fixed point); a longer zero-shift loop is a stationary oscillator. A nonzero shift identifies a translating repeat, such as a glider after four generations. This is a whole-torus result, not proof that a localized spaceship exists. Symmetric boards may have several equivalent offsets; the shortest signed offset is reported with deterministic ties. Exact equality wins over equivalent nonzero shifts. A repeat outside the retained window is not guaranteed to be detected.

History keeps the current board and up to 256 earlier boards. Stepping from an earlier point replaces the later history. Restart returns to the starting board, including an imported pattern.

## Choose a rule

**Birth / Survival** uses the eight surrounding cells. Apply starts a fresh board. In B3/S23, three neighbors cause birth and two or three allow survival. B36/S23 is HighLife. B2/S/C3 is Brian’s Brain. Generations also accepts survival/birth/states, for example 23/3/4. Only state 1 counts as a live neighbor. A dying cell progresses through the remaining states before returning to zero.

For generated rules, choose a Moore square or von Neumann diamond, radius 1–3 and 2–8 states. The center is included. The five modes use different information to choose the next state.

| Mode | What matters |
| --- | --- |
| Anisotropic | The arrangement and orientation of cells |
| Isotropic | The arrangement, treating rotations and reflections alike |
| Totalistic | The sum of state values |
| Shell-totalistic | Separate sums for each squared distance from the center |
| State-totalistic | The number of cells in each state |

Activation controls how often a neighborhood is assigned a nonzero output. Density controls the starting board. Keep empty neighborhoods empty prevents spontaneous births in empty space. A new seed changes the generated mapping and starting board. In Birth / Survival mode it changes only the starting board.

## Exchange experiments

- A TG1 code or JSON recreates the rule and its seeded start. The code uses URL-safe Base64. It is specific to TesseraGrid.
- Copy RLE to preserve the board at the selected generation. Import starts a new history at generation zero. Smaller patterns are centered. Keep the TG1 comment for generated rules. Other tools may not understand these rules.
- Paste a code, JSON, rule string or RLE text into Import. Use a single pattern up to 48 × 48 with a terminating exclamation point. Input is limited to 32 KiB. Desktop users can also save the selected board directly as an RLE file.

Desktop **Experiment bookmarks** save up to 64 named exact frames locally, with the rule, random seed, all cell states and original generation. Restore starts a fresh experiment at generation zero using that selected frame; it does not reconstruct earlier history. Copy RLE exports a saved bookmark without changing the active board. Duplicate names are rejected rather than silently overwritten. Bookmarks are stored atomically beside the application settings; invalid storage is reported without overwriting the existing file. No network or account is required. These new motion-aware and bookmark controls are desktop-first; other editions retain their existing features.

## Credits

[Cenysor’s Cells](https://cenysor.neocities.org/programming/cells/) inspired the rule generation controls. **minh27ten** suggested combining rule strings and automatic stops with history and RLE for collision analysis. A follow-up suggestion from **minh27ten** inspired motion-aware period/displacement reporting and experiment bookmarks. TesseraGrid implements its own rules and exchange format.

## Development checks

The release test suite exercises the desktop modal, the 256-step history window, the collision, the blinker, glider motion, fading states, symmetry, invalid input and the exchange formats. Run `cargo test --release --locked` in `tessera-grid-rs`.

The December 15, 2026 local Cargo audit reported the same two quick-xml advisories and seven warnings as the pre-feature lockfile. RUSTSEC-2026-0194 and RUSTSEC-2026-0195 remain open. The Explorer exchanges JSON, compact codes and RLE. It does not parse XML.
