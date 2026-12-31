"""Verify an installable ZIP against this source tree and the supported game.

Run on Linux with pefile, Unicorn and GNU binutils. No game is launched.
"""
import argparse
import hashlib
import json
import re
from pathlib import Path
import subprocess
import sys
from tempfile import TemporaryDirectory
import tomllib
from zipfile import ZipFile

if not __debug__:
    raise SystemExit("Run with Python assertions enabled.")

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("game", type=Path, help="TeamfightManager2.exe")
parser.add_argument("archive", type=Path, help="Installable Turbo Sim ZIP")
args = parser.parse_args()
scripts = Path(__file__).resolve().parent
source = scripts.parent
folder = source.parent / "mod" / "Turbo_Sim"
manifest = json.loads((folder / "mod.mod_info").read_text(encoding="utf-8"))
version = tomllib.loads((source / "Cargo.toml").read_text(encoding="utf-8"))["package"]["version"]
assert manifest["id"] == manifest["mod_id"] == "Turbo_Sim"
assert manifest["version"] == version
assert manifest["dependencies"] == [{"mod_id": "base", "version": ">=0.8.1"}]
# The version and file digest have to agree in every installation path.
expected = "a4e81ecf46ce8ef3e4537574e97e6ee02a4d2f9fd612da9cc826d529a9259435"
assert args.game.stat().st_size == 106_362_880, "wrong executable size"
with args.game.open("rb") as game:
    assert hashlib.file_digest(game, "sha256").hexdigest() == expected, "wrong executable hash"
library = (source / "src/lib.rs").read_text(encoding="utf-8")
build = (source.parent / "Build-TurboSim.ps1").read_text(encoding="utf-8")
guard = library.split("const EXECUTABLE_SHA256: [u8; 32] = [", 1)[1].split("];", 1)[0]
assert bytes(int(n, 16) for n in re.findall(r"0x[0-9a-fA-F]{2}", guard)).hex() == expected
assert "const EXECUTABLE_LENGTH: usize = 106_362_880;" in library
assert f"$expected = '{expected}'" in build and "$Matches[1] -ne 14" in build
print("PASS 0.8.1 executable, manifest, build script and DLL source agree")
names = (
    "mod.mod_info", "Set Turbo.cmd", "target.txt", "enabled.txt", "turbo.txt",
    "replays.txt", "stats.txt", "stats_b.txt", "profile.txt", "wait_fps_b.txt", "wait_fps.txt", "INSTALL.txt", "INSTALL-KO.txt", "Turbo_Sim.dll",
)

with TemporaryDirectory() as tmp:
    with ZipFile(args.archive) as archive:
        assert sorted(archive.namelist()) == sorted("Turbo_Sim/" + n for n in names)
        assert archive.testzip() is None
        for name in names[:-1]:
            raw = archive.read("Turbo_Sim/" + name)
            text = raw.decode("utf-8-sig").replace("\r\n", "\n")
            assert text == (folder / name).read_text(encoding="utf-8-sig"), name
            if name == "Set Turbo.cmd":
                assert b"\r\n" in raw and b"\n" not in raw.replace(b"\r\n", b"")
        assert archive.read("Turbo_Sim/target.txt").strip() == b"home"
        assert archive.read("Turbo_Sim/enabled.txt").strip() == b"on"
        assert archive.read("Turbo_Sim/turbo.txt").strip() == b"off"
        assert archive.read("Turbo_Sim/stats.txt").strip() == b"off"
        assert archive.read("Turbo_Sim/wait_fps.txt").strip() == b"off"
        for name, default in [("replays", b"fast"), ("profile", b"A"), ("stats_b", b"live"), ("wait_fps_b", b"auto")]:
            assert archive.read(f"Turbo_Sim/{name}.txt").strip() == default
        dll = Path(tmp) / "Turbo_Sim.dll"
        content = archive.read("Turbo_Sim/Turbo_Sim.dll")
        dll.write_bytes(content)
    assert ("Turbo Sim " + version + " server started").encode() in content
    assert b"Turbo Sim requires Teamfight Manager 2 version 0.8.1." in content
    import pefile
    image = pefile.PE(data=content, fast_load=True)
    assert image.FILE_HEADER.Machine == pefile.MACHINE_TYPE["IMAGE_FILE_MACHINE_AMD64"]
    assert image.is_dll()
    for check in ("branch", "draft_pool", "draft_relay", "unit_lookup", "unit_id", "integer_sqrt", "calculations"):
        cmd = [sys.executable, str(scripts / f"check_{check}.py"), str(args.game)]
        if check in ("unit_lookup", "unit_id", "integer_sqrt", "calculations"):
            cmd.append(str(dll))
        subprocess.run(cmd, check=True)
    print(f"PASS Turbo Sim {version}, Windows x64")
    print("DLL SHA-256", hashlib.sha256(content).hexdigest())
    print("ZIP SHA-256", hashlib.sha256(args.archive.read_bytes()).hexdigest())
