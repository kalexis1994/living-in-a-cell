"""Fit B-DNA terminal frames and missing 5-prime phosphates to 1KX5 in nm.

Run from the repository root with NumPy. Output is consumed as constants by
linker_path.rs. The fit preserves the original PDB coordinates.
"""
from pathlib import Path
import numpy as np

def read_atoms(name):
    return {(line[21], int(line[22:26]), line[12:16].strip()):
            np.array([float(line[i:i+8])*0.1 for i in (30,38,46)])
            for line in Path("web/structures", name+".pdb").read_text().splitlines()
            if line.startswith("ATOM  ")}

reference = read_atoms("1KX5")
template = read_atoms("nucleotide_templates")
center = np.mean([v for k,v in reference.items() if k[0] in "IJ"], axis=0)

def position(name, side):
    return template["A",1,name]*[1,side,side]

def rotation(vector):
    angle = np.linalg.norm(vector)
    if angle < 1e-10:
        return np.eye(3)
    cross = np.cross(vector/angle, np.eye(3)).T
    return np.eye(3)+np.sin(angle)*cross+(1-np.cos(angle))*cross@cross

def fit(sign):
    local, target = [], []
    for chain, side in [("I",1), ("J",-1)]:
        for name in ("C1'","O3'","C3'","O5'","C4'","C5'","C2'","O4'"):
            local.append(position(name,side))
            target.append(reference[chain,sign*side*73,name]-center)
    local, target = np.array(local), np.array(target)
    left, _, right = np.linalg.svd((local-local.mean(0)).T@(target-target.mean(0)))
    frame = (left@right).T
    origin = target.mean(0)-frame@local.mean(0)
    twist = rotation(np.array([0.,0.,sign*2*np.pi/10.5]))
    step = np.array([0.,0.,0.34*sign])
    next_p = twist@position("P",sign)+step
    next_o = twist@position("O3'",-sign)+step
    terminal_o3 = target[1 if sign==1 else 9]
    terminal_o5 = target[11 if sign==1 else 3]
    cap = position("P",-sign)
    # Fit the sugar landmarks while closing three illustrative P-O distances.
    def residual(parameters):
        basis = rotation(parameters[:3])@frame
        shift = parameters[3:6]+origin
        phosphate = cap+parameters[6:]
        gaps = np.array([np.linalg.norm(basis@next_p+shift-terminal_o3),
                         np.linalg.norm(basis@phosphate+shift-terminal_o5),
                         np.linalg.norm(phosphate-next_o)])
        return np.r_[(local@basis.T+shift-target).flatten(),parameters[6:]*2,(gaps-.16)*100]
    params = np.zeros(9)
    for _ in range(80):
        error = residual(params)
        jacobian = np.array([(residual(params+v*1e-6)-error)*1e6 for v in np.eye(9)]).T
        params -= 0.35*np.linalg.lstsq(jacobian,error,rcond=None)[0]
    print("exit" if sign==1 else "entry", "center",origin+params[3:6])
    print("axes", (rotation(params[:3])@frame).T, "cap offset",params[6:])
    print("P-O distances",residual(params)[-3:]/100+.16)

if __name__=="__main__":
    fit(1)
    fit(-1)
