# Operation: Tessera Refined — qualification register

2026-12-20. This is a qualification record, not a claim of release or universal feature parity. The desktop Rust engine is the behavioral reference. See [TG-IS 1.0](implementation-standard.md). Existing validated Golly Phase 1 evidence remains unchanged; scientific Phase 2 is separate.

| Candidate | Verified evidence | Outstanding release gate |
| --- | --- | --- |
| Desktop Rust 98e29c5 | 263 optimized tests and strict Clippy on Mac Studio | Combined exact-candidate Windows/Linux/macOS CI and release packaging |
| Canonical portable ports c60754b (integrated as c5c0a23) | Windows 2000 C89 shared cases; Windows CE C89; PicoCalc packed tracker with sanitizers; Hurd 42 Rust tests | VC6/Windows 2000, CE SH3, native PicoCalc, Hurd/X11 |
| Apple f3efa02 | 105 Rust tests; 73 Watch Golly frames; Swift roundtrip/typechecks; unsigned iOS/Watch build; five iPhone XCUITests | New signed build, native device acceptance, Apple version queue |
| SerenityOS 5e85bdd | Host ASan/UBSan model and repeat checks | Native Serenity GUI and target SDK |
| TempleOS c7342ed | Actual HolyC engine host tests, 11 models and three boundaries | Native HolyC graphical run |
| KIM Uno 0d0a0c0 | 145 physically captured frames / 9280 cells; emulator 1664 full generations; rebuilt 500-byte firmware identical to historically tested firmware | Documentation-only candidate, no new hardware firmware required |
| Vega/OS 1c3ad47 | Sanitized shared engine and application loop; make test | Native ESP32 build and actual VGA32 |
| Rogue/OS 1853215 | Actual 65C02 application machine-code tests, ROM/storage/FAT | Native Pico 2 W acceptance |
| Neo/OS 8c6c26a | Actual 65C02 application fixture upgrades, make test boot/session/apps/desktop | Native hardware acceptance |
| Mellivora/OS 75f4c50 | Portable fixtures and host interactive glider repeat P4 (+1,+1) | Native OS framebuffer/QEMU/Silver Fox; independent of 16.1 |
| HP620LX aeeecc0 | Strict C89 fixtures including normalized Wireworld mapping | Native CE2.0 SH3 and physical HP |
| Browser | Bounded opt-in repeat candidate; test qualification in progress | WebAssembly and headless preview parity |
| BSD and Gizmo | Preserve existing implementation and licenses | Native qualification and feature alignment; no automatic overwrite of Gizmo VS Code ownership |
| Satchel 4.0 | Separate canonical MAPP candidate, no OS change | Golden OS remains maintenance-only |
| PicoMite/MMBasic | Inventory required | No claim of parity |

Legacy native snapshot state numbering must remain backwards compatible: convert explicitly when exchanging Wireworld states (canonical 1=head, 2=tail, 3=conductor). Do not silently reinterpret old snapshots. A repeat tracker with bounded history/offset search cannot certify nonperiodicity. Platform-specific native tests and store review cannot be replaced by host compilation.

Do not recreate the excluded iPAQ project. Tessera Bloom remains a separate game. Publish verified sources through normal CI/review; do not release unqualified binaries, overwrite active branches, or withdraw pending App Store review.

