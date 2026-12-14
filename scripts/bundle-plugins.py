#!/usr/bin/env python3
"""Build every DW-303 package for this platform (Python 3.11+) and stage it under
target/plugins (target/plugins-windows for --cross-windows) without installing
anything.

The plug-ins come from RAVET's generic export layer: this script runs RAVET's
unified bundle tool (scripts/bundle-plugin.py in a RAVET checkout at the
revision Cargo.lock pins) on the `dw303-plugin` package, then stages the bundles
under the names the installers expect. The standalone application is the same
package with the `standalone` feature. Format SDK paths come from RAVET's SDK
settings (ravet-sdks.toml or RAVET_*_SDK); see docs/plugins.md.

Formats per platform: macOS CLAP, VST3, AU, AAX and LV2; Linux CLAP, VST3 and
LV2; Windows CLAP and VST3. --formats narrows the selection. Unknown options
(for example --aax-sdk or --lv2-sdk) are passed to RAVET's tool unchanged."""
import argparse
import json
import os
import pathlib
import platform
import plistlib
import re
import shutil
import subprocess
import sys

ROOT = pathlib.Path(__file__).resolve().parents[1]
PACKAGE = "dw303-plugin"
TRIPLES = {"arm64": "aarch64-apple-darwin", "x86_64": "x86_64-apple-darwin"}
# Staged names: (directory, bundle) per format; installers read these paths.
STAGED = {"clap": ("CLAP", "DW-303.clap"), "vst3": ("VST3", "DW-303.vst3"), "au": ("AU", "DW-303.component"),
          "aax": ("AAX", "DW-303.aaxplugin"), "lv2": ("LV2", "dw-303.lv2")}
SUFFIX = {"clap": ".clap", "vst3": ".vst3", "au": ".component", "aax": ".aaxplugin", "lv2": ".lv2"}


def run(*args, **kwargs):
    subprocess.run([str(a) for a in args], cwd=kwargs.pop("cwd", ROOT), check=True, **kwargs)


def cargo_target() -> pathlib.Path:
    metadata = json.loads(subprocess.check_output(
        ["cargo", "metadata", "--no-deps", "--format-version", "1"], cwd=ROOT))
    return pathlib.Path(metadata["target_directory"])


def ravet_checkout(path: pathlib.Path | None) -> pathlib.Path:
    """The RAVET checkout whose adapters match the locked ravet-plugin revision."""
    path = (path or pathlib.Path(os.environ.get("RAVET_CHECKOUT", ROOT.parent / "ravet"))).resolve()
    if not (path / "scripts/bundle-plugin.py").exists():
        raise SystemExit(f"no RAVET checkout at {path} (pass --ravet or set RAVET_CHECKOUT)")
    locked = re.search(r'name = "ravet-plugin"\nversion = "[^"]+"\nsource = "git\+[^#]+#([0-9a-f]{40})"',
                       (ROOT / "Cargo.lock").read_text())
    if not locked:
        raise SystemExit("Cargo.lock has no git source for ravet-plugin")
    head = subprocess.check_output(["git", "-C", str(path), "rev-parse", "HEAD"], text=True).strip()
    if head != locked.group(1):
        raise SystemExit(f"RAVET checkout {path} is at {head[:12]}, but Cargo.lock pins ravet-plugin at "
                         f"{locked.group(1)[:12]}; check out that revision so the C++ adapters match the table")
    return path


def replace(source: pathlib.Path, destination: pathlib.Path):
    if destination.is_dir():
        shutil.rmtree(destination)
    elif destination.exists():
        destination.unlink()
    destination.parent.mkdir(parents=True, exist_ok=True)
    if source.is_dir():
        shutil.copytree(source, destination, symlinks=True)
    else:
        shutil.copy2(source, destination)


def stage_bundle(kind: str, source: pathlib.Path, output: pathlib.Path, windows: bool):
    directory, name = STAGED[kind]
    destination = output / directory / name
    replace(source, destination)
    # Linux and Windows VST3 bundles name their module after the bundle.
    if kind == "vst3" and (windows or sys.platform != "darwin"):
        for architecture in destination.glob("Contents/*-*"):
            modules = [m for m in architecture.iterdir() if m.suffix in (".so", ".vst3")]
            if len(modules) != 1:
                raise SystemExit(f"expected one VST3 module in {architecture}, found {len(modules)}")
            modules[0].rename(architecture / ("DW-303" + modules[0].suffix))
    # Single-file CLAP (Linux, Windows): its notices folder ships beside it.
    if kind == "clap" and source.is_file():
        notices = source.with_name(f"{PACKAGE} notices")
        if notices.exists():
            replace(notices, output / directory / "DW-303 notices")
    return destination


def third_party(output: pathlib.Path, triple: str) -> str:
    """Licence texts for every non-workspace crate in the shipped packages, then
    the SDK licences RAVET's tool placed in the bundles."""
    metadata = json.loads(subprocess.check_output(
        ["cargo", "metadata", "--format-version", "1", "--features", f"{PACKAGE}/standalone",
         "--filter-platform", triple], cwd=ROOT))
    packages = {p["id"]: p for p in metadata["packages"]}
    nodes = {n["id"]: n for n in metadata["resolve"]["nodes"]}
    seen, stack = set(), [p["id"] for p in packages.values() if p["name"] == PACKAGE]
    while stack:
        current = stack.pop()
        if current in seen:
            continue
        seen.add(current)
        for dep in nodes[current]["deps"]:
            if any(kind["kind"] is None for kind in dep["dep_kinds"]):
                stack.append(dep["pkg"])
    sections = ["DW-303 is licensed under the GNU General Public License v3.0 or later (LICENSE.txt).",
                "RAVET (https://github.com/mo0kid/ravet) is licensed under the GNU General Public License v3.0."]
    for package in sorted((packages[i] for i in seen), key=lambda p: (p["name"], p["version"])):
        if package["source"] is None or package["name"].startswith("ravet"):
            continue  # DW-303 and RAVET crates
        directory = pathlib.Path(package["manifest_path"]).parent
        texts = sorted(f for f in directory.iterdir()
                       if f.is_file() and f.name.upper().startswith(("LICENSE", "LICENCE", "COPYING", "NOTICE")))
        body = "\n\n".join(f.read_text(errors="replace").strip() for f in texts) or (
            f"License: {package['license']}\nAuthors: {', '.join(package['authors']) or 'see repository'}\n"
            f"Source: {package.get('repository') or 'https://crates.io/crates/' + package['name']}")
        sections.append(f"{package['name']} {package['version']} ({package['license']})\n\n{body}")
    licences = {}
    for notice in sorted(output.rglob("notices/*")) + sorted(output.rglob("* notices/*")):
        if notice.is_file() and notice.suffix == ".txt" and notice.name not in (
                "THIRD-PARTY-NOTICES.txt", "RAVET-LICENSE.txt"):
            licences.setdefault(notice.name, notice.read_text(errors="replace").strip())
    for name, text in licences.items():
        sections.append(f"{name.removesuffix('.txt').replace('-', ' ')}\n\n{text}")
    return ("\n\n" + "=" * 78 + "\n\n").join(sections) + "\n"


def executable(bundle: pathlib.Path) -> pathlib.Path:
    name = plistlib.loads((bundle / "Contents/Info.plist").read_bytes())["CFBundleExecutable"]
    return bundle / "Contents/MacOS" / name


def standalone(output: pathlib.Path, target: pathlib.Path, args, env):
    """The standalone application: DW-303.app on macOS, DW-303[.exe] elsewhere."""
    common = ["cargo", "build", "--locked", "--release", "-p", PACKAGE, "--features", "standalone",
              "--bin", "DW-303"]
    if sys.platform == "darwin":
        run(sys.executable, ROOT / "scripts/bundle-app.py", env=env)
        destination = output / "Standalone/DW-303.app"
        replace(target / "standalone/release/DW-303.app", destination)
        if args.universal:
            for triple in TRIPLES.values():
                run(*common, "--target", triple, env=env)
            run("lipo", "-create", *(target / t / "release/DW-303" for t in TRIPLES.values()),
                "-output", executable(destination))
            run("codesign", "--force", "--sign", "-", destination)
        return
    if args.cross_windows:
        run("cargo", "xwin", *common[1:], "--target", "x86_64-pc-windows-msvc", env=env)
        built = target / "x86_64-pc-windows-msvc/release/DW-303.exe"
    else:
        run(*common, env=env)
        built = target / "release" / ("DW-303.exe" if sys.platform == "win32" else "DW-303")
    replace(built, output / "Standalone" / built.name)


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--ravet", type=pathlib.Path,
                        help="RAVET checkout at the locked revision (default: $RAVET_CHECKOUT or ../ravet)")
    parser.add_argument("--formats", help="comma-separated subset of clap,vst3,au,aax,lv2")
    parser.add_argument("--universal", action="store_true", help="macOS: arm64 and x86_64 slices")
    parser.add_argument("--cross-windows", action="store_true",
                        help="build the Windows x64 set with cargo-xwin into target/plugins-windows")
    parser.add_argument("--check", action="store_true", help="run RAVET's validators on every bundle (--validate)")
    parser.add_argument("--no-standalone", action="store_true", help="skip the standalone application")
    args, passthrough = parser.parse_known_args()
    if args.universal and sys.platform != "darwin":
        parser.error("--universal is macOS only")
    windows = args.cross_windows or sys.platform == "win32"
    defaults = ("clap,vst3" if windows else "clap,vst3,au,aax,lv2" if sys.platform == "darwin"
                else "clap,vst3,lv2")
    formats = (args.formats or defaults).split(",")
    unknown = [f for f in formats if f not in STAGED]
    if unknown:
        parser.error(f"unknown formats: {', '.join(unknown)}")

    ravet = ravet_checkout(args.ravet)
    target = cargo_target()
    output = target / ("plugins-windows" if args.cross_windows else "plugins")
    built = target / ("plugin-bundles-windows" if args.cross_windows else "plugin-bundles")
    env = os.environ.copy()
    if not windows and sys.platform.startswith("linux"):
        # WebKitGTK's DMA-BUF/GBM path paints nothing on some drivers.
        env.setdefault("RAVET_WEB_LINUX_SOFTWARE_RENDERING", "1")
    command = [sys.executable, ravet / "scripts/bundle-plugin.py", "--package", PACKAGE,
               "--manifest-path", ROOT / "Cargo.toml", "--formats", ",".join(formats), "--release",
               "--output-dir", built, *passthrough]
    if args.universal:
        command += ["--arch", "universal"]
    if args.cross_windows:
        command += ["--target", "windows"]
    if args.check:
        command.append("--validate")
    run(*command, env=env)

    if output.exists():
        shutil.rmtree(output)
    for kind in formats:
        stage_bundle(kind, built / f"{PACKAGE}{SUFFIX[kind]}", output, windows)
    if not args.no_standalone:
        standalone(output, target, args, env)
    shutil.copy2(ROOT / "LICENSE", output / "LICENSE.txt")
    triple = ("x86_64-pc-windows-msvc" if args.cross_windows else
              TRIPLES.get(platform.machine(), "") if sys.platform == "darwin" else
              subprocess.check_output(["rustc", "--print", "host-tuple"], text=True).strip())
    (output / "THIRD-PARTY.txt").write_text(third_party(output, triple), encoding="utf-8")
    if sys.platform == "darwin":
        for bundle in output.glob("*/*"):
            if bundle.suffix != ".lv2":
                run("codesign", "--verify", "--strict", bundle)
    for path in sorted(output.glob("*/*")):
        print(path)


if __name__ == "__main__":
    main()
