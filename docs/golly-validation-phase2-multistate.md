# Scientific cross-validation — finite multistate Phase 2 extension

December 19, 2026. This supplements the existing Phase 1 and Phase 2
reports; neither those reports nor their fixtures are modified. This
independent reference is a literal finite-board Python model, not Golly.

| Rules | Groups | Exact one-step engine transitions | Compared next-cell states | Differences |
| --- | ---: | ---: | ---: | ---: |
| B2/S/C3 (Brian's Brain) | 12 | 306 | 1089 | 0 |
| B3/S23/C8 (Generations) | 12 | 12696 | 49944 | 0 |
| **Total** | **24** | **13002** | **51033** | **0** |

The two built-in Main Simulation modes were exercised on width and height
independently 1–2 and all three supported boundaries. For every board the
test exhausts **all** initial states (not merely binary seeds), using
row-major little-endian base-C enumeration. State 0 is dead, 1 is alive,
and 2 through C−1 are refractory. Birth occurs at the rule's birth count;
a living cell survives at the survival count or enters state 2. A
refractory cell advances and eventually returns to 0. Only state 1
contributes to the eight directional Moore samples. Fixed returns dead
outside the board, wrap uses modulo and reflect repeats the closest edge.
Duplicate directional samples on degenerate boards intentionally count
separately, as in the Phase 2 finite contract.

The generator uses only Python's standard library, with literal
coordinate sampling independent of TesseraGrid. The Rust integration
test verifies the complete coverage matrix, exact input cells, resolved
mode/rule/state range, generation, boundary, population and every output
cell; a mismatch includes the rule, input and coordinate. Initial-state
and population assertions are not added to the comparison count.

On the Mac Studio, the generator produced byte-identical results on two
runs and the new integration test passed. SHA-256 of the fixture:
`3d866f5699266b052ca93d540cd7a5a01f279dc2666cba8d3978459b4a5112b2`.

Reproduce from the repository root:

```sh
out=$(mktemp -d)
python3 scripts/generate_golly_multistate_phase2.py --output "$out/vectors.json"
cmp "$out/vectors.json" tessera-grid-rs/tests/fixtures/finite-multistate-phase2-vectors.json
cd tessera-grid-rs
cargo test --locked --offline --test golly_reference --test golly_multistate_phase2 -- --nocapture
```

The experiment adds evidence for these particular built-in rules,
dimensions and one-step inputs. It does not test arbitrary C4 rules,
longer mixed-state trajectories, all other platforms or outside
replication, nor does it constitute a certification. The preceding total
of 1,705,762 plus this 51,033 yields 1,756,795 bounded exact comparisons.
