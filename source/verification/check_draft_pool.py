"""Exercise the 0.8.1 worker's exclusion predicate and fast choice from its candidate vector."""
import hashlib
import struct
import sys
from pathlib import Path

import pefile
from unicorn import Uc, UC_ARCH_X86, UC_HOOK_CODE, UC_MODE_64
from unicorn.x86_const import (
    UC_X86_REG_R8, UC_X86_REG_R9, UC_X86_REG_RAX, UC_X86_REG_RBP,
    UC_X86_REG_RCX, UC_X86_REG_RDI, UC_X86_REG_R14, UC_X86_REG_RDX, UC_X86_REG_RIP, UC_X86_REG_RSP,
)

if len(sys.argv) != 2:
    raise SystemExit("Usage: python check_draft_pool.py <TeamfightManager2.exe>")
exe = Path(sys.argv[1]).read_bytes()
assert hashlib.sha256(exe).hexdigest() == "a4e81ecf46ce8ef3e4537574e97e6ee02a4d2f9fd612da9cc826d529a9259435"
pe = pefile.PE(data=exe, fast_load=True)
vm = Uc(UC_ARCH_X86, UC_MODE_64)
# Run at RVAs since all code in these two blocks is position independent.
predicate, fast_choice = 0x3606ee0, 0x35cd661
normal_choice, chosen = 0x35cd6fd, 0x35ce76e
memcmp, random_index = 0x4837d8b, 0x3927540
for start, end in [(predicate, 0x36070f9), (fast_choice, normal_choice)]:
    vm.mem_map(start & ~4095, ((end + 4095) & ~4095) - (start & ~4095))
    vm.mem_write(start, pe.get_data(start, end - start))
arena, stack, frame, finished = 0x100000, 0x120008, 0x130000, 0x160000
vm.mem_map(arena, 0x61000)
for helper in [memcmp, random_index]:
    vm.mem_map(helper & ~4095, 4096)
    vm.mem_write(helper, b"\xc3")
vm.mem_map(chosen & ~4095, 4096)


def words(*values):
    return struct.pack("<" + "Q" * len(values), *values)


draw = 0
def intercept(uc, addr, size, data):
    if addr == memcmp:
        a, b, n = (uc.reg_read(r) for r in (UC_X86_REG_RCX, UC_X86_REG_RDX, UC_X86_REG_R8))
        uc.reg_write(UC_X86_REG_RAX, int(uc.mem_read(a, n) != uc.mem_read(b, n)))
    elif addr == random_index:
        assert uc.reg_read(UC_X86_REG_RDX) == 0 and draw < uc.reg_read(UC_X86_REG_R8)
        uc.reg_write(UC_X86_REG_RAX, draw)


vm.hook_add(UC_HOOK_CODE, intercept)
# Four current-set pick/ban lists, followed by the two side-specific history lists.
# Keep identifiers equal in length so each case exercises the string comparison.
ids = [f"champ_{n}".encode() for n in range(8)]
for n, name in enumerate(ids[:6]):
    entry, string = arena + 0x1000 + n * 24, arena + 0x2000 + n * 16
    vm.mem_write(string, name)
    vm.mem_write(entry, words(len(name), string, len(name)))
    if n < 4:
        vm.mem_write(arena + 0x40 + n * 24, words(1, entry, 1))

for side in [0, 1]:
    pool = []
    for n, name in enumerate(ids):
        vm.mem_write(arena + 0x3000, name)
        vm.mem_write(stack, words(finished))
        vm.mem_write(stack + 0x28, words(1, arena + 0x1000 + 5 * 24, 1, side))
        for register, val in [
            (UC_X86_REG_RCX, arena + 0x3000), (UC_X86_REG_RDX, len(name)),
            (UC_X86_REG_R8, arena), (UC_X86_REG_R9, arena + 0x1000 + 4 * 24),
            (UC_X86_REG_RSP, stack),
        ]:
            vm.reg_write(register, val)
        vm.emu_start(predicate, finished, count=500)
        assert vm.reg_read(UC_X86_REG_RIP) == finished
        if vm.reg_read(UC_X86_REG_RAX) & 0xff:
            pool.append(n)
    assert pool == ([5, 6, 7] if side == 0 else [4, 6, 7])

    # At the job's fast-choice branch, the game reads this already-filtered vector.
    # Supply each possible RNG index and execute its bounds check and actual load.
    vm.mem_write(frame + 0xb8b8, words(arena + 0x4000, len(pool)))
    vm.mem_write(arena + 0x4000, words(*pool))
    vm.mem_write(frame + 0xb5b0, words(arena + 0x5000))
    vm.mem_write(arena + 0x5000, words(arena + 0x6000, 1))
    vm.mem_write(arena + 0x6000, words(1))
    vm.reg_write(UC_X86_REG_RBP, frame)
    for draw, expected in enumerate(pool):
        vm.reg_write(UC_X86_REG_RDI, 1)
        vm.reg_write(UC_X86_REG_RSP, stack)
        vm.emu_start(fast_choice, chosen, count=100)
        assert vm.reg_read(UC_X86_REG_RIP) == chosen
        assert vm.reg_read(UC_X86_REG_R14) == expected
    for flag, count in [(0, len(pool)), (1, 0)]:
        vm.reg_write(UC_X86_REG_RDI, flag)
        vm.mem_write(frame + 0xb8c0, words(count))
        vm.emu_start(fast_choice, normal_choice, count=10)
        assert vm.reg_read(UC_X86_REG_RIP) == normal_choice
    print(f"PASS side {side}: current-set exclusions, history, all legal indices, and fallback")
