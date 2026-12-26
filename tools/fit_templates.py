"""Offline least-squares fit of one symmetric B-DNA repeat to 1BNA (angstroms)."""
from collections import defaultdict
from itertools import combinations, product
from pathlib import Path
import numpy as np
from scipy.optimize import least_squares

structures = Path(__file__).resolve().parents[1] / "web/structures"
records = defaultdict(dict)
examples = {}
for line in (structures / "1BNA.pdb").read_text().splitlines():
    if not line.startswith("ATOM  "):
        continue
    name = line[12:16].strip()
    key = ("*" if "'" in name or name.startswith(("P", "OP")) else line[19], name)
    records[int(line[22:26])][key] = np.array(line[30:54].split(), float)
    examples.setdefault((line[19], name), line)

# Local y joins the two sugars. The two strands exchange by a half turn around x.
flip = np.diag([1, -1, -1])
twist = 2*np.pi/10.5
cosine, sine = np.cos(twist), np.sin(twist)
turn = np.array([[cosine,-sine,0],[sine,cosine,0],[0,0,1]])
rise = np.array([0,0,3.4])
sugar = ("*", "C1'")
samples = defaultdict(list)
distances = defaultdict(list)

def unit(vector):
    return vector / np.linalg.norm(vector)

def measure(left, right, relation):
    pairs = combinations(left, 2) if relation == "same" else product(left, right)
    for first, second in pairs:
        length = np.linalg.norm(left[first]-right[second])
        if relation == "same" or length < 4.1:
            distances[first,second,relation].append(length)

for number in range(2,12):
    left, right = records[number], records[25-number]
    origin = (left[sugar]+right[sugar])/2
    y_axis = unit(left[sugar]-right[sugar])
    x_axis = unit(np.cross(y_axis,[0,-0.3,-1]))
    frame = np.stack([x_axis,y_axis,np.cross(x_axis,y_axis)])
    for residue, transform, index in [(left, frame, number),(right,flip@frame,25-number)]:
        for key, point in residue.items():
            samples[key].append(transform@(point-origin))
        measure(residue,residue,"same")
        measure(residue,records[index+1],"next")
    measure(left,right,"opposite")
    measure(left,records[24-number],"diagonal")
    measure(left,records[26-number],"previous")

keys = list(samples)
initial = np.array([np.mean(samples[key],axis=0) for key in keys])
restraints = []
for (first,second,relation),values in distances.items():
    length = np.median(values)
    if relation == "same":
        weight = 80 if length<1.9 else 20 if length<2.8 else 3
    elif relation in ("diagonal","previous"):
        weight = 4
    elif relation == "next":
        weight = 100 if length<1.9 else 20 if length<2.8 else 0.45
    else:
        weight = 15 if length<3.2 else 1
    if relation == "opposite" and length < 3.2:
        length = np.clip(length,2.85,3.0)
        weight = 60
    restraints.append((keys.index(first),keys.index(second),relation,length,weight))

def residuals(flat):
    points = flat.reshape(-1,3)
    result = [(points-initial).ravel()]
    for relation,other in [("same",points),("next",points@turn.T+rise),("opposite",points@flip),("diagonal",points@flip@turn.T+rise),("previous",points@flip@turn-rise)]:
        rows = [(a,b,length,weight) for a,b,kind,length,weight in restraints if kind==relation]
        first,second,length,weight = map(np.asarray,zip(*rows))
        result.append((np.linalg.norm(points[first]-other[second],axis=1)-length)*weight)
    result.append(np.array([points[i,2]*5 for i,key in enumerate(keys) if key[0]!="*"]))
    return np.concatenate(result)

fit = least_squares(residuals,initial.ravel(),ftol=1e-8)
assert fit.success
positions = dict(zip(keys,fit.x.reshape(-1,3)))
output = []
for residue,base in enumerate("ACGT",1):
    for (symbol,name),line in examples.items():
        if symbol!=base:
            continue
        point = positions[("*",name) if ("*",name) in positions else (base,name)]
        coordinates = "".join(f"{value:8.3f}" for value in point)
        output.append(f"ATOM  {len(output)+1:5d}"+line[11:21]+f"A{residue:4d}    "+coordinates+"  1.00  0.00"+line[66:])
(structures/"nucleotide_templates.pdb").write_text("\n".join(output)+"\n",encoding="ascii",newline="\n")
print("O3'-P (angstroms)",np.linalg.norm(positions["*","O3'"]-turn@positions["*","P"]-rise))
print("P radius",np.linalg.norm(positions["*","P"][:2]))


