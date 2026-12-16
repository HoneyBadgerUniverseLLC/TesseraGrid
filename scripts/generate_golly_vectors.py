#!/usr/bin/env python3
"""Generate independent, exact cell-state reference vectors using bgolly."""
import argparse
import base64
import hashlib
import itertools
import json
import pathlib
import random
import re
import subprocess
import tempfile

N = 48

def seed_cells(seed, states):
    rng = random.Random(seed)
    return [(x,y,rng.randrange(1,states)) for y in range(N) for x in range(N)
            if rng.random() < .19]

GLIDER = [(1,0,1),(2,1,1),(0,2,1),(1,2,1),(2,2,1)]
def shifted(points, dx, dy):
    return [((x+dx)%N,(y+dy)%N,v) for x,y,v in points]

CASES = [
    ("life_block", "B3/S23", "B3/S23", "QuickLife", "wrap", 5,
     [(x,y,1) for x in (10,11) for y in (20,21)], ["Conway's Game of Life","Custom Rules"]),
    ("life_blinker", "B3/S23", "B3/S23", "QuickLife", "wrap", 8,
     [(x,24,1) for x in (22,23,24)], ["Conway's Game of Life","Custom Rules"]),
    ("life_edge_glider", "B3/S23", "B3/S23", "QuickLife", "wrap", 16,
     shifted(GLIDER,46,46), ["Conway's Game of Life","Custom Rules"]),
    ("life_collision", "B3/S23", "B3/S23", "QuickLife", "wrap", 24,
     shifted(GLIDER,17,17)+[(28,27,1),(29,27,1),(30,27,1),(28,28,1),(29,29,1)], ["Conway's Game of Life","Custom Rules"]),
    ("highlife_soup", "B36/S23", "B36/S23", "QuickLife", "wrap", 15,
     seed_cells(1981,2), ["High Life","Custom Rules"]),
    ("seeds_soup", "B2/S", "B2/S", "QuickLife", "wrap", 12,
     seed_cells(1965,2), ["Custom Rules"]),
    ("brain_mixed", "B2/S/C3", "/2/3", "Generations", "wrap", 15,
     seed_cells(2026,3), ["Brian's Brain"]),
    ("generations_eight", "B3/S23/C8", "23/3/8", "Generations", "wrap", 16,
     seed_cells(35,8), ["Generations"]),
    ("life_fixed_edges", "B3/S23", "B3/S23", "QuickLife", "fixed", 12,
     shifted(GLIDER,46,46), ["Conway's Game of Life","Custom Rules"]),
    ("life_fixed_soup", "B3/S23", "B3/S23", "QuickLife", "fixed", 12,
     seed_cells(3090,2), ["Conway's Game of Life","Custom Rules"]),
]

def rle(initial, rule, multi):
    chars = ".ABCDEFG" if multi else "bo"
    rows = []
    for y in range(N):
        row = initial[y*N:(y+1)*N]
        rows.append("".join((str(len(run)) if len(run)>1 else "")+chars[v]
                            for v,g in itertools.groupby(row)
                            for run in [list(g)]))
    return f"x = {N}, y = {N}, rule = {rule}\n" + "$\n".join(rows) + "!\n"

def main():
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument("--bgolly",required=True,type=pathlib.Path)
    p.add_argument("--output",required=True,type=pathlib.Path)
    a=p.parse_args()
    binary=a.bgolly.resolve()
    records=[]
    coords=[(x-N//2,y-N//2) for y in range(N) for x in range(N)]
    queries="".join(f"get {x} {y}\n" for x,y in coords)
    for name, rule, grule, algo, boundary, steps, points, modes in CASES:
        initial=bytearray(N*N)
        for x,y,v in points:
            initial[y*N+x]=v
        multi=algo=="Generations"
        with tempfile.TemporaryDirectory() as td:
            pattern=pathlib.Path(td)/"initial.rle"
            top="T" if boundary=="wrap" else "P"
            pattern.write_text(f"#CXRLE Pos={-N//2},{-N//2}\n"+
                               rle(initial,f"{grule}:{top}{N},{N}",multi))
            commands="show\n"+queries+("step 1\n"+queries)*steps
            result=subprocess.run([str(binary),"-a",algo,"--exec","-",str(pattern)],
                                  input=commands,text=True,capture_output=True,
                                  check=True,timeout=120)
            if result.stderr.strip():
                raise RuntimeError(result.stderr)
            lines=[(int(x),int(y),int(v)) for x,y,v in re.findall(
                r"At (-?\d+),(-?\d+) -> (\d+)",result.stdout)]
            populations=[(int(g),int(p)) for g,p in re.findall(
                r"bgolly> (\d+): (\d+)",result.stdout)]
            assert len(lines)==(steps+1)*N*N, (name,len(lines))
            assert [g for g,_ in populations]==list(range(steps+1)), (name,populations)
            frames=[]
            for g in range(steps+1):
                cells=lines[g*N*N:(g+1)*N*N]
                assert [(x,y) for x,y,_ in cells]==coords,(name,g,"coordinates")
                raw=bytes(v for _,_,v in cells)
                assert sum(v!=0 for v in raw)==populations[g][1],(name,g,"population")
                if g==0:
                    assert raw==initial,(name,"initial placement")
                frames.append(base64.b64encode(raw).decode("ascii"))
            records.append(dict(name=name,rule=rule,golly_rule=grule,algorithm=algo,
                boundary=boundary,width=N,height=N,modes=modes,steps=steps,
                initial_rle=rle(initial,rule,multi),frames=frames))
            print(f"{name}: {steps+1} full-grid frames",flush=True)
    version=subprocess.run([str(binary),"--help"],capture_output=True,text=True)
    version_line=next(line for line in (version.stdout+version.stderr).splitlines()
                      if "This is bgolly" in line)
    payload=dict(schema=1, oracle=version_line, oracle_sha256=hashlib.sha256(binary.read_bytes()).hexdigest(),
                 cases=records)
    a.output.write_text(json.dumps(payload, indent=2)+"\n")
    print(f"TOTAL: {sum(len(c['frames']) for c in records)} frames, {sum(len(c['frames'])*N*N for c in records)} reference cells")
if __name__=="__main__":
    main()
