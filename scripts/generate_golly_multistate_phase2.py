#!/usr/bin/env python3
"""Independent finite multistate reference; no TesseraGrid imports."""
import argparse
import base64
import hashlib
import json
from pathlib import Path

RULES = (("B2/S/C3", "Brian's Brain", 3, (2,), ()),
         ("B3/S23/C8", "Generations", 8, (3,), (2, 3)))
BOUNDARIES = ("wrap", "fixed", "reflect")


def step(cells, width, height, states, birth, survival, boundary):
    def at(x, y):
        if boundary == "fixed" and not (0 <= x < width and 0 <= y < height):
            return 0
        if boundary == "wrap":
            x, y = x % width, y % height
        elif boundary == "reflect":
            x, y = min(max(x, 0), width - 1), min(max(y, 0), height - 1)
        return cells[y * width + x]

    result = []
    for y in range(height):
        for x in range(width):
            neighbors = sum(at(x + dx, y + dy) == 1
                            for dx in (-1, 0, 1) for dy in (-1, 0, 1)
                            if (dx, dy) != (0, 0))
            current = at(x, y)
            if current == 0:
                result.append(int(neighbors in birth))
            elif current == 1:
                result.append(1 if neighbors in survival else 2)
            else:
                result.append((current + 1) % states)
    return bytes(result)


def digits(index, states, length):
    return bytes((index // states ** i) % states for i in range(length))


def generate():
    groups = []
    for w in (1, 2):
        for h in (1, 2):
            for rule, mode, states, birth, survival in RULES:
                for boundary in BOUNDARIES:
                    inputs = states ** (w * h)
                    output = b"".join(step(digits(i, states, w * h), w, h,
                                           states, birth, survival, boundary)
                                      for i in range(inputs))
                    groups.append(dict(width=w, height=h, rule=rule, mode=mode,
                                       states=states, boundary=boundary,
                                       initial_states=inputs,
                                       outputs=base64.b64encode(output).decode("ascii")))
    return dict(schema=1, oracle="literal finite multistate Moore reference v1",
                exhaustive=groups)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--output", required=True, type=Path)
    args = parser.parse_args()
    if not __debug__:
        raise RuntimeError("run without optimization")
    assert step(b"\x01", 1, 1, 3, (2,), (), "wrap") == b"\x02"
    assert step(b"\x02", 1, 1, 3, (2,), (), "reflect") == b"\x00"
    assert step(b"\x07", 1, 1, 8, (3,), (2, 3), "fixed") == b"\x00"
    assert step(b"\x02", 1, 1, 8, (3,), (2, 3), "wrap") == b"\x03"
    payload = (json.dumps(generate(), indent=2) + "\n").encode()
    args.output.write_bytes(payload)
    print(hashlib.sha256(payload).hexdigest(), args.output)


if __name__ == "__main__":
    main()
