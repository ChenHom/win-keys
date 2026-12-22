"""Prepare the S-5 test tap from local files. Never install or start the service."""

import argparse
import hashlib
import os
from pathlib import Path
import re
import runpy
import shutil
import subprocess
import tempfile


ROOT = Path(__file__).resolve().parent.parent
TAP = "local/win-keys-s5"
VERSION = re.search(r'^version = "([0-9]+[.][0-9]+[.][0-9]+)"$', (ROOT / "Cargo.toml").read_text(), re.M)[1]
RC = VERSION + "-rc.1"
ARCHIVE = f"win-keys-v{VERSION}-macos-arm64.tar.gz"


def output(*args):
    return subprocess.check_output(args, text=True).strip()


def check_empty(tap):
    prefix = Path(output("brew", "--prefix"))
    for path in (tap, prefix / "opt/win-keys", prefix / "bin/win-keys",
                 Path(output("brew", "--cellar")) / "win-keys",
                 Path.home() / "Library/LaunchAgents/sh.brew.win-keys.plist"):
        if path.exists() or path.is_symlink():
            raise SystemExit(f"Already present, leaving it alone: {path}")
    label = f"gui/{os.getuid()}/sh.brew.win-keys"
    running = subprocess.run(["pgrep", "-x", "win-keys"], capture_output=True)
    loaded = subprocess.run(["launchctl", "print", label], capture_output=True)
    if shutil.which("win-keys") or running.returncode == 0 or loaded.returncode == 0:
        raise SystemExit("Existing win-keys command, process or service. No tap created.")


def build_rc():
    # Use the same build and packaging functions in an isolated copy. Keep the
    # release script's stable-version requirement and the checkout intact.
    with tempfile.TemporaryDirectory(prefix="win-keys-rc-") as directory:
        root = Path(directory)
        for name in ("Cargo.toml", "Cargo.lock"):
            source = (ROOT / name).read_text()
            (root / name).write_text(source.replace(f'version = "{VERSION}"', f'version = "{RC}"'))
        shutil.copy(ROOT / "LICENSE", root)
        shutil.copytree(ROOT / "src", root / "src")
        (root / "scripts").mkdir()
        script = shutil.copy(ROOT / "scripts/package-release.py", root / "scripts")
        package = runpy.run_path(script)
        binary = package["build"](root / "build", RC)
        sysroot = Path(output("rustc", "--print", "sysroot"))
        notices = (sysroot / "share/doc/rust/COPYRIGHT-library.html").read_bytes()
        return package["archive"](binary, notices)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--repo", type=Path, help="Local clone of andrew0928/homebrew-tools")
    parser.add_argument("--commit", default="HEAD", help="Reviewed Formula revision in that clone")
    parser.add_argument("--with-rc", action="store_true", help="Start with a test RC for brew upgrade")
    args = parser.parse_args()
    os.environ["HOMEBREW_NO_AUTO_UPDATE"] = "1"
    tap = Path(output("brew", "--repository", TAP))
    check_empty(tap)
    repo = args.repo or Path(output("brew", "--repository", "andrew0928/tools"))
    try:
        formula = output("git", "-C", repo, "show", "--end-of-options", f"{args.commit}:Formula/win-keys.rb") + "\n"
    except subprocess.CalledProcessError:
        parser.error(f"Use --repo to select a local homebrew-tools clone containing {args.commit}")

    archive = ROOT / "target/dist" / ARCHIVE
    checksum = archive.with_name(ARCHIVE + ".sha256")
    if not archive.is_file() or not checksum.is_file():
        parser.error("Run python3 scripts/package-release.py first")
    digest = hashlib.sha256(archive.read_bytes()).hexdigest()
    url = f"https://github.com/andrew0928/win-keys/releases/download/v{VERSION}/{ARCHIVE}"
    # The GitHub tag identifies the version. A local file URL loses that tag.
    versions = re.findall(r'^\s*version\s+(.+)$', formula, re.MULTILINE)
    if ('license "MIT"' not in formula or checksum.read_text().split() != [digest, ARCHIVE] or
            f'sha256 "{digest}"' not in formula or versions not in ([], [f'"{VERSION}"']) or
            formula.count(f'url "{url}"') != 1):
        parser.error("Package, version, checksum, MIT license and selected Formula must match. No tap created.")
    # Homebrew 7.0.21 infers 64 from the stable arm64 filename alone.
    local_url = f'url "{archive.as_uri()}"'
    if not versions:
        local_url += f'\n  version "{VERSION}"'
    stable = formula.replace(f'url "{url}"', local_url)
    first = stable
    if args.with_rc:
        data = build_rc()
        rc = tap / "assets" / ARCHIVE.replace(VERSION, RC)
        # The RC URL already carries an unambiguous prerelease version.
        first = re.sub(r'^[ \t]*version[ \t]+".*"\n', '', stable, flags=re.MULTILINE)
        first = first.replace(archive.as_uri(), rc.as_uri()).replace(
            digest, hashlib.sha256(data).hexdigest()
        )

    subprocess.run(["brew", "tap-new", "--no-git", TAP], check=True)
    if args.with_rc:
        rc.parent.mkdir()
        rc.write_bytes(data)
        (rc.parent / "win-keys.rb.next").write_text(stable)
    with (tap / "Formula/win-keys.rb").open("x") as dest:
        dest.write(first)
    print(f"Ready for brew install {TAP}/win-keys")


if __name__ == "__main__":
    main()
