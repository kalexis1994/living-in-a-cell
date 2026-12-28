"""Stage the static site and remove serial shader fetches from the first frame."""

import json
import re
import shutil
from pathlib import Path


ROOT = Path(__file__).resolve().parents[1]
WEB = ROOT / "web"
SITE = ROOT / "target" / "pages"


def startup_modules():
    """Follow static local imports only. Leave optional inspectors on demand."""
    pending = [WEB / "world.js"]
    visited = set()
    while pending:
        module = pending.pop()
        if module in visited:
            continue
        visited.add(module)
        source = module.read_text(encoding="utf-8")
        for path in re.findall(r"""^import\s+.*?from\s+["'](\./[^"']+\.js)["']""", source, re.M):
            pending.append((module.parent / path).resolve())
    return sorted(module.relative_to(WEB).as_posix() for module in visited)


def prepare_pages():
    sources = {
        path.relative_to(WEB).as_posix(): path.read_text(encoding="utf-8")
        for path in sorted((WEB / "shaders").iterdir())
        if path.suffix in {".glsl", ".vert", ".frag"}
    }
    resources = [
        f'<link rel="modulepreload" href="{path}">' for path in startup_modules()
    ]
    payload = json.dumps(sources, separators=(",", ":")).replace("<", r"\u003c")
    resources.append(f'<script type="application/json" id="shaderSources">{payload}</script>')
    marker = "<!-- Pages startup resources -->"
    html = (WEB / "index.html").read_text(encoding="utf-8")
    if html.count(marker) != 1:
        raise ValueError("Expected a single startup marker in index.html")
    shutil.copytree(WEB, SITE, dirs_exist_ok=True)
    (SITE / "index.html").write_text(html.replace(marker, "\n".join(resources)), encoding="utf-8")


if __name__ == "__main__":
    prepare_pages()
