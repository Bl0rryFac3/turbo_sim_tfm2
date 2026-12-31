"""Compare the Windows 0.8.1 ID lookup, the packaged DLL, and a Python model."""
from hashlib import sha256
from pathlib import Path
import random
import struct
import subprocess
import sys
from tempfile import TemporaryDirectory

import pefile
from unicorn import Uc, UC_ARCH_X86, UC_MODE_64, UC_PROT_READ, UC_PROT_EXEC
from unicorn.x86_const import (
    UC_X86_REG_RAX, UC_X86_REG_RCX, UC_X86_REG_RDX, UC_X86_REG_R8,
    UC_X86_REG_RIP, UC_X86_REG_RSP, UC_X86_REG_EFLAGS,
)

if not __debug__:
    raise SystemExit("Run with Python assertions enabled.")
if len(sys.argv) != 3:
    raise SystemExit("Usage: python check_unit_id.py <TeamfightManager2.exe> <Turbo_Sim.dll>")
game = Path(sys.argv[1]).read_bytes()
assert sha256(game).hexdigest() == "a4e81ecf46ce8ef3e4537574e97e6ee02a4d2f9fd612da9cc826d529a9259435"
pe = pefile.PE(data=game, fast_load=True)
dll = Path(sys.argv[2]).read_bytes()
size, length = 72, 105
layouts = [(0x1e72b50, 0xede8, 0x140), (0x1e50b50, 0xf0a8, 0x400)]
source = Path(__file__).resolve().parents[1] / "src/unit_id.s"
with TemporaryDirectory() as temp:
    obj, binary = Path(temp) / "unit.o", Path(temp) / "unit.bin"
    text = source.read_text().replace('.section .rdata,"dr"', '.text')
    subprocess.run(["as", "--64", "-o", obj, "-"], input=".intel_syntax noprefix\n" + text,
                   text=True, check=True)
    subprocess.run(["objcopy", "-O", "binary", "-j", ".text", obj, binary], check=True)
    code = binary.read_bytes()
assert len(code) == len(layouts) * size

context, table, units = 0x100000, 0x200000, 0x300000
stack, done = 0x410008, 0x420000
empty = 0xffffffff
mask = (1 << 64) - 1
vm = Uc(UC_ARCH_X86, UC_MODE_64)
vm.mem_map(context, 0x10000, UC_PROT_READ)
vm.mem_map(table, 4096, UC_PROT_READ)
vm.mem_map(stack & ~4095, 4096, UC_PROT_READ)
vm.mem_write(stack, struct.pack("<Q", done))
rng = random.Random(120)
cases = []
for size_hint in (0, 1, 2, 14, 64, 255, 1024):
    for count in (0, 1, 9, 255, 2**32):
        for index in (0, 1, 8, 254, empty - 1, empty):
            for key in (0, max(size_hint - 1, 0), size_hint, size_hint + 1, 2**63, mask):
                for special, present in ((key, True), (key, False), (key ^ 1, True)):
                    cases.append((size_hint, key, count, index, special, present))
for _ in range(2048):
    size_hint = rng.randrange(1, 1025)
    cases.append((size_hint, rng.randrange(size_hint + 3), rng.randrange(256),
                  rng.randrange(256), rng.randrange(size_hint + 3), True))


def run(routine):
    vm.mem_write(site, routine)
    vm.ctl_flush_tb()
    for capacity, key, count, index, special, present in cases:
        # An out-of-range key must not cause a read through the sparse pointer.
        vm.mem_write(context + offset, struct.pack("<QQQQQ", units, count, 0,
                     table if key < capacity else 0, capacity))
        vm.mem_write(context + fallback + 0x18, struct.pack("<I", 0 if present else empty))
        vm.mem_write(context + fallback + 0x30, struct.pack("<Q", special))
        if key < capacity:
            vm.mem_write(table + key * 4, struct.pack("<I", index))
        for reg, val in ((UC_X86_REG_RCX, context), (UC_X86_REG_RDX, key),
                         (UC_X86_REG_R8, mask), (UC_X86_REG_RSP, stack)):
            vm.reg_write(reg, val)
        vm.emu_start(site, done, count=40)
        assert vm.reg_read(UC_X86_REG_RIP) == done
        assert vm.reg_read(UC_X86_REG_RSP) == stack + 8
        assert vm.reg_read(UC_X86_REG_RCX) == context and vm.reg_read(UC_X86_REG_RDX) == key
        value = vm.reg_read(UC_X86_REG_RAX)
        expected = context + fallback if present and special == key else 0
        if key < capacity and index != empty and index < count:
            expected = units + index * 0x7c0
        assert value == expected, (key, index, count, expected, value)
        yield value, vm.reg_read(UC_X86_REG_R8), vm.reg_read(UC_X86_REG_EFLAGS)


for i, (site, offset, fallback) in enumerate(layouts):
    stock = pe.get_data(site, length)
    replacement = code[i*size:(i+1)*size]
    assert dll.count(replacement) == 1 and stock[:size] in dll
    vm.mem_map(site & ~4095, 4096, UC_PROT_READ | UC_PROT_EXEC)
    assert list(run(stock)) == list(run(replacement + stock[size:]))
print(f"PASS {len(layouts)} layouts x {len(cases)} ID lookups, missing IDs and special units")
