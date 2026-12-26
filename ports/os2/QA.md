# Native OS/2 qualification — 2026-12-26

Target: OS/2 Warp 4.52, native 32-bit LX Presentation Manager and console
programs. Built with Open Watcom v2 (2026-12-05 Linux x64), 486 instruction
target. Actual acceptance environment: QEMU/KVM x86 virtual machine,
Pentium III profile, one CPU, 128 MiB RAM, HPFS, no network.
Physical 486 hardware and other OS/2 releases were not tested.

## Regression and acceptance

- Portable regression with warnings as errors and ASan/UBSan:
  all 11 modes, determinism, TGC sessions, Wireworld migration, entropy,
  analysis, history, auxiliary state and cycle fixtures passed.
- RLE regression: binary Life RLE, boundary fixture 512x512, 5,000
  deterministic fuzz inputs, including rejection without grid changes.
- Open Watcom native build and LX console regression programs passed
  on OS/2 Warp 4.52.
- Repaired clone rebooted to Workplace Shell; HPFS, command prompt and
  pointer operational. All repairs restricted to a copy-on-write overlay.
- Native PM launch, menu navigation, mouse editing, pattern placement,
  randomization, step, run/pause, clear, save/open and exit exercised.
- Custom B36/S23, invalid rule rejection, four-state Generations, Elementary
  rule 90 save/restore, history back/forward and population graph verified.
- RLE import: standard glider (5 occupied cells); malformed import
  rejected transactionally.
- Initial large-grid layout overlap fixed; corrected executable verified
  512x512 auto-maximize, unobscured graph/status, step, centered rule dialog,
  and 256x256 randomization with accelerated running.
- Baseline endurance: 30 minutes, 128x128 Wireworld, 15,407 iterations,
  responsive pause. Final corrected executable qualified separately.

## Exact binary SHA-256

| File | SHA-256 |
| --- | --- |
| TESSERA.EXE | `06245b45428cf122152b32c987193d1b913d75c777d1ecae276fe08a4921a696` |
| TGTEST.EXE | `eaf3e0674fe420511cd2ec8f56267d4a1790a3a4560c8ff2d76319eefafee7dd` |
| TGFEAT.EXE | `da2a69d5db2333b830d7b2fd7e0b5bbe3b96d5e0c2b82d683e72a6a9242fb36d` |

Binary-only ZIP is repackaged from the qualified executables without
rebuilding them. It contains a sample glider, MIT license, README and
SHA-256 manifest; ZIP CRCs and all binary hashes were verified.
No OS/2 installation media, VM images or private test data are distributed.

Known limits: serial engine, binary RLE only, history limited to 100
in-memory snapshots (not persisted in TGC). OS/2 guest networking and
audio are outside application scope and disabled in qualification.

## Final corrected-build endurance and smoke

- PASS: 30 minutes 9 seconds, 31/31 running-status captures. Conway Life,
  256x256, Fast mode with rolling graphical population history.
  At final capture: generation 11,153, 1,978 occupied cells, 100/100
  snapshots. Host VM RSS moved from 183,860 to 181,428 KiB (no observed
  growth; this is not a guest heap profiler).
- PASS: pause at generation 11,159; step to 11,160; undo to 11,159
  (99/100 snapshots); redo to 11,160 (100/100).
- PASS: saved generation 11,160/population 1,978, cleared to 0/0, then
  opened the saved file and recovered 11,160/1,978.
- PASS: orderly exit, restarted both native console regression programs
  with passing results, relaunched the exact GUI, imported glider
  (5 cells), and opened the centered rule dialog.

OS/2 media and VM repair are not part of the distribution. Final
integration CI and the release publication record are separate gates.
