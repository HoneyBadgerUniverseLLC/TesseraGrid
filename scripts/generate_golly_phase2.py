#!/usr/bin/env python3
"""Generate Phase 2 references; never overwrite Phase 1 evidence."""
import argparse
import base64
import hashlib
import json
import pathlib

from generate_golly_vectors import generate_cases, payload_for, rle, seed_cells, shifted, GLIDER

RULES = ("B3/S23", "B36/S23", "B2/S", "B0/S", "B0/S8", "B03/S23", "B/S0")
BOUNDARIES = ("wrap", "fixed", "reflect")
CUSTOM = ["Custom Rules"]
LIFE = ["Conway's Game of Life", "Custom Rules"]
HIGHLIFE = ["High Life", "Custom Rules"]


def encode(data):
    return base64.b64encode(data).decode("ascii")


def finite_step(cells, width, height, rule, boundary):
    """Literal synchronous binary Moore rule, independent of TesseraGrid.

    Extend the grid by a one-cell halo, then sum each 3x3 window minus
    its center. Wrap repeats directional samples on tiny boards; fixed
    inserts zeros; reflect repeats the edge (including corner samples).
    """
    birth, survival = rule.split("/")
    b, s = set(map(int, birth[1:])), set(map(int, survival[1:]))
    rows = [list(cells[y*width:(y+1)*width]) for y in range(height)]
    if boundary == "wrap":
        padded = [[row[-1], *row, row[0]] for row in rows]
        padded = [padded[-1], *padded, padded[0]]
    elif boundary == "reflect":
        padded = [[row[0], *row, row[-1]] for row in rows]
        padded = [padded[0], *padded, padded[-1]]
    elif boundary == "fixed":
        padded = [[0, *row, 0] for row in rows]
        padded = [[0]*(width+2), *padded, [0]*(width+2)]
    else:
        raise ValueError(boundary)
    return bytes(
        int((sum(sum(row[x:x+3]) for row in padded[y:y+3]) - cells[y*width+x])
            in (s if cells[y*width+x] else b))
        for y in range(height) for x in range(width)
    )


def finite_case(name, rule, boundary, width, height, steps, points):
    initial = bytearray(width*height)
    for x, y, v in points:
        assert 0 <= x < width and 0 <= y < height and v == 1
        initial[y*width+x] = v
    frames = [encode(initial)]
    current = initial
    for _ in range(steps):
        current = finite_step(current, width, height, rule, boundary)
        frames.append(encode(current))
    return dict(name=name, rule=rule, boundary=boundary, width=width,
                height=height, steps=steps, modes=CUSTOM,
                initial_rle=rle(initial, rule, False, width, height), frames=frames)


def finite_cases():
    cases = []
    for rule in ("B0/S", "B0/S8", "B03/S23"):
        for boundary in BOUNDARIES:
            for label, w, h, points in (
                ("empty", 7, 4, []),
                ("corner", 4, 7, [(0, 0, 1)]),
                ("soup", 13, 9, seed_cells(1981, 2, 13, 9)),
                ("full", 5, 3, [(x, y, 1) for y in range(3) for x in range(5)]),
            ):
                cases.append(finite_case(f"{rule}_{boundary}_{label}", rule,
                                         boundary, w, h, 8, points))
        # Explorer is 48x48 and toroidal only. Include explicit full-size B0 seeds.
        cases.append(finite_case(f"{rule}_explorer_empty", rule, "wrap", 48, 48, 8, []))
        cases.append(finite_case(f"{rule}_explorer_soup", rule, "wrap", 48, 48, 8,
                                 seed_cells(2026, 2)))
    return cases


def exhaustive():
    groups = []
    for width in range(1, 4):
        for height in range(1, 4):
            size = width*height
            for rule in RULES:
                for boundary in BOUNDARIES:
                    # Every possible input, ordered by numeric bitmask (bit i
                    # is row-major cell i). Concatenate literal next states.
                    outputs = bytearray()
                    for mask in range(1 << size):
                        current = bytes((mask >> i) & 1 for i in range(size))
                        outputs.extend(finite_step(current, width, height, rule, boundary))
                    groups.append(dict(width=width, height=height, rule=rule,
                                       boundary=boundary, initial_states=1 << size,
                                       outputs=encode(outputs)))
    return groups


def golly_cases():
    return [
        ("life_rect_wrap", "B3/S23", "B3/S23", "QuickLife", "wrap", 24,
         shifted(GLIDER, 10, 6, 11, 7), LIFE, 11, 7),
        ("life_rect_fixed", "B3/S23", "B3/S23", "QuickLife", "fixed", 24,
         shifted(GLIDER, 6, 10, 7, 11), LIFE, 7, 11),
        ("life_odd_even", "B3/S23", "B3/S23", "QuickLife", "wrap", 12,
         seed_cells(15, 2, 31, 18), LIFE, 31, 18),
        ("life_even_odd", "B3/S23", "B3/S23", "QuickLife", "fixed", 12,
         seed_cells(15, 2, 18, 31), LIFE, 18, 31),
        ("highlife_wide", "B36/S23", "B36/S23", "QuickLife", "wrap", 16,
         seed_cells(1981, 2, 64, 24), HIGHLIFE, 64, 24),
        ("highlife_tall", "B36/S23", "B36/S23", "QuickLife", "fixed", 16,
         seed_cells(1981, 2, 24, 64), HIGHLIFE, 24, 64),
        ("seeds_rect", "B2/S", "B2/S", "QuickLife", "wrap", 16,
         seed_cells(1965, 2, 19, 13), CUSTOM, 19, 13),
        ("brain_rect", "B2/S/C3", "/2/3", "Generations", "wrap", 16,
         seed_cells(2026, 3, 13, 19), ["Brian's Brain"], 13, 19),
        ("generations_rect", "B3/S23/C8", "23/3/8", "Generations", "fixed", 16,
         seed_cells(35, 8, 13, 20), ["Generations"], 13, 20),
        ("life_parallel", "B3/S23", "B3/S23", "QuickLife", "wrap", 2,
         seed_cells(35, 2, 251, 201), LIFE, 251, 201),
    ]


def diagnostics(binary):
    # Raw QuickLife B0 representations are observations, not finite-board
    # expected states. Preserve both independently calculated trajectories.
    specs = []
    for rule in ("B0/S", "B0/S8"):
        for boundary in ("wrap", "fixed"):
            for label, points in (("empty", []), ("corner", [(0, 0, 1)])):
                specs.append((f"{rule}_{boundary}_{label}", rule, rule, "QuickLife",
                              boundary, 4, points, CUSTOM, 7, 4))
    raw = generate_cases(binary, specs)
    for case, spec in zip(raw, specs):
        name, rule, _, _, boundary, steps, points, _, w, h = spec
        literal = finite_case(name, rule, boundary, w, h, steps, points)
        case["literal_frames"] = literal["frames"]
        print(f"Diagnostic {name}: raw/literal populations "
              + str([(sum(base64.b64decode(a)), sum(base64.b64decode(b)))
                     for a,b in zip(case["frames"], literal["frames"])]))
    return raw



def transformed_b0_wrap(binary, cases):
    """Cross-check literal B0 toroidal trajectories in unmodified QuickLife.

    Transform physical p to encoded e = p XOR complement. A torus preserves
    all eight samples under complementation, so encoded neighbor count n
    corresponds to physical 8-n when complemented. Avoid raw B0 rules:
    the encoded background is dead and each encoded rule excludes B0.
    Fixed edges do not have this symmetry and are deliberately excluded.
    """
    observations = []
    digits = set(range(9))
    for case in cases:
        if case["boundary"] != "wrap":
            continue
        rule, width, height = case["rule"], case["width"], case["height"]
        b, s = (set(map(int, part[1:])) for part in rule.split("/"))
        constant = 8 in s
        physical = base64.b64decode(case["frames"][0])
        complement = constant
        encoded = bytes(v ^ complement for v in physical)
        trace = [encode(physical)]
        rules = []
        for gen in range(case["steps"]):
            next_complement = constant or (gen % 2 == 0)
            def output(own, n):
                real_own = own ^ complement
                real_n = 8-n if complement else n
                return int(real_n in (s if real_own else b)) ^ next_complement
            birth = "".join(str(n) for n in sorted(digits) if output(0, n))
            survival = "".join(str(n) for n in sorted(digits) if output(1, n))
            encoded_rule = f"B{birth}/S{survival}"
            assert "0" not in birth, (case["name"], gen, encoded_rule)
            points = [(i % width, i // width, 1) for i,v in enumerate(encoded) if v]
            spec = (f"{case['name']}_encoded_g{gen}", encoded_rule, encoded_rule,
                    "QuickLife", "wrap", 1, points, CUSTOM, width, height)
            observed = generate_cases(binary, [spec])[0]
            encoded = base64.b64decode(observed["frames"][1])
            physical = bytes(v ^ next_complement for v in encoded)
            expected = case["frames"][gen+1]
            assert encode(physical) == expected, (case["name"], gen+1, encoded_rule)
            trace.append(encode(physical))
            rules.append(encoded_rule)
            complement = next_complement
        observations.append(dict(name=case["name"], width=width, height=height,
                                 steps=case["steps"], encoded_rules=rules,
                                 initial_complement=constant,
                                 physical_frames_sha256=hashlib.sha256(
                                     b"".join(base64.b64decode(frame) for frame in trace)
                                 ).hexdigest()))
    return observations


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--bgolly", required=True, type=pathlib.Path)
    parser.add_argument("--output-dir", required=True, type=pathlib.Path)
    args = parser.parse_args()
    if not __debug__:
        raise RuntimeError("Run without Python -O: generator assertions are required")
    binary = args.bgolly.resolve()
    golly = generate_cases(binary, golly_cases())
    # Independent dense oracle also cross-checks every binary Golly frame.
    for case in golly:
        if "/C" in case["rule"]:
            continue
        current = base64.b64decode(case["frames"][0])
        for gen, frame in enumerate(case["frames"][1:], 1):
            current = finite_step(current, case["width"], case["height"],
                                  case["rule"], case["boundary"])
            assert current == base64.b64decode(frame), (case["name"], gen)
    literal_cases = finite_cases()
    payload = payload_for(binary, golly)
    payload["b0_transformed_wrap"] = transformed_b0_wrap(binary, literal_cases)
    payload["b0_diagnostics"] = diagnostics(binary)
    finite = dict(schema=1, oracle="literal finite Moore reference v1",
                  generator_sha256=hashlib.sha256(pathlib.Path(__file__).read_bytes()).hexdigest(),
                  cases=literal_cases, exhaustive=exhaustive())
    # Use distinct filenames, with output written only after all checks pass.
    for filename, data in (("golly-phase2-vectors.json", payload),
                           ("finite-phase2-vectors.json", finite)):
        path = args.output_dir / filename
        path.write_text(json.dumps(data, indent=2)+"\n")
        print(f"{path}: SHA256 {hashlib.sha256(path.read_bytes()).hexdigest()}", flush=True)


if __name__ == "__main__":
    main()
