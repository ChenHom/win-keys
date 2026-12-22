#!/usr/bin/env python3
"""Build and verify a local Apple Silicon release. Does not publish anything."""

import argparse
import gzip
import hashlib
import io
import json
import os
from pathlib import Path
import platform
import re
import subprocess
import tarfile
import tempfile


ROOT = Path(__file__).resolve().parent.parent
TARGET = "aarch64-apple-darwin"
IDENTIFIER = "io.github.andrew0928.win-keys"


def output(*args):
    return subprocess.check_output(args, cwd=ROOT, text=True).strip()


def build(directory, version):
    env = os.environ.copy()
    env.pop("CARGO_ENCODED_RUSTFLAGS", None)
    # Strip debug paths and local symbols at link time, before ld derives LC_UUID.
    # Stripping only the finished binary leaves path-dependent ad hoc signatures.
    env.update(
        MACOSX_DEPLOYMENT_TARGET="11.0",
        RUSTFLAGS="-C link-arg=-Wl,-reproducible,-S,-x",
        ZERO_AR_DATE="1",
    )
    subprocess.run(
        ["cargo", "build", "--release", "--locked", "--offline", "--bin", "win-keys",
         "--target", TARGET, "--target-dir", directory],
        env=env, cwd=ROOT, check=True,
    )
    binary = directory / TARGET / "release" / "win-keys"
    if output("xcrun", "lipo", "-archs", binary) != "arm64":
        raise SystemExit("Expected an arm64-only Mach-O executable")
    subprocess.run(
        ["codesign", "--force", "--sign", "-", "--timestamp=none",
         "--identifier", IDENTIFIER, binary], check=True,
    )
    subprocess.run(["codesign", "--verify", "--strict", binary], check=True)
    if output(binary, "--version") != f"win-keys {version}":
        raise SystemExit("Executable version does not match Cargo.toml")
    return binary.read_bytes()


def crate_notices():
    metadata = json.loads(output("cargo", "metadata", "--locked", "--offline",
                                 "--format-version", "1"))
    texts = []
    for pkg in sorted(metadata["packages"], key=lambda p: (p["name"], p["version"])):
        if not pkg["source"]:
            continue
        directory = Path(pkg["manifest_path"]).parent
        texts.append(f"{pkg['name']} {pkg['version']} ({pkg['license']})")
        files = sorted(directory.glob("LICENSE*"))
        if not files:
            raise SystemExit(f"Missing license for {pkg['name']}")
        texts.extend(f.read_text() for f in files)
    return "\n\n".join(texts).encode()


def archive(executable, notices):
    # Set every variable field explicitly. Never include build or host paths.
    buffer = io.BytesIO()
    with gzip.GzipFile(fileobj=buffer, mode="wb", filename="", mtime=0) as stream:
        with tarfile.open(fileobj=stream, mode="w", format=tarfile.USTAR_FORMAT) as tar:
            for name, data, mode in (
                ("win-keys", executable, 0o755),
                ("THIRD-PARTY.txt", crate_notices(), 0o644),
                ("LICENSE", (ROOT / "LICENSE").read_bytes(), 0o644),
                ("RUST-LIBRARY-COPYRIGHT.html", notices, 0o644),
            ):
                entry = tarfile.TarInfo(name)
                entry.size, entry.mode, entry.mtime = len(data), mode, 0
                tar.addfile(entry, io.BytesIO(data))
    return buffer.getvalue()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--out", type=Path, default=ROOT / "target" / "dist")
    args = parser.parse_args()
    if platform.system() != "Darwin" or platform.machine() != "arm64":
        parser.error("Run on an Apple Silicon Mac using a native terminal")

    metadata = json.loads(output("cargo", "metadata", "--locked", "--offline",
                                 "--format-version", "1", "--no-deps"))
    version = next(p["version"] for p in metadata["packages"] if p["name"] == "win-keys")
    if not re.fullmatch(r"\d+\.\d+\.\d+", version):
        parser.error(f"Expected a stable release version, got {version}")
    doc = Path(output("rustc", "--print", "sysroot")) / "share/doc/rust/COPYRIGHT-library.html"
    if not doc.is_file():
        parser.error(f"Missing Rust standard library notices at {doc}. Install rust-docs.")
    notices = doc.read_bytes()
    with tempfile.TemporaryDirectory(prefix="win-keys-release-") as tmp:
        first = build(Path(tmp) / "first", version)
        second = build(Path(tmp) / "second", version)
        if first != second:
            raise SystemExit("Signed executables differ between clean builds")
        package = archive(first, notices)

    name = f"win-keys-v{version}-macos-arm64.tar.gz"
    checksum = f"{hashlib.sha256(package).hexdigest()}  {name}\n"
    args.out.mkdir(parents=True, exist_ok=True)
    files = {args.out / name: package, args.out / (name + ".sha256"): checksum.encode()}
    # Check both paths before writing either half of the release.
    for path, data in files.items():
        if path.is_symlink() or (path.exists() and (not path.is_file() or path.read_bytes() != data)):
            raise SystemExit(f"Different file at {path}. Use --out with a new directory.")
    for path, data in files.items():
        if not path.exists():
            with path.open("xb") as dest:
                dest.write(data)
    print(f"Signed executable SHA-256  {hashlib.sha256(first).hexdigest()}")
    print(f"Archive and checksum in {args.out.resolve()}")
    print(checksum, end="")


if __name__ == "__main__":
    main()
