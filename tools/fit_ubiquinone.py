"""Place the bovine 7QSK U10 reference in 5XTD coordinates for illustration."""
from pathlib import Path
import gzip
from urllib.request import urlopen
import numpy as np

ROOT = Path(__file__).resolve().parents[1]
STRUCTURES = ROOT / "web/structures"


def coordinates(path):
    if not path.exists():
        path.parent.mkdir(exist_ok=True)
        path.write_bytes(urlopen("https://files.rcsb.org/download/" + path.name).read())
    with gzip.open(path, "rt") as source:
        return [line.split() for line in source if line.startswith("HETATM ")]


def centers(atoms, labels):
    return np.array([np.array([a[10:13] for a in atoms if a[6] == label], float).mean(0)
                     for label in labels.split()])


def prepare():
    human = coordinates(STRUCTURES / "5XTD.cif.gz")
    bovine = coordinates(ROOT / "target/7QSK.cif.gz")
    target = centers(human, "UA TA DB CB BB VA WA YA EB")
    source = centers(bovine, "BB CB FB EB DB LB KB XA AB")
    u, _, vt = np.linalg.svd((source-source.mean(0)).T @ (target-target.mean(0)))
    rotation = u @ vt
    assert np.linalg.det(rotation) > 0
    shift = target.mean(0) - source.mean(0) @ rotation
    errors = np.linalg.norm(source @ rotation + shift - target, axis=1)
    print("Center errors in angstroms", errors)
    assert errors.max() < 3
    rows = []
    for atom in bovine:
        if atom[5] == "U10" and atom[6] == "ZA":
            point = np.array(atom[10:13], float) @ rotation + shift
            rows.append(" ".join(atom[1:4] + [f"{v:.4f}" for v in point]))
    assert len(rows) == 63
    (ROOT / "src/ubiquinone_7qsk.txt").write_text("\n".join(rows)+"\n",encoding="ascii")


if __name__ == "__main__":
    prepare()
