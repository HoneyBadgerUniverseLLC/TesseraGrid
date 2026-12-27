# TesseraGrid implementation standard (TG-IS 1.0)

**Maintainer direction, 2026-12-20:** TesseraGrid's desktop Rust edition is the canonical reference for behavior. Every TesseraGrid edition, native port and embedded OS application follows the applicable portions of that reference. Different platform capabilities are intentional; correctness is not optional. This is a development standard, not a claim that all ports already conform. The maintainer authorized releases after verification. See [Operation Tessera Refined](operation-tessera-refined.md) for candidate qualification.

Reference baseline: canonical desktop master at 6eb76c499600313e7f425f80e2c77d349d0bf543; motion-aware/bookmark candidate 98e29c5e5fb9308b15244639f9f136166dee4604 (local, pending integration). Keep the independently validated Golly Phase 1 record (836,352 cell comparisons) unchanged; Phase 2 remains independent. Update the reference revision only after reviewed integration.

## Common semantics

- Synchronous evolution: each generation derives all next cells from the previous complete state. Coordinates are x right, y down, row-major; generation zero is the starting board.
- For binary Moore-neighborhood B/S rules, count the eight offsets (excluding the center); birth/survival masks cover 0–8. Conway B3/S23, HighLife B36/S23, Seeds B2/S and custom B0 rules must follow the reference wherever advertised. Fixed is dead outside; wrap is modulo each axis separately; reflection clamps to the nearest edge per the desktop engine. State which boundaries are supported; small-grid repeated offsets are counted as separate neighbors.
- For multi-state Generations, state 0 is dead, 1 is live, and 2 through C−1 are refractory; only state 1 contributes to live neighbor counts. Wireworld numbering and other automata/auxiliary state must match the corresponding desktop model. Never silently reinterpret an unsupported rule.
- Population means all nonzero cells; report live-state count separately if desired. An unchanged population is not a fixed point or proof of a cycle. Empty is not necessarily stable under B0.
- Seeded starts must be reproducible for a documented algorithm; do not promise that different PRNGs recreate identical boards from an integer seed. Use exact-state fixtures or RLE for cross-port experiments.
- Exact repeat = equality of the entire relevant state, including rule/boundary and auxiliary state when relevant. For wrap motion detection test a whole-board translation, comparing every state. Inspect previous retained frames newest-first and report the period, matching generation where available, and signed displacement from the prior frame to the current frame. Within a period prefer exact equality, otherwise the shortest signed torus displacement (squared distance, signed x then y tie-break; half-axis ties negative). A translating repeat is not by itself proof of a localized spaceship. Reject translation on non-wrap boundaries unless an independently specified finite-board detector exists.
- Bounded detectors must disclose the history length and displacement search limits. Reset on seed, clear, edits, rule/boundary changes, loads and history forks. Do not label a missed bounded detection as proof of nonperiodicity.
- A bookmark preserves the selected exact cells and rule, seed when meaningful, and source generation; restore starts a new history at zero unless full history is explicitly saved. Use bounded, validated, atomic local storage; reject invalid/unsupported inputs without changing the existing board or overwriting saved experiments. No mandatory network or accounts.
- Preserve graphics, accessible controls, responsive pause/step, useful native input conventions, original licenses and existing release compatibility. Separate test results from physical-device and packaging acceptance.

## Capability profiles

| Profile | Required baseline | Stretch capabilities, where feasible |
| --- | --- | --- |
| Full laboratory (desktop Rust, BSD target, iPhone/iPad) | Existing model/rule support, deterministic execution, precise history, exact exchange and validation | Motion-aware repeat, 256 previous frames, bookmarks, exact RLE/TG1 with full rule context, advanced generated rules, analysis/CLI when native |
| Compact laboratory (Hurd, Windows 2000, browser, HP 620LX) | Existing models, named B/S rules, boundary/edit/step/run, generation/population, deterministic fixture parity | Native bounded cycle analysis, safe RLE/export/bookmarks, supported custom rules, feasible GUI controls |
| Embedded (PicoCalc/Satchel, Vega, Rogue, Neo, Gizmo, Watch) | Accurate binary Life, existing rule presets and boundaries, native graphical output when supported, run/pause/step/edit/patterns | Bounded exact repeat, small wrap offsets when affordable, independent PRNG, local save/export if storage allows |
| Vintage minimal (KIM Uno and other severe constraints) | Exact supported cells, documented geometry, step/reset, reproducible fixtures, truthful counters when display permits | Basic patterns and bounded repeat or checksum diagnostics only if RAM, ROM and input permit |

Profiles are not certification. Preserve existing features beyond the minimum; don't remove capabilities because a target belongs to a smaller profile.

## Active implementation register

| Implementation / source of truth | Target | Current work and required next qualification |
| --- | --- | --- |
| Canonical desktop Rust | Full | Motion/bookmarks candidate passed 263 optimized tests and strict lint on Mac Studio; native graphics and Windows/Linux candidate CI still required. |
| Apple TesseraGrid Lab phone/tablet (James-HoneyBadger/Tessera_Grid_Apple) | Full | Native Rust candidate uses identical reference motion algorithm; local bookmark shelf; verify storage, Swift SDK builds and device UI before release. |
| Apple Watch, same project | Embedded | 24×16 binary Life/HighLife; four-frame, one-cell-per-axis wrap detector; host Golly and Swift checks; watch device acceptance required. |
| BSD, ports/bsd | Full | Align inherited Rust source carefully; preserve independent version, FreeBSD packaging and license. Native FreeBSD build, package and UI required. |
| Browser, feature/browser-edition | Compact | Audit WASM supported model subset and bridge; align state transitions and portable experiments within browser sandbox; no universal desktop parity claim. |
| GNU/Hurd, ports/debian-gnu-hurd | Compact | CLI exact/motion candidate, 256-frame or 16 MiB cap; wrap motion ≤64×64. Rust 1.85 compatible; native i386 Hurd/X11 test pending. |
| Windows 2000, ports/TesseraGrid_Windows2000 | Compact | C89 shared rule conformance; existing exact Brent cycles. Extend motion/RLE/bookmarks proportionately; native VC6 build and Windows 2000 test. |
| Operation Honey Bee, apps/TesseraGrid_Windows2000 | Compact | Consume reviewed canonical Windows 2000 port, not a disconnected fork; qualify SP candidate without altering OS release status. |
| HP 620LX Windows CE SH3, ports/windows-ce plus TesseraGrid_HP620LX | Compact | Shared rule presets/conformance; reconcile independent HP implementation with canonical source without losing its SDK support; actual HP hardware acceptance. |
| PicoCalc native Pico/OS app, ports/picoos; Satchel/OS bundled app | Embedded | Compact four-frame/one-cell-shift detector and shared tests; check binary arena, firmware, actual display/keyboard separately; Satchel 4.0 maintenance boundary remains. |
| Gizmo/OS, ports/gizmo-os | Embedded | Canonical consolidated source. Existing 65C02 model and accelerator behavior; add shared rule fixture cases and test real binary/hardware. Historical TesseraGrid_GizmoOS repository is not a separate development authority. |
| Neo/OS native and Mac emulator, Vega/OS, Rogue/OS, Mellivora/OS native and Silver Fox | Embedded/compact | Inventory each current bundled app; preserve OS-specific graphics/controls; compare exact fixtures and adapt only supported features. Test on actual hardware/emulator; do not claim that an OS build proves a CA engine. |
| TesseraGrid_TempleOS, TesseraGrid_SerenityOS | Compact | Native HolyC and Serenity C++ respectively: preserve target-specific rendering, test reference cases; incrementally align supported modes, exchange and bounded analysis. |
| TesseraGrid_KIMUno | Vintage minimal | Preserve tiny 6502/ATmega budget and assembly behavior. Add appropriate golden fixtures for the supported board and rule; no desktop UI/history mandate. |
| PicoMite/MMBasic and retro ports discovered during audit | Embedded/minimal | Verify exact source and hardware before changing; apply same reference semantics according to capability. |
| Historical consolidated BSD/Hurd/Pico/OS/Gizmo repositories | Historical | Preserve releases and licenses; new work in canonical source except explicitly authorized active branches. |
| Excluded iPAQ h4150 / iPAQ-specific Windows CE | Excluded | No recreation, dispatch, build, test or transfer; separate from HP 620LX. |
| Tessera Bloom | Separate product | Do not force laboratory UI or feature parity into the game. Shared automata should retain their documented rule semantics where used. |

## Conformance and release discipline

For each port compare full boards at every generation, not screenshots or just population. Test block, blinker, glider (including wrap seams and fixed edges), HighLife, Seeds and B0 if supported; rectangular and smallest valid dimensions where applicable; state transitions, invalid rule/import behavior, edits/history resets, deterministic continuation, and bounded-cycle false positives. Port-specific RNGs may differ; fixtures have explicit initial cells. Reuse the existing Golly fixture corpus and shared portable reference header at ports/conformance/life_reference.h. Do not substitute a self-generated output from the same engine for an independent oracle. Native target and physical test evidence must name the exact candidate, host, command, result and constraints.

Before updating each port, inspect its canonical source revision, outstanding changes and resource policy. Work in an isolated branch/worktree, use hb-dev-job --check and managed launcher on the approved host; do not overwrite in-flight OS/Apple/Phase 2 work. Keep any new import/export format versioned, preserve past releases and grants. Do not merge, tag or publish before the applicable qualification gates pass; hardware flashing requires separate authorization. Store submission must preserve any existing review. Record unsupported capabilities and unfinished verification rather than marking them passed.
