# Scientific cross-validation — Phase 2

Date: 2026-12-18. Desktop Rust engine, based on master
`6eb76c499600313e7f425f80e2c77d349d0bf543`.
This expands, and does not replace, [Phase 1](golly-validation.md).
Phase 1's published report and fixture are byte-for-byte unchanged. All
comparisons below test complete row-major states, not just populations.

## Results

| Test family | TesseraGrid cell-state comparisons | Discrepancies |
| --- | ---: | ---: |
| Phase 1 — Golly, both engines | 836,352 | 0 |
| Phase 2 — rectangular Golly, Main Simulation | 456,688 | 0 |
| Phase 2 — literal finite B0 trajectories, Main Simulation | 139,644 | 0 |
| Phase 2 — literal finite B0 trajectories, Rule Explorer | 124,416 | 0 |
| Phase 2 — exhaustive finite one-step transitions, Main Simulation | 148,662 | 0 |
| **Phase 2 subtotal** | **869,410** | **0** |
| **Combined** | **1,705,762** | **0** |

The full desktop Rust 1.95.0 locked offline all-targets run on Apple Silicon
passed 257 tests (204 library, 27 integration, 5 reference, 21 other
integration tests; the benchmark target also completed). Formatting and
Clippy for the reference integration test passed. No production simulation
code, rule semantics, or Phase 1 evidence changed. There were no discrepancies
in the qualified runs. An initial generator failure on the large rectangle
was traced to Golly formatting populations with thousands separators; the
parser now handles them and still verifies the complete population.

## Experiments and oracles

### A. Golly 3.3: non-B0 rectangular boards

| Case | Board (width × height) | Rule | Boundary | Generations sampled |
| --- | --- | --- | --- | --- |
| Edge glider | 11 × 7 | B3/S23 | Wrap | 0–24 |
| Edge glider | 7 × 11 | B3/S23 | Fixed | 0–24 |
| Seeded soup | 31 × 18 | B3/S23 | Wrap | 0–12 |
| Seeded soup | 18 × 31 | B3/S23 | Fixed | 0–12 |
| Seeded soup | 64 × 24 | B36/S23 | Wrap | 0–16 |
| Seeded soup | 24 × 64 | B36/S23 | Fixed | 0–16 |
| Seeded soup | 19 × 13 | B2/S | Wrap | 0–16 |
| Mixed states | 13 × 19 | B2/S/C3 | Wrap | 0–16 |
| Mixed states | 13 × 20 | B3/S23/C8 | Fixed | 0–16 |
| Seeded soup | 251 × 201 | B3/S23 | Wrap | 0–2 |

164 Golly frames contain 234,753 reference cells. The largest board contains
50,451 cells, above the engine's documented 50,000-cell parallel threshold.
Width and height are independent; odd dimensions use top-left coordinates
(-floor(width/2), -floor(height/2)). The generator verifies generation,
coordinate sequence, initial placement and nonzero population. Applicable
built-in and Custom Rules modes are independently exercised. The binary
Golly trajectories were also verified by the independent finite model in
section B; the two multistate cases are Golly-only.

### B. Literal finite-board reference and B0

The independent Python standard-library model does not import or call
TesseraGrid. It constructs a one-cell halo, sums the eight directional
samples of each 3 × 3 window, and applies the specified birth/survival sets
simultaneously. Fixed inserts zero; wrap uses the opposite edge; reflect
repeats the edge, including corners. Directional offsets remain distinct
even when they map to the same tiny-board cell. This defines the tested
finite-board contract explicitly, rather than inheriting a boundary
implementation from TesseraGrid.

For each of B0/S, B0/S8 and B03/S23, test empty (7 × 4), one corner seed
(4 × 7), deterministic soup (13 × 9), and full (5 × 3) boards with all
three boundaries. Also test empty and seeded 48 × 48 toroidal boards for
each rule, in both Main Simulation and Rule Explorer. All cases sample
generations 0–8. There are 42 trajectories and 378 exact frames (139,644
reference cells). Rule Explorer is fixed at 48 × 48 wrap and is not claimed
to validate rectangular or other boundary configurations.

#### Golly B0 representation and independent triangulation

QuickLife 3.3 raw B0 output is not a reliable literal finite-board cell
oracle: on an empty 7 × 4 B0/S torus it reported population 0 at every
sample, while the literal rule alternates 0 and 28. On B0/S8 the literal
empty torus becomes full and remains full, while raw Golly reported 0.
Eight raw diagnostics (both rules, fixed/wrap, empty/corner, generations
0–4) retain both observed and literal states under the separate
`b0_diagnostics` JSON key. These are **not** regression expectations or
included in the comparison totals; they document a representation/
boundary incompatibility, not a demonstrated TesseraGrid defect.

To qualify the toroidal B0 cases against a second implementation, use an
explicit complement transformation, not QuickLife's raw B0 mode.
Let p be the physical state, e = p XOR c, with c a whole-board complement
bit. For a torus, the physical neighbor count is n if c=0 and 8−n if c=1,
where n is the encoded neighbor count. The encoded rule is

    e_next = F(e XOR c, n if c=0 else 8−n) XOR c_next

where F applies the original B/S rule. For B0 with S8, c is constantly 1
(including the initial state). Otherwise c alternates, starting at 0.
The resulting encoded rules never contain B0. Each encoded one-step
experiment is executed by unmodified bgolly with a literal non-B0 rule,
then decoded back to the original physical state and compared cell by cell
to the independent finite model. All 18 wrap trajectories, 144 steps and
115,104 post-initial reference cells matched, including the 48 × 48 cases.
The manifest preserves the exact sequence of encoded rules and canonical
decoded trajectory digests. This cross-check overlaps section B and is
not double-counted in the headline TesseraGrid comparison total. Fixed
and reflect cannot use this torus transformation without changing the
halo, so their B0 evidence is strictly from the literal finite model.

### C. Exhaustive tiny-grid boundary matrix

For each width and height independently from 1 to 3, enumerate every
binary initial state in increasing numeric bitmask order, with bit i
representing row-major cell i. For each of seven rules and three boundary
conditions, independently compute one synchronous transition:

- B3/S23, B36/S23, B2/S, B0/S, B0/S8, B03/S23, B/S0.
- Wrap, fixed-dead, reflect (edge repetition).

The 189 groups cover 14,322 distinct rule/boundary/initial-state
combinations (115,626 reference next-cell states). Conway and High Life
built-in engines additionally run their applicable groups, producing
18,414 actual engine transitions and 148,662 exact next-cell comparisons.
The test validates every group exactly once and initializes each input
explicitly. All one-step inputs are exhausted for these dimensions and
rules; this is stronger than random sampling but is not exhaustive for
other board sizes or rules. The initial-state checks are not added to the
transition comparison count.

## Fixtures and provenance

- [Phase 1 fixture](../tessera-grid-rs/tests/fixtures/golly-vectors.json)
  retains the canonical Phase 1 case digest
  `43cb4c30a61036600c11ef3d40bf6a52e81531320fce1bc21c71f2b7ebab4469`.
- [Phase 2 Golly fixture](../tessera-grid-rs/tests/fixtures/golly-phase2-vectors.json)
  stores complete rectangular frames, the transformed-B0 manifest and raw
  diagnostics separately.
- [Phase 2 finite fixture](../tessera-grid-rs/tests/fixtures/finite-phase2-vectors.json)
  stores complete B0 trajectories and the dense exhaustive transition table.
- [Generator](../scripts/generate_golly_phase2.py) uses the parameterized
  [Phase 1 generator](../scripts/generate_golly_vectors.py) for Golly;
  [Rust harness](../tessera-grid-rs/tests/golly_reference.rs) validates
  case identity, mode, dimensions, boundary, generation, state length, state
  range, population and every cell with first-mismatch coordinates.

Both the previously qualified Apple Silicon bgolly build and Debian
trixie amd64 package (Golly 3.3-1.1+b4) regenerated the new reference data
independently. The two executables retain the Phase 1 binary hashes.
The finite fixture is byte-identical on both hosts; Golly fixture metadata
includes the platform-specific executable hash, while the following
canonical JSON sections (sorted keys, compact separators) matched:

| Section | SHA-256 |
| --- | --- |
| cases | ab188f55bfa50f6518324e10050f744612f3b2436b33370dbf955da3d53fe47b |
| b0_transformed_wrap | e2f9ff3403f871dbd1b043bb381a5d56af4a94bb559a6ebbfb95cdcf55f0723d |
| b0_diagnostics | c57cec2d9943f07b20257fae20ccd45afe60e28b020f20068c4e9e42337666b1 |

Full-file SHA-256:
- Mac Golly fixture: c4af20776c736ba7a78a77c7673c3e06a150aae190ca80c04410a1572f2bd792
- Debian Golly fixture: 5a1b13f4cd0939238151f67898476d4f132b978ed2b6a00efb8cbbd2a2980431
- Finite fixture (both): 27f28a593f4f6c3cc878c86c43df05b3ba3097da555f8ca1c335b40ff965a0b6

An additional repeat on the Mac produced byte-identical Phase 2 fixtures;
the refactored Phase 1 generator reproduced the original canonical digest.

## Reproduction

From the repository root, use Python 3 without optimization and an
unmodified bgolly 3.3. Use a fresh output directory to avoid replacing
tracked data:

```sh
out=$(mktemp -d)
python3 scripts/generate_golly_vectors.py --bgolly /path/to/bgolly \
  --output "$out/phase1.json"
python3 scripts/generate_golly_phase2.py --bgolly /path/to/bgolly \
  --output-dir "$out"
python3 - "$out" <<'PY'
import hashlib, json, pathlib, sys
out = pathlib.Path(sys.argv[1])
for name, keys in [
    ("phase1.json", ["cases"]),
    ("golly-phase2-vectors.json", ["cases", "b0_transformed_wrap", "b0_diagnostics"]),
]:
    data = json.loads((out / name).read_text())
    for key in keys:
        print(name, key, hashlib.sha256(
            json.dumps(data[key], sort_keys=True, separators=(",", ":")).encode()
        ).hexdigest())
print("finite fixture", hashlib.sha256(
    (out / "finite-phase2-vectors.json").read_bytes()
).hexdigest())
PY
cd tessera-grid-rs
cargo test --locked --test golly_reference -- --nocapture
cargo test --locked --all-targets
cargo fmt --all -- --check
cargo clippy --locked --test golly_reference -- -D warnings
```

Stored-fixture Rust tests need neither Python, Golly nor network access
after dependency resolution. The Golly program is not linked or packaged
with TesseraGrid.

## Limitations

These are bounded desktop experiments, not a certification or blanket
claim of correctness for all rules, dimensions, algorithms, generations
or platforms. The independent finite model is a second implementation
of the specified boundary contract, not a third-party certification.
The current Golly evidence uses the historical 3.3 baseline, not a recent
Golly release. Port/mobile parity, longer trajectories, broader B/S
rule coverage, nonbinary exhaustive experiments, other cellular automata,
metadata/data-export validation and outside replication remain future work.
Rust execution has been qualified on Apple Silicon in this phase; Debian
was used for independent reference generation, not a full Rust build.
