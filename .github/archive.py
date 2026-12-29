"""Build and smoke-test a native CLI archive on a GitHub runner."""
import hashlib
import json
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile


def output(*args):
    return subprocess.check_output(args, text=True)


target = sys.argv[1]
host = output("rustc", "+stable", "-vV").split("host: ")[1].splitlines()[0]
if target != host:
    raise SystemExit(f"Expected {target}, got {host}")
metadata = json.loads(output("cargo", "+stable", "metadata", "--locked",
                             "--format-version", "1", "--no-deps"))
version = next(p["version"] for p in metadata["packages"] if p["name"] == "cellforge-cli")
windows = "windows" in target
binary = "cellforge-cli.exe" if windows else "cellforge-cli"
name = f"cellforge-cli-{version}-{target}"
dist = Path("dist").resolve()
dist.mkdir(exist_ok=True)
with tempfile.TemporaryDirectory() as temp:
    root = Path(temp)
    stage = root / name
    stage.mkdir()
    shutil.copy2(Path(metadata["target_directory"]) / target / "release" / binary, stage)
    for file in ("LICENSE", "README.md"):
        shutil.copy2(file, stage)
    archive = Path(shutil.make_archive(str(dist / name), "zip" if windows else "gztar", root, name))
    shutil.unpack_archive(archive, root / "check")
    extracted = root / "check" / name
    for file in stage.iterdir():
        if file.read_bytes() != (extracted / file.name).read_bytes():
            raise SystemExit(f"Archive mismatch for {file.name}")
    cli = extracted / binary
    if "demo" not in output(cli, "--help") or "300x100" not in output(cli, "profile"):
        raise SystemExit("CLI smoke test failed")
    digest = hashlib.sha256(archive.read_bytes()).hexdigest()
    Path(str(archive) + ".sha256").write_text(f"{digest}  {archive.name}\n", encoding="ascii", newline="\n")
