"""Builds the mod and makes sure the code in it is this folder's.

`cargo horizon-mod build` can pack an old mod.wasm without a word."""

import subprocess
import sys
import zipfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
PACKED = ROOT / "target/horizon-mod/motorworks.hmod"


def main():
    if subprocess.run(["cargo", "horizon-mod", "build", "--wasm"], cwd=ROOT).returncode:
        sys.exit("The build failed.")
    wasm = zipfile.ZipFile(PACKED).read("mod.wasm")
    newest = max(p.stat().st_mtime for p in (ROOT / "src").rglob("*") if p.is_file())
    if (ROOT / "mod.wasm").stat().st_mtime < newest or wasm != (ROOT / "mod.wasm").read_bytes():
        sys.exit("The mod holds old code.")
    if any(p.read_bytes() not in wasm for p in (ROOT / "src/meshes").glob("*.bin")):
        sys.exit("The mod holds an old car.")
    print(f"{PACKED}: its code and its cars are new.")


if __name__ == "__main__":
    main()
