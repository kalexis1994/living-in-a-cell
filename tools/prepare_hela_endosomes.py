"""Prepare a registered HeLa subvolume for the endosome packing experiment."""
import argparse
import gzip
import hashlib
import json
import struct
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
from urllib.request import urlopen

import numpy as np
from scipy import ndimage
from skimage.measure import marching_cubes

ROOT = Path(__file__).resolve().parents[1]
BASE = "https://janelia-cosem-datasets.s3.amazonaws.com/jrc_hela-2/jrc_hela-2.n5/labels/"
MANIFEST = ROOT / "docs/hela_endosome_sources.json"
OUTPUT = ROOT / "web/structures"
PITCH = np.array([20.96, 16., 16.])  # ZYX
SIZE = PITCH * [256, 128, 256]
RADIUS = 80
STRIDE = 4


def local(points):
    return (points - SIZE/2)[..., [2, 0, 1]] * [1, 1, -1]


def prepare(cache):
    cache.mkdir(exist_ok=True, parents=True)
    sources = {}
    pinned = json.loads(MANIFEST.read_text()) if MANIFEST.exists() else None

    def read(key):
        path = cache / key.replace("/", "_")
        if not path.exists():
            with urlopen(BASE+key, timeout=45) as response:
                path.write_bytes(response.read())
        raw = path.read_bytes()
        digest = hashlib.sha256(raw).hexdigest()
        if pinned and pinned["sha256"][key] != digest:
            raise ValueError(key)
        sources[key] = digest
        return raw

    def mask(label, level):
        prefix = f"{label}_seg/s{level}/"
        meta = json.loads(read(prefix+"attributes.json"))
        factor = 2 if level == 1 else 1
        pitch = PITCH / factor
        side = 128 * factor
        transform = meta["transform"]
        if (not np.allclose(transform["scale"], pitch) or
                not np.allclose(transform["translate"], (pitch-PITCH/4)/2) or
                transform["axes"] != list("zyx") or transform["units"] != ["nm"]*3 or
                meta["blockSize"] != [side]*3 or meta["compression"]["type"] != "gzip" or
                meta["dataType"] != ("uint16" if label == "endo" else "uint8")):
            raise ValueError(prefix+"attributes.json")

        def chunk(x, z):
            raw = read(prefix+f"{x}/0/{z}")
            if struct.unpack(">HHIII", raw[:16]) != (0, 3, side, side, side):
                raise ValueError(prefix+"block shape")
            dtype = ">u2" if label == "endo" else "u1"
            return np.frombuffer(gzip.decompress(raw[16:]), dtype).reshape((side,)*3)
        return np.concatenate([np.concatenate([chunk(x,z) for x in (12,13)], axis=2)
                               for z in (6,7)], axis=0)

    with ThreadPoolExecutor(4) as pool:
        nucleus, pm, ecs, ids = pool.map(lambda t: mask(*t),
                                        [("nucleus",2), ("pm",2), ("ecs",2), ("endo",1)])
    if np.any(nucleus & ecs) or not np.all(ecs[:,0,:]) or not np.any(pm):
        raise ValueError("Compartment registration failed")
    # Treat all voxels outside the crop as unavailable. Subtract a half diagonal
    # for voxel extent and reserve extra room for rounding and the bilayer.
    dn = ndimage.distance_transform_edt(nucleus == 0, sampling=PITCH).astype("f4")
    wall = ndimage.distance_transform_edt((ecs | pm) == 0, sampling=PITCH).astype("f4")
    clearance = np.minimum(dn, wall)
    # One more half-diagonal allows for rounding a measured centroid to a voxel.
    guard = RADIUS + 37
    allowed = clearance >= guard
    points = np.argwhere(allowed[2::STRIDE,2::STRIDE,2::STRIDE])*STRIDE+2
    centers = (points+.5)*PITCH
    keep = np.min(np.minimum(centers, SIZE-centers),axis=1) >= RADIUS+10
    candidates = np.column_stack((local(centers[keep]),dn[tuple(points[keep].T)]))
    # Merge IDs across internal block boundaries before testing edge censoring.
    censored = set(np.unique(np.concatenate([np.take(ids,[0,-1],axis=i).ravel() for i in range(3)])))
    records = []
    complete = 0
    for identity, bounds in enumerate(ndimage.find_objects(ids), start=1):
        if bounds is None or identity in censored:
            continue
        label = ids[bounds] == identity
        if ndimage.label(label,structure=np.ones((3,3,3)))[1] != 1:
            continue
        complete += 1
        center = (np.argwhere(label).mean(0)+[s.start for s in bounds]+np.full(3,.5))*PITCH/2
        voxel = tuple((center/PITCH).astype(int))
        if clearance[voxel] < guard or np.min(np.minimum(center,SIZE-center)) < RADIUS+10:
            continue
        radius = (label.sum()*np.prod(PITCH/2)*3/(4*np.pi))**(1/3)
        records.append([*local(center),dn[voxel],identity,radius])
    observed = np.array(records)
    if min((observed[:,0]<0).sum(),(observed[:,0]>=0).sum())<15:
        raise ValueError("Insufficient complete instances")
    assets = {}
    def save(name, data):
        raw = data.tobytes()
        assets[name] = hashlib.sha256(raw).hexdigest()
        if pinned and pinned["derived"][name] != assets[name]:
            raise ValueError(name)
        (OUTPUT/name).write_bytes(raw)

    save("hela_candidates.bin",np.rint(candidates).astype("<i2"))
    save("hela_centroids.bin",observed.astype("<f4"))
    # Open surfaces. Never cap the crop faces or invent an enclosing sphere.
    for name,region in [("nucleus",nucleus),("boundary",ecs)]:
        field = ndimage.gaussian_filter(region.astype("f4"),32/PITCH)
        vertices,faces,_,_ = marching_cubes(field,.5,step_size=4,allow_degenerate=False)
        triangles = local((vertices+.5)*PITCH)[faces]
        save(f"hela_{name}.bin",np.rint(triangles).astype("<i2"))
    result = dict(source=BASE,credit="OpenOrganelle, Janelia Research Campus, jrc_hela-2",
                  license="https://creativecommons.org/licenses/by/4.0/",
                  modifications="Filtered centers, distance samples and smoothed open meshes",
                  origin_nm_zyx=(np.array([6,0,12])*128*PITCH-PITCH/8).tolist(),
                  size_nm_zyx=SIZE.tolist(),complete=complete,eligible=len(records),
                  candidates=len(candidates),sha256=sources,derived=assets)
    if pinned and pinned["derived"] != assets:
        raise ValueError("Derived assets differ from reference")
    MANIFEST.write_text(json.dumps(result,indent=2,sort_keys=True)+"\n")
    print(complete,len(records),len(candidates),np.percentile(observed[:,5],[25,50,75]))
    print('validation',sum(observed[:,0]>=0),sum(candidates[:,0]>=0),candidates[:,3].max())


if __name__=="__main__":
    parser=argparse.ArgumentParser()
    parser.add_argument("cache",type=Path)
    prepare(parser.parse_args().cache)
