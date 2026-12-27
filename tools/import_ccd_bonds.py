"""Extract named heavy-atom edges from the RCSB PDB CCD component files."""

from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
from urllib.request import urlopen

COMPONENTS = """
ALA ARG ASN ASP CYS GLN GLU GLY HIS ILE LEU LYS MET PHE PRO SER THR TRP TYR VAL
DA DC DG DT CLR PCF
""".split()


def component_bonds(component):
    url = f"https://files.rcsb.org/ligands/download/{component}.cif"
    with urlopen(url, timeout=30) as response:
        lines = iter(response.read().decode().splitlines())
    # This subset uses one row per line and simple or double-quoted atom IDs.
    # Reject changed layouts rather than silently importing shifted columns.
    columns = []
    for line in lines:
        if line.startswith("_chem_comp_bond."):
            columns.append(line.strip().split(".")[1])
        elif columns:
            break
    if not columns:
        raise ValueError(f"Missing bond loop for {component}")
    edges = []
    while not line.startswith("#"):
        row = dict(zip(columns, line.split(), strict=True))
        first, second = (row[key].strip('"') for key in ("atom_id_1", "atom_id_2"))
        order = row["value_order"]
        aromatic = row["pdbx_aromatic_flag"]
        if (row["comp_id"] != component or order not in ("SING", "DOUB", "TRIP")
                or aromatic not in ("Y", "N")):
            raise ValueError(f"Unexpected bond in {component}: {row}")
        if not first.startswith("H") and not second.startswith("H"):
            edges.append(f"{component} {first} {second} {order} {aromatic}")
        line = next(lines)
    if not edges:
        raise ValueError(f"No heavy bonds for {component}")
    return edges


if __name__ == "__main__":
    with ThreadPoolExecutor(max_workers=4) as pool:
        rows = [row for edges in pool.map(component_bonds, COMPONENTS) for row in edges]
    output = Path(__file__).resolve().parents[1] / "src" / "ccd_bonds.txt"
    output.write_text("\n".join(rows) + "\n", encoding="ascii")
