"""Run Cargo in this checkout with MSL 3.1 on older Intel Macs running macOS 15.

    python3 tools/metal31.py run -p zest-gallery --locked

Only this invocation uses the local wgpu-hal copy. Cargo's registry sources,
the workspace manifest and the lockfile stay unchanged.
"""
import json
import os
import platform
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path


def metal_override():
    metadata = json.loads(subprocess.check_output([
        "cargo", "metadata", "--locked", "--format-version", "1",
        "--filter-platform", "x86_64-apple-darwin",
    ]))
    packages = [p for p in metadata["packages"] if p["name"] == "wgpu-hal"]
    if len(packages) != 1 or packages[0]["version"] != "30.0.1":
        sys.exit("This workaround only supports wgpu-hal 30.0.1.")

    source = Path(packages[0]["manifest_path"]).parent
    adapter = Path("src/metal/adapter.rs")
    original = (source / adapter).read_text()
    # Limit only the macOS 15 branch. Keep the iOS and newer macOS targets intact.
    branch = "available!(macos = 15.0, ios = 18.0, tvos = 18.0, visionos = 2.0)"
    if original.count(branch) != 1:
        sys.exit("Unexpected wgpu-hal Metal version selection.")
    intel_mac = 'cfg!(all(target_os = "macos", target_arch = "x86_64"))'
    patched = original.replace(branch, f"!{intel_mac} && {branch}")
    target = Path(metadata["target_directory"])
    local = target / "metal31" / "wgpu-hal-30.0.1"
    if not local.exists():
        local.parent.mkdir(parents=True, exist_ok=True)
        with tempfile.TemporaryDirectory(dir=local.parent) as tmp:
            copy = Path(tmp) / "wgpu-hal"
            shutil.copytree(source, copy)
            (copy / adapter).write_text(patched)
            copy.rename(local)
    if (local / adapter).read_text() != patched:
        sys.exit(f"Unexpected local Metal override. Remove {local} and retry.")
    return local


if __name__ == "__main__":
    if not sys.argv[1:]:
        sys.exit("Usage: python3 tools/metal31.py run -p zest-gallery --locked")
    if platform.system() != "Darwin" or platform.machine() != "x86_64":
        sys.exit("This workaround is for Intel Macs only.")
    os.chdir(Path(__file__).resolve().parents[1])
    config = "paths = " + json.dumps([str(metal_override())], ensure_ascii=False)
    print("Using a local wgpu-hal override for Metal 3.1 on Intel macOS 15.", file=sys.stderr)
    os.execvp("cargo", ["cargo", "--config", config, *sys.argv[1:]])
