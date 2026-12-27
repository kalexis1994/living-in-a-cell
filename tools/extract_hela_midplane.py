"""Rebuild the HeLa height samples from the pinned OpenOrganelle Zarr chunks.

Preparation only. Requires numpy and zstandard. The asset is embedded by Rust.
"""
from concurrent.futures import ThreadPoolExecutor
from hashlib import sha256
from pathlib import Path
from urllib.request import urlopen
import argparse
import json

import numpy as np
import zstandard

ROOT = Path(__file__).resolve().parents[1]
SOURCE = "https://janelia-cosem-datasets.s3.amazonaws.com/jrc_hela-2/jrc_hela-2.zarr/recon-1/"
MASK = "labels/groundtruth/crop1/"
ASSET = ROOT / "web/structures/hela_crop1_midplane.bin"
MANIFEST = ROOT / "docs/hela_crop1_sources.json"


def extract(cache):
    manifest = json.loads(MANIFEST.read_text())
    origin = np.array(manifest["origin_zyx"]) + 64
    spacing = np.array(manifest["spacing_nm_zyx"], dtype=np.float64)
    translation = np.array(manifest["translation_nm_zyx"], dtype=np.float64)
    first_center = translation + spacing * origin
    if not np.allclose(first_center, [3299.89, 1283., 26631.], atol=0.001, rtol=0):
        raise ValueError("Incorrect core registration")
    recovered = (first_center - translation) / spacing
    if np.max(np.abs(recovered - origin) * spacing) > 0.001:
        raise ValueError("Source coordinate round trip failed")
    masks = {name: np.zeros((192, 192, 192), dtype=np.uint8) for name in ("pm", "ecs", "cyto")}

    def fetch(item):
        key, digest = item
        path = cache / ("jrc_hela-2_jrc_hela-2.zarr_recon-1_" + key.replace("/", "_"))
        if path.exists():
            data = path.read_bytes()
        else:
            with urlopen(SOURCE + key, timeout=45) as response:
                data = response.read()
        if sha256(data).hexdigest() != digest:
            raise ValueError(f"Source changed: {key}")
        if not path.exists():
            path.write_bytes(data)
        if key.startswith(MASK):
            name, _, z, y, x = key[len(MASK):].split("/")
            origin = np.array([int(z), int(y)-2, int(x)-5])*64
            target = tuple(slice(start, start+64) for start in origin)
            raw = zstandard.ZstdDecompressor().decompress(data, max_output_size=64**3)
            masks[name][target] = np.frombuffer(raw, dtype=np.uint8).reshape((64,)*3)

    with ThreadPoolExecutor(6) as pool:
        list(pool.map(fetch, manifest["sha256"].items()))
    pm, ecs, cyto = (masks[key] for key in ("pm", "ecs", "cyto"))
    core = np.s_[64:128, 64:128, 64:128]
    if [int(a[core].sum()) for a in (pm, ecs, cyto)] != [42280, 34696, 185168]:
        raise ValueError("Unexpected annotation counts in block 1/3/6")
    if not np.all((pm[core]+ecs[core]+cyto[core]) == 1):
        raise ValueError("Overlapping or missing core labels")
    # Sparse Zarr fill is zero. Require a contiguous band and explicit side
    # labels even in the halo. Never infer the side from a missing object.
    first = pm.argmax(axis=1)
    stop = pm.shape[1] - pm[:, ::-1, :].argmax(axis=1)
    z, x = np.indices(first.shape)
    if not np.all((first > 0) & (stop < 192) & (pm.sum(1) == stop-first)):
        raise ValueError("Surface is missing, folded or clipped")
    if not np.all((ecs[z, first-1, x] == 1) & (cyto[z, stop, x] == 1)):
        raise ValueError("Unresolved surface orientation")
    # Two nm per Y sample makes the midpoint an integer number of nm.
    height = first + stop - 1
    if height.max() > 255:
        raise ValueError("Midplane exceeds u8 range")
    data = height.astype("u1").tobytes()
    if sha256(data).hexdigest() != manifest["midplane_sha256"]:
        raise ValueError("Unexpected midplane digest")
    ASSET.write_bytes(data)
    print(f"Verified {len(manifest['sha256'])} sources and {len(data)} height samples")


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("cache", type=Path)
    args = parser.parse_args()
    args.cache.mkdir(exist_ok=True, parents=True)
    extract(args.cache)
