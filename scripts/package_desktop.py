"""Build an unsigned desktop ZIP with the exact dependency notices for this host."""
import argparse
from io import BytesIO
import json
from pathlib import Path
from subprocess import check_output
from zipfile import ZipFile, ZipInfo, ZIP_DEFLATED

ROOT = Path(__file__).resolve().parents[1]
DESKTOP = ROOT / "desktop/raw/Cargo.toml"


def archive(binary, destination, notices, revision, target):
    executable = binary.read_bytes()
    if not executable or not notices.strip():
        raise ValueError("The executable and notices must both contain data")
    bundle = BytesIO()
    with ZipFile(bundle, "w", compression=ZIP_DEFLATED) as package:
        program = ZipInfo(binary.name)
        program.create_system = 3
        program.external_attr = 0o100755 << 16
        package.writestr(program, executable, compress_type=ZIP_DEFLATED)
        package.writestr("NOTICES.txt", notices)
        package.writestr("BUILD.txt", f"Sitterlight\n{revision}\n{target}\nUnsigned desktop release\n")
        package.write(ROOT / "LICENSE", "LICENSE")
        package.write(ROOT / "desktop/raw/fonts/OFL.txt", "Adwaita-OFL.txt")
        package.write(ROOT / "docs/desktop.md", "DESKTOP.md")
    with ZipFile(bundle) as check:
        if check.testzip():
            raise ValueError("Archive failed verification")
    destination.parent.mkdir(exist_ok=True, parents=True)
    with destination.open("xb") as file:
        file.write(bundle.getbuffer())


def run(*args):
    return check_output(args, cwd=ROOT)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("destination", type=Path, help="unused ZIP path")
    dest = parser.parse_args().destination
    if dest.suffix.lower() != ".zip" or dest.exists():
        parser.error("Choose a new .zip filename")
    target = next(line.split()[1] for line in run("rustc", "-vV").decode().splitlines()
                  if line.startswith("host:"))
    revision = run("git", "rev-parse", "HEAD").decode().strip()
    if run("git", "status", "--porcelain"):
        revision += " (modified working tree)"
    build = run("cargo", "build", "--locked", "--release", "--bin", "sitterlight",
                "--manifest-path", DESKTOP, "--message-format=json-render-diagnostics")
    executable, = (Path(item["executable"]) for item in map(json.loads, build.splitlines())
                   if item["reason"] == "compiler-artifact" and item.get("executable"))
    notices = run("node", "web/scripts/notices.mjs", DESKTOP, target)
    archive(executable, dest, notices, revision, target)
    print(dest.resolve())


if __name__ == "__main__":
    main()
