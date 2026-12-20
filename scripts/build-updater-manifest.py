#!/usr/bin/env python3
"""Build Tauri updater latest.json from signed desktop release artifacts.

Expects a directory tree (typically GitHub Actions download-artifact output)
containing per-platform folders with BUILD.txt + installers + .sig files.

Usage:
  python scripts/build-updater-manifest.py \\
    --artifacts-dir ./artifacts \\
    --version 0.1.5 \\
    --tag v0.1.5 \\
    --repo Lucaskjkk/stillk_leans \\
    --out latest.json
"""

from __future__ import annotations

import argparse
import json
import re
import sys
from datetime import datetime, timezone
from pathlib import Path
from urllib.parse import quote

PLATFORM_KEYS = {
    "windows": "windows-x86_64",
    "linux": "linux-x86_64",
    "macos-arm": "darwin-aarch64",
    "macos-intel": "darwin-x86_64",
}


def parse_build_txt(path: Path) -> dict[str, str]:
    data: dict[str, str] = {}
    for line in path.read_text(encoding="utf-8").splitlines():
        if "=" not in line:
            continue
        key, value = line.split("=", 1)
        data[key.strip()] = value.strip()
    return data


def pick_update_bundle(folder: Path, platform: str) -> Path | None:
    files = [p for p in folder.iterdir() if p.is_file()]
    if platform.startswith("macos"):
        candidates = [p for p in files if p.name.endswith(".app.tar.gz")]
        return candidates[0] if candidates else None
    if platform == "linux":
        candidates = [
            p
            for p in files
            if p.suffix == ".AppImage" and "linuxdeploy" not in p.name
        ]
        return candidates[0] if candidates else None
    if platform == "windows":
        nsis = [
            p
            for p in files
            if p.suffix.lower() == ".exe" and not p.name.endswith(".sig")
        ]
        if nsis:
            return nsis[0]
        msi = [p for p in files if p.suffix.lower() == ".msi"]
        return msi[0] if msi else None
    return None


def infer_platform(folder: Path, meta: dict[str, str]) -> str | None:
    raw = meta.get("platform", "")
    if raw in PLATFORM_KEYS:
        return raw
    name = folder.name.lower()
    for key in PLATFORM_KEYS:
        if key in name:
            return key
    return None


def release_asset_url(repo: str, tag: str, filename: str) -> str:
    encoded = quote(filename)
    return f"https://github.com/{repo}/releases/download/{tag}/{encoded}"


def collect_platforms(
    artifacts_dir: Path, repo: str, tag: str
) -> dict[str, dict[str, str]]:
    platforms: dict[str, dict[str, str]] = {}
    folders = [p for p in artifacts_dir.rglob("BUILD.txt")]
    if not folders:
        # Flat layout: treat artifacts_dir itself.
        folders = [artifacts_dir / "BUILD.txt"] if (artifacts_dir / "BUILD.txt").exists() else []

    roots: list[Path] = []
    for build_txt in folders:
        roots.append(build_txt.parent)

    if not roots and artifacts_dir.is_dir():
        roots = [p for p in artifacts_dir.iterdir() if p.is_dir()]

    for folder in roots:
        meta_path = folder / "BUILD.txt"
        meta = parse_build_txt(meta_path) if meta_path.exists() else {}
        platform = infer_platform(folder, meta)
        if not platform:
            print(f"skip {folder}: unknown platform", file=sys.stderr)
            continue
        bundle = pick_update_bundle(folder, platform)
        if bundle is None:
            print(f"skip {folder}: no updater bundle", file=sys.stderr)
            continue
        sig_path = Path(str(bundle) + ".sig")
        if not sig_path.exists():
            print(f"skip {folder}: missing signature {sig_path.name}", file=sys.stderr)
            continue
        key = PLATFORM_KEYS[platform]
        platforms[key] = {
            "url": release_asset_url(repo, tag, bundle.name),
            "signature": sig_path.read_text(encoding="utf-8").strip(),
        }
        print(f"ok {key}: {bundle.name}")
    return platforms


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--artifacts-dir", type=Path, required=True)
    parser.add_argument("--version", required=True)
    parser.add_argument("--tag", required=True)
    parser.add_argument("--repo", required=True)
    parser.add_argument("--out", type=Path, default=Path("latest.json"))
    parser.add_argument("--notes", default="")
    args = parser.parse_args()

    version = args.version.lstrip("v")
    if not re.match(r"^\d+\.\d+\.\d+", version):
        print(f"invalid version: {args.version}", file=sys.stderr)
        return 1

    platforms = collect_platforms(args.artifacts_dir, args.repo, args.tag)
    if not platforms:
        print("no signed updater platforms found", file=sys.stderr)
        return 1

    payload = {
        "version": version,
        "notes": args.notes or f"Stillk Lens {version}",
        "pub_date": datetime.now(timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ"),
        "platforms": platforms,
    }
    args.out.write_text(json.dumps(payload, indent=2) + "\n", encoding="utf-8")
    print(f"wrote {args.out} ({len(platforms)} platforms)")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
