"""Export a commit as a standalone zest-ui and zest-ui-derive workspace.

Run from the Zest checkout with Python 3.11+, Git, Cargo and rustfmt.
    python tools/prepare_release.py /tmp/zest-export --rev HEAD

The output directory must be new. Nothing is uploaded by this script.
"""
import argparse
import io
import json
import os
import posixpath
import re
import subprocess
import tempfile
import tomllib
import zipfile
from pathlib import Path
from urllib.parse import urlsplit, urlunsplit

REPO = "https://github.com/vasyacullin/zest"
PACKAGE = "zest-ui"
COMPONENTS = ("core", "paint", "text", "layout", "widgets", "extras",
              "gpu", "platform", "immediate", "web")
# The Android host exchanges JSON with ZestActivity. Building desktop widgets
# for Android alone should not compile the bridge or require its dependencies.
HOST = 'any(not(target_os = "android"), feature = "android")'
PLATFORM = f'all({HOST}, any(feature = "desktop", feature = "android", feature = "ios"))'
NATIVE = [
    "dep:winit", "dep:arboard", "dep:sysinfo", "dep:windows", "dep:objc2-app-kit",
    "dep:objc2", "dep:objc2-foundation", "dep:objc2-ui-kit",
]
FEATURES = {
    "default": [],
    "gpu": ["dep:wgpu", "dep:pollster", "dep:raw-window-handle"],
    "shaders": ["gpu", "widgets", "dep:naga", "dep:wesl"],
    "text": ["dep:unicode-segmentation"],
    "text-raster": ["text", "dep:parley", "dep:swash"],
    "layout": ["dep:taffy"],
    "layout-text": ["layout", "text-raster"],
    "paths": ["dep:lyon_tessellation"],
    "widgets": ["layout-text", "dep:rustc_lexer", "dep:zest-derive"],
    "theme-files": ["widgets", "dep:serde", "dep:serde_json", "dep:tempfile"],
    "images": ["widgets", "dep:image", "dep:resvg"],
    "extras": ["widgets", "dep:serde", "dep:serde_json", "dep:chrono"],
    "dialogs": ["extras", "dep:rfd"],
    "desktop": ["widgets", "gpu", *NATIVE],
    "shell": ["desktop", "dep:tray-icon", "dep:notify-rust"],
    "android": ["widgets", "gpu", *NATIVE, "dep:jni", "dep:serde", "dep:serde_json"],
    "ios": ["widgets", "gpu", *NATIVE],
    "accessibility": ["desktop", "dep:accesskit", "dep:accesskit_winit"],
    "immediate": [
        "gpu", "text", "paths", "dep:winit", "dep:bitflags", "dep:ab_glyph",
        "dep:log", "dep:web-time", "dep:arabic", "dep:unicode-bidi",
    ],
    "web": ["dep:wasm-bindgen", "dep:web-sys"],
}


def git(*args):
    return subprocess.check_output(["git", *args])


def write(path, text):
    path.parent.mkdir(exist_ok=True, parents=True)
    path.write_text(text.rstrip() + "\n", encoding="utf-8", newline="\n")


def toml(value):
    if isinstance(value, dict):
        return "{ " + ", ".join(f"{k} = {toml(v)}" for k, v in value.items()) + " }"
    return json.dumps(value, ensure_ascii=False)


def manifest(root, members):
    shared = root["workspace"]["dependencies"]
    package = root["workspace"]["package"]
    if set(root["features"]) != FEATURES.keys() - {"web", "immediate"}:
        raise ValueError("Review the new Zest features before exporting")
    lines = [
        "[workspace]", 'members = ["derive"]', 'resolver = "3"', "",
        "[package]",
        f'name = "{PACKAGE}"',
        f'version = "{package["version"]}"',
        f'edition = "{package["edition"]}"',
        f'rust-version = "{package["rust-version"]}"',
        'license = "Apache-2.0 AND OFL-1.1"',
        f'description = {toml(root["package"]["description"])}',
        f'repository = "{REPO}"',
        'readme = "README.md"',
        'keywords = ["gui", "wgpu", "widgets", "graphics", "ui"]',
        'categories = ["gui", "graphics"]',
        'publish = ["crates-io"]',
        'include = ["Cargo.toml", "Cargo.lock", "README.md", "LICENSE",',
        '           "src/**", "assets/fonts/**", "docs/*.md", "tests/**", "benches/**", "web/**", "android/**"]',
        "", "[lib]", 'name = "zest"',
        "", "[package.metadata.docs.rs]", "all-features = true",
        "", "[lints.rust]", 'unsafe_code = "forbid"',
        "", "[features]",
        *(f"{k} = {toml(v)}" for k, v in FEATURES.items()),
    ]
    tables = {
        "dependencies": {
            "zest-derive": {
                "package": "zest-ui-derive",
                "path": "derive",
                "version": "=" + package["version"],
                "optional": True,
            },
        }
    }

    def add(section, entries):
        for name, raw in entries.items():
            if name.startswith("zest-"):
                continue
            value = {"version": raw} if isinstance(raw, str) else dict(raw)
            if value.pop("workspace", False):
                ref = shared[name]
                value = {**({"version": ref} if isinstance(ref, str) else ref), **value}
            if section != "dev-dependencies" and name != "bevy_ecs":
                value["optional"] = True
            existing = tables.setdefault(section, {}).setdefault(name, value)
            if existing != value:
                raise ValueError(f"Conflicting dependency {name}")

    for member in members.values():
        if set(member.get("build-dependencies", {})) - {"wesl"}:
            raise ValueError("Review new build dependencies before exporting")
        for section in ("dependencies", "dev-dependencies"):
            add(section, member.get(section, {}))
        for target, values in member.get("target", {}).items():
            add(f"target.'{target}'.dependencies", values["dependencies"])
    for section, packages in tables.items():
        lines.extend(["", f"[{section}]"])
        lines.extend(f"{name} = {toml(spec)}" for name, spec in sorted(packages.items()))
    for bench, features in (("reconciliation", []), ("frames", ["widgets"])):
        lines += ["", "[[bench]]", f'name = "{bench}"', "harness = false"]
        if features:
            lines.append(f"required-features = {toml(features)}")
    return "\n".join(lines)


def export_derive(out, package, manifest_data, files):
    """Procedural macros must remain a separate compilation unit."""
    lines = [
        "[package]",
        'name = "zest-ui-derive"',
        *(f'{key} = {toml(package[key])}' for key in ("version", "edition", "rust-version", "license")),
        'description = "Derive Inspect for Rust structs in the Zest UI library"',
        f'repository = "{REPO}"',
        'readme = "README.md"',
        'publish = ["crates-io"]',
        "", "[lib]", "proc-macro = true",
        "", "[lints.rust]", 'unsafe_code = "forbid"',
        "", "[dependencies]",
        *(f"{name} = {toml(spec)}" for name, spec in manifest_data["dependencies"].items()),
    ]
    write(out / "Cargo.toml", "\n".join(lines))
    write(out / "README.md", """# Zest UI derive

This crate implements the `#[derive(Inspect)]` macro for
[Zest UI](https://crates.io/crates/zest-ui). Enable the `widgets` or
`desktop` feature on `zest-ui` and import `zest::prelude::*`.
The library re-exports the matching macro.
""")
    (out / "LICENSE").write_bytes(files["LICENSE"])


def rewrite(code, component, external=False):
    # Source paths resolve to sibling modules. Public examples and integration
    # tests use the external library name, exactly as downstream users do.
    lines = []
    for line in code.splitlines(keepends=True):
        public = external or line.lstrip().startswith(("///", "//!"))
        if not public:
            line = re.sub(r"\bcrate::", f"crate::{component}::", line)
        prefix = "zest" if public else "crate"
        line = re.sub(r"\bzest_(\w+)::", lambda m: (
            f"{prefix}::{m[1]}::" if m[1] in COMPONENTS else m[0]
        ), line)
        lines.append(line)
    code = "".join(lines)
    code = re.sub(
        r'include_bytes!\("(?:\.\./)+assets/fonts/(NotoSans(?:Arabic)?\.ttf)"\)',
        r'include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), "/assets/fonts/\1"))', code,
    )
    if component == "gpu" and not external:
        code = code.replace('concat!(env!("OUT_DIR"), "/quad.wgsl")', '"shaders/quad.wgsl"')
    if component == "layout":
        code = code.replace('feature = "text"', 'feature = "layout-text"')
    if component == "text":
        code = code.replace('feature = "raster"', 'feature = "text-raster"')
    if component == "widgets":
        if not external:
            code = re.sub(r'(?m)^[ \t]*#\[cfg\(feature = "default-fonts"\)\]\n', '', code)
        code = code.replace('"default-fonts"', '"widgets"')
    if external and component not in ("core", "paint"):
        gate = PLATFORM if component == "platform" else f'feature = "{component}"'
        if not code.startswith(f"#![cfg({gate})]"):
            code = f"#![cfg({gate})]\n" + code
    return code


def library(original):
    # Keep the facade, the prelude and platform-specific exports intact.
    body = original.replace("pub use zest_core::", "pub use self::core::")
    body = body.replace('feature = "desktop"', f'all(feature = "desktop", {HOST})')
    at = body.index("pub use self::core::commands;")
    body = body[:at] + f"""pub mod core;
#[cfg({PLATFORM})]
pub mod platform;
#[cfg(feature = "immediate")]
pub mod immediate;
#[cfg(feature = "web")]
pub mod web;

""" + body[at:]
    body = re.sub(r"pub use zest_(\w+) as \1;", r"pub mod \1;", body)
    body = body.replace("pub use zest_platform as desktop;", "pub use platform as desktop;")
    body = body.replace("pub use zest_platform::", "pub use crate::platform::")
    body = body.replace("pub use zest_widgets::", "pub use crate::widgets::")
    if re.search(r"\bpub use zest_\w+", body):
        raise ValueError("Unexpected facade re-export")
    return body


def markdown(body, filename, rev, files):
    """Keep documentation links usable on crates.io and docs.rs."""
    def link(match):
        url = urlsplit(match["url"])
        if url.scheme or url.netloc or not url.path:
            return match[0]
        path = posixpath.normpath(posixpath.join(posixpath.dirname(filename), url.path))
        if path not in files and not any(name.startswith(path + "/") for name in files):
            raise ValueError(f"Unknown relative link in {filename}: {url.path}")
        if match["prefix"] == 'src="' or match["prefix"].startswith("!"):
            base = f"https://raw.githubusercontent.com/vasyacullin/zest/{rev}"
        else:
            base = f"{REPO}/{'blob' if path in files else 'tree'}/{rev}"
        return match["prefix"] + base + "/" + urlunsplit(url._replace(path=path))

    return re.sub(r'(?P<prefix>!?\[[^\n]*?\]\(|(?:src|href)=")(?P<url>[^"\s)]+)', link, body)


def readme(body, rev, version, files):
    if f'package = "{PACKAGE}", version = "{version}"' not in body:
        raise ValueError("Update the installation example to the new version")
    body = markdown(body, "README.md", rev, files)
    body = body.replace("from the repository root", f"from the [Git repository]({REPO}) root")
    start = body.index("## Run a demo")
    example = body.index("## Build an app")
    end = body.index("## Platform examples")
    return body[:start] + body[example:end] + body[start:example] + body[end:]


def compile_shader(out, root, files):
    """Bake the built-in shader with the same compiler as the workspace."""
    shaders = out / "src/gpu/shaders"
    with tempfile.TemporaryDirectory(prefix="zest-shader-") as tmp:
        tool = Path(tmp)
        version = root["workspace"]["dependencies"]["wesl"]
        write(tool / "Cargo.toml", f"""[workspace]
[package]
name = "zest-export-shader"
version = "0.0.0"
edition = "2024"
publish = false

[dependencies]
wesl = {toml(version)}
""")
        (tool / "Cargo.lock").write_bytes(files["Cargo.lock"])
        # Run the workspace build script once at export time. Only the optional
        # custom material compiler needs WESL on the application's target.
        build = files["crates/zest-gpu/build.rs"].decode("utf-8")
        write(tool / "src/main.rs", build.replace('"src/shaders"', '"src/gpu/shaders"'))
        subprocess.run(
            ["cargo", "run", "--quiet", "--manifest-path", str(tool / "Cargo.toml")],
            cwd=out, env={**os.environ, "OUT_DIR": str(shaders)},
            stdout=subprocess.DEVNULL, check=True,
        )
    if not (shaders / "quad.wgsl").stat().st_size:
        raise ValueError("Built-in shader is empty")


def export(out, git_ref):
    rev = git("rev-parse", "--verify", "--end-of-options", f"{git_ref}^{{commit}}").decode().strip()
    # Read everything from the same commit, including the list of link targets.
    blob = git("archive", "--format=zip", rev)
    with zipfile.ZipFile(io.BytesIO(blob)) as archive:
        files = {name: archive.read(name) for name in archive.namelist() if not name.endswith("/")}
    prepare(out, rev, files)


def prepare(out, rev, files):
    def text(name):
        return files[name].decode("utf-8").replace("\r\n", "\n")

    root = tomllib.loads(text("Cargo.toml"))
    members = {n: tomllib.loads(text(f"crates/zest-{n}/Cargo.toml")) for n in COMPONENTS}
    actual = {n for n in files if re.fullmatch(r"crates/[^/]+/Cargo.toml", n)}
    if actual != {f"crates/zest-{k}/Cargo.toml" for k in (*COMPONENTS, "derive")}:
        raise ValueError("Unexpected Zest crates. Review the export script")
    out.mkdir(parents=True, exist_ok=False)
    version = root["workspace"]["package"]["version"]
    export_derive(out / "derive", root["workspace"]["package"],
                  tomllib.loads(text("crates/zest-derive/Cargo.toml")), files)
    write(out / "Cargo.toml", manifest(root, members))
    write(out / "Cargo.lock", text("Cargo.lock"))
    write(out / "src/lib.rs", library(text("src/lib.rs")))
    write(out / "README.md", readme(text("README.md"), rev, version, files))
    for path, data in files.items():
        member = re.fullmatch(r"crates/zest-([\w-]+)/(.*)", path)
        if path == "LICENSE" or path.startswith("assets/fonts/"):
            target = out / path
        elif path.startswith("docs/") and path.endswith(".md") and path in text("src/lib.rs"):
            write(out / path, markdown(text(path), path, rev, files))
            continue
        elif member:
            module, relative = member.groups()
            if module == "derive":
                if relative == "Cargo.toml":
                    continue
                target = out / "derive" / relative
            elif relative.startswith("src/"):
                name = "mod.rs" if relative == "src/lib.rs" else relative[4:]
                target = out / "src" / module / name
                if name.endswith(".rs"):
                    write(target, rewrite(text(path), module))
                    continue
            elif module == "platform" and relative.startswith("android/"):
                target = out / relative
            elif relative.startswith(("tests/", "benches/")) and relative.endswith(".rs"):
                target = out / relative
                if relative.startswith("tests/"):
                    target = target.with_name(module + "_" + target.name)
                write(target, rewrite(text(path), module, external=True))
                continue
            elif relative == "benches/quiet.ps1":
                target = out / relative
            elif module == "web" and relative.endswith((".ts", ".json", ".mjs")):
                target = out / "web" / relative
            elif relative in ("Cargo.toml", "build.rs", "README.md", "LICENSE"):
                continue
            else:
                raise ValueError(f"Review input file {path}")
        else:
            continue
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_bytes(data)
    compile_shader(out, root, files)
    subprocess.run(["cargo", "fmt", "--all"], cwd=out, check=True)
    # Retain versions already tested by the source workspace and prune the demos.
    subprocess.run(["cargo", "metadata", "--format-version", "1", "--all-features"],
                   cwd=out, stdout=subprocess.DEVNULL, check=True)
    print(f"Exported {PACKAGE} and {PACKAGE}-derive {version} from {rev} to {out}")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("output", type=Path)
    parser.add_argument("--rev", default="HEAD")
    args = parser.parse_args()
    export(args.output.resolve(), args.rev)
