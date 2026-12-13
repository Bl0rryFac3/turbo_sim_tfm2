"""Check the DLL's integer sqrt against the actual 0.8.0 code and math.isqrt."""
import hashlib
import math
from pathlib import Path
import random
import struct
import subprocess
import sys
import tempfile

import pefile
from unicorn import Uc, UC_ARCH_X86, UC_MODE_64
from unicorn.x86_const import (
    UC_X86_REG_MXCSR, UC_X86_REG_RAX, UC_X86_REG_RCX, UC_X86_REG_RIP, UC_X86_REG_RSP,
)

if len(sys.argv) != 3:
    raise SystemExit("Usage: python check_integer_sqrt.py <TeamfightManager2.exe> <Turbo_Sim.dll>")
game = Path(sys.argv[1]).read_bytes()
assert hashlib.sha256(game).hexdigest() == "7aa5b1308f7527b7de09196ef351a5552546084d93130f5af46eb0f6f779c794"
pe = pefile.PE(data=game, fast_load=True)
dll = Path(sys.argv[2]).read_bytes()
start, site, table = 0x21ac2f0, 0x21ac302, 0x49fc560
source = Path(__file__).resolve().parents[1] / "src/integer_sqrt.s"
with tempfile.TemporaryDirectory() as temp:
    obj, binary = Path(temp) / "root.o", Path(temp) / "root.bin"
    text = source.read_text().replace('.section .rdata,"dr"', '.text')
    subprocess.run(["as", "--64", "-o", obj, "-"], input=".intel_syntax noprefix\n" + text,
                   text=True, check=True)
    subprocess.run(["objcopy", "-O", "binary", "-j", ".text", obj, binary], check=True)
    code = binary.read_bytes()
assert len(code) == 90 and dll.count(code) == 1
assert dll.count(pe.get_data(site, len(code))) >= 1

stack, done = 0x110008, 0x120000
vm = Uc(UC_ARCH_X86, UC_MODE_64)
vm.mem_map(start & ~4095, 4096)
vm.mem_write(start, pe.get_data(start, 0x124))
vm.mem_map(table & ~4095, 0x3000)
vm.mem_write(table, pe.get_data(table, 0x2000))
vm.mem_map(0x100000, 0x21000)
vm.mem_write(stack, struct.pack("<Q", done))


def run(n, csr):
    vm.reg_write(UC_X86_REG_MXCSR, csr)
    vm.reg_write(UC_X86_REG_RCX, n)
    vm.reg_write(UC_X86_REG_RSP, stack)
    vm.emu_start(start, done, count=500)
    assert vm.reg_read(UC_X86_REG_RIP) == done
    assert vm.reg_read(UC_X86_REG_RSP) == stack + 8
    assert vm.reg_read(UC_X86_REG_MXCSR) == csr
    assert vm.reg_read(UC_X86_REG_RAX) == math.isqrt(n), (n, csr)


rng = random.Random(12)
values = {0, 1, 2, 2**63 - 1}
for root in [2, 4095, 4096, 2**26, 2**31, 3037000499, *[rng.randrange(1, 3037000500) for _ in range(200)]]:
    values.update([root**2 - 1, root**2, root**2 + 1, rng.randrange(2**63)])
for n in values:
    run(n, 0x1f80)
vm.mem_write(site, code)
vm.ctl_flush_tb()
for n in values:
    for rounding in range(4):
        for flags in (0x1f80, 0x1fa1, 0x0f80, 0x0fa0):
            run(n, flags | rounding << 13)
print(f"PASS native and optimized sqrt for {len(values)} inputs and 16 floating-point environments")
