"""Check the 0.8.0 CALL sites and emulate the exact Turbo draft assembly."""
import hashlib
from pathlib import Path
import struct
import subprocess
import sys
import tempfile

import pefile
from unicorn import UC_ARCH_X86, UC_HOOK_CODE, UC_MODE_64, Uc
from unicorn.x86_const import (
    UC_X86_REG_R8, UC_X86_REG_R9, UC_X86_REG_RAX, UC_X86_REG_RBP, UC_X86_REG_RBX,
    UC_X86_REG_RCX, UC_X86_REG_RDX, UC_X86_REG_RSP, UC_X86_REG_XMM0, UC_X86_REG_XMM5,
)

if len(sys.argv) != 2:
    raise SystemExit("Usage: python check_draft_relay.py <TeamfightManager2.exe>")

exe = Path(sys.argv[1]).read_bytes()
assert hashlib.sha256(exe).hexdigest() == "7aa5b1308f7527b7de09196ef351a5552546084d93130f5af46eb0f6f779c794"
game_pe = pefile.PE(data=exe, fast_load=True)
game_base = game_pe.OPTIONAL_HEADER.ImageBase
route_rva = 0x35b6d40
assert game_pe.get_data(route_rva, 19) == bytes.fromhex("5541574156415541545657534881ec98000000")
route_address = game_base + route_rva
call_sites = {
    0x359abdf: (bytes.fromhex("e84fa30801"), 0x4624f33, 0xa730),
    0x359adf8: (bytes.fromhex("e8e327b2ff"), 0x30bd5e0, 1),
    0x35a33cc: (bytes.fromhex("e80fa2b1ff"), 0x30bd5e0, 0x11223302),
}
for site, (expected, callee, _) in call_sites.items():
    assert (site & 0xfff) + len(expected) <= 0x1000
    actual = game_pe.get_data(site, 5)
    assert actual == expected
    assert site + 5 + struct.unpack("<i", actual[1:])[0] == callee

stub_base = 0x180000000
globals_base = stub_base + 0x1000
relay_base = game_base + 0x6330000
assembly = Path(__file__).resolve().parent.parent / "src" / "draft.s"
with tempfile.TemporaryDirectory() as tmp_name:
    tmp = Path(tmp_name)
    source = tmp / "draft.s"
    source.write_text(".intel_syntax noprefix\n.set TFM2_RELAY_EMULATION, 1\n" + assembly.read_text() + """
.data
.p2align 3
TFM2_TURBO_ORIGINAL_COPY: .quad 0
TFM2_TURBO_ORIGINAL_DISPATCH: .quad 0
TFM2_TURBO_DRAFT_JOBS: .quad 0
TFM2_TURBO_CALENDAR_ROUTE: .quad 0
TFM2_TURBO_MODE: .byte 0
""")
    subprocess.run(["as", "--64", str(source), "-o", str(tmp / "draft.o")], check=True)
    subprocess.run([
        "ld", "-e", "tfm2_faster_days_draft", f"-Ttext={stub_base:#x}",
        f"-Tdata={globals_base:#x}", str(tmp / "draft.o"), "-o", str(tmp / "draft"),
    ], check=True)
    subprocess.run(["objcopy", "-O", "binary", "-j", ".text", str(tmp / "draft"), str(tmp / "code")], check=True)
    stub_bytes = (tmp / "code").read_bytes()


def qword(value):
    return struct.pack("<Q", value)


def evaluate(site_rva, *, human_team=77, human_count=1, team_a=44, team_b=45,
             intensity=0, tagged_job=3, existing_flag=0, mode_a=0, mode_b=0,
             bucket=2, bucket_mask=7, valid_database=True, valid_context=True,
             valid_table=True, role=0, fixture_type=1, route_return=None,
             mode=1, picks=(0, 0)):
    site = game_base + site_rva
    expected_callee = game_base + call_sites[site_rva][1]
    r8 = call_sites[site_rva][2]
    vm = Uc(UC_ARCH_X86, UC_MODE_64)
    pages = {site & ~0xfff, expected_callee & ~0xfff, route_address & ~0xfff,
             relay_base, stub_base, globals_base}
    for page in pages:
        vm.mem_map(page, 4096)
    vm.mem_write(stub_base, stub_bytes)
    vm.mem_write(relay_base, bytes.fromhex("ff2500000000") + qword(stub_base))
    vm.mem_write(site, b"\xe8" + struct.pack("<i", relay_base - site - 5))
    vm.mem_write(expected_callee, b"\xc3")
    vm.mem_write(route_address, b"\xc3")
    vm.mem_write(globals_base, struct.pack("<4Q", game_base + 0x4624f33, game_base + 0x30bd5e0,
                                           0, route_address))

    scratch = 0x01000000
    vm.mem_map(scratch, 0x40000)
    job = scratch + 0x1000
    db = scratch + 0x2000
    server = scratch + 0x3000
    controls = scratch + 0x6000
    frame = scratch + 0x10000
    stack = scratch + 0x38000
    vm.mem_write(frame + 0x23e18, qword(db if valid_database else 0))
    vm.mem_write(frame + 0x23e00, qword(server if valid_context else 0))
    vm.mem_write(db + 0x737, bytes([intensity]))
    vm.mem_write(db + 0x740, bytes([role]))
    vm.mem_write(server + 0xd68, qword(human_count))
    vm.mem_write(server + 0xd58, qword(bucket_mask))
    vm.mem_write(server + 0xd50, qword(controls if valid_table else 0))
    vm.mem_write(server + 0x1528, bytes([mode_a]))
    vm.mem_write(server + 0x152c, bytes([mode_b]))
    vm.mem_write(controls, b"\xff" * 4096)
    if bucket is not None:
        vm.mem_write(controls + bucket, b"\x40")
        vm.mem_write(controls - bucket * 16 - 8, qword(human_team))

    vm.mem_write(globals_base + 32, bytes([mode]))
    vm.mem_write(job, qword(tagged_job))
    vm.mem_write(job + 0x88, qword(picks[0]))
    vm.mem_write(job + 0xa0, qword(picks[1]))
    fixture_id = 32
    vm.mem_write(job + 0x1b8, qword(fixture_type) + qword(fixture_id))
    vm.mem_write(job + 0x258, qword(team_a) + qword(team_b))
    vm.mem_write(job + 0x26b, bytes([existing_flag]))
    job_before = bytes(vm.mem_read(job, 0x270))
    expected_regs = {
        UC_X86_REG_RBP: frame, UC_X86_REG_RBX: 0x1350, UC_X86_REG_RCX: 0x2340,
        UC_X86_REG_RDX: job, UC_X86_REG_R8: r8, UC_X86_REG_R9: 0x3210,
        UC_X86_REG_XMM0: 0x1234, UC_X86_REG_XMM5: 0x5678,
    }
    for register, value in expected_regs.items():
        vm.reg_write(register, value)
    vm.reg_write(UC_X86_REG_RSP, stack)
    seen = []

    def trace(uc, address, size, _):
        if address == route_address:
            assert route_return is not None
            argument_registers = (UC_X86_REG_RCX, UC_X86_REG_RDX, UC_X86_REG_R8, UC_X86_REG_R9)
            assert tuple(uc.reg_read(reg) for reg in argument_registers) == (db, server, fixture_type, fixture_id)
            rsp = uc.reg_read(UC_X86_REG_RSP)
            assert rsp % 16 == 8
            assert bytes(uc.mem_read(rsp + 0x28, 16)) == qword(team_a) + qword(team_b)
            for reg in (*argument_registers, UC_X86_REG_XMM0, UC_X86_REG_XMM5):
                uc.reg_write(reg, 0xDEAD)
            uc.reg_write(UC_X86_REG_RAX, route_return)
            seen.append(address)
        if address == expected_callee:
            seen.append(address)
            assert uc.reg_read(UC_X86_REG_RSP) == stack - 8
            assert bytes(uc.mem_read(stack - 8, 8)) == qword(site + 5)

    vm.hook_add(UC_HOOK_CODE, trace)
    vm.emu_start(site, site + 5, count=25000)
    assert seen == ([route_address, expected_callee] if route_return is not None else [expected_callee])
    assert vm.reg_read(UC_X86_REG_RSP) == stack
    for register, value in expected_regs.items():
        assert vm.reg_read(register) == value
    job_after = bytes(vm.mem_read(job, len(job_before)))
    assert job_before[:0x26b] == job_after[:0x26b] and job_before[0x26c:] == job_after[0x26c:]
    return job_after[0x26b], int.from_bytes(vm.mem_read(globals_base + 16, 8), "little")


cases = [
    ("Simple with two AI teams", {}, (1, 1)),
    ("first bucket", {"bucket": 0}, (1, 1)),
    ("last bucket", {"bucket": 7}, (1, 1)),
    ("first human team", {"team_a": 77}, (0, 0)),
    ("second human team", {"team_b": 77}, (0, 0)),
    ("Moderate", {"intensity": 1}, (0, 0)),
    ("Detailed", {"intensity": 2}, (0, 0)),
    ("Reporter background fixture", {"role": 3, "route_return": 1}, (1, 1)),
    ("Reporter full match", {"role": 3, "route_return": 0}, (0, 0)),
    ("Reporter unknown competition type", {"role": 3, "fixture_type": 4}, (0, 0)),
    ("Reporter fixture with protected team", {"role": 3, "team_b": 77}, (0, 0)),
    ("Reporter Moderate", {"role": 3, "intensity": 1}, (0, 0)),
    ("Reporter Detailed", {"role": 3, "intensity": 2}, (0, 0)),
    ("special mode A", {"mode_a": 1}, (0, 0)),
    ("special mode B", {"mode_b": 1}, (0, 0)),
    ("no human", {"human_count": 0}, (0, 0)),
    ("multiple humans", {"human_count": 2}, (0, 0)),
    ("team zero manages an AI-only matchday", {"human_team": 0}, (1, 1)),
    ("team zero plays on side A", {"human_team": 0, "team_a": 0}, (0, 0)),
    ("team zero plays on side B", {"human_team": 0, "team_b": 0}, (0, 0)),
    ("AI team zero", {"team_a": 0}, (1, 1)),
    ("unassigned human team", {"human_team": 0xffffffffffffffff}, (0, 0)),
    ("unassigned opponent", {"team_b": 0xffffffffffffffff}, (0, 0)),
    ("same team", {"team_b": 44}, (0, 0)),
    ("native fast flag", {"existing_flag": 1}, (1, 0)),
    ("other worker job", {"tagged_job": 8}, (0, 0)),
    ("empty table", {"bucket": None}, (0, 0)),
    ("unavailable database", {"valid_database": False}, (0, 0)),
    ("unavailable server", {"valid_context": False}, (0, 0)),
    ("unavailable map", {"valid_table": False}, (0, 0)),
    ("oversized map", {"bucket_mask": 65535}, (0, 0)),
]
# Both toggles must preserve the same protections. Smart mode deliberately
# falls back to the game outside the middle of each set.
for description, arguments, expected in list(cases):
    cases.append(("smart " + description, dict(arguments, mode=2, picks=(2, 3)), expected))
    disabled = dict(arguments, mode=0, route_return=None)
    cases.append(("off " + description, disabled, (arguments.get("existing_flag", 0), 0)))
for left in [0, 1, 2, 3, 4, 5, 2**64 - 1]:
    for right in [0, 1, 2, 3, 4, 5, 2**64 - 1]:
        eligible = int(1 <= left <= 3 and 1 <= right <= 3)
        cases.append((f"smart {left} vs {right}", {"mode": 2, "picks": (left, right)}, (eligible, eligible)))
cases.append(("invalid setting", {"mode": 3, "picks": (1, 2)}, (0, 0)))
for call_site in call_sites:
    for description, arguments, expected in cases:
        actual = evaluate(call_site, **arguments)
        assert actual == expected, (hex(call_site), description, actual, expected)
    print(f"PASS all {len(cases)} cases through the call relay at RVA {call_site:#x}")
