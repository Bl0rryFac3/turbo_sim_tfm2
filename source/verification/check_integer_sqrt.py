"""Check the native 0.8.1 integer root, including its inline path and helper."""
import hashlib
import math
from pathlib import Path
import random
import sys

import pefile
from unicorn import Uc, UC_ARCH_X86, UC_MODE_64
from unicorn.x86_const import (
    UC_X86_REG_MXCSR, UC_X86_REG_RAX, UC_X86_REG_R8, UC_X86_REG_RIP, UC_X86_REG_RSP,
)

if not __debug__:
    raise SystemExit("Run with Python assertions enabled.")
if len(sys.argv) != 3:
    raise SystemExit("Usage: python check_integer_sqrt.py <TeamfightManager2.exe> <Turbo_Sim.dll>")
game = Path(sys.argv[1]).read_bytes()
assert hashlib.sha256(game).hexdigest() == "a4e81ecf46ce8ef3e4537574e97e6ee02a4d2f9fd612da9cc826d529a9259435"
pe = pefile.PE(data=game, fast_load=True)
dll = Path(sys.argv[2]).read_bytes()
# Reject the retired 0.8.0 SSE implementation in a new package.
assert dll.startswith(b"MZ") and bytes.fromhex("0fae5c2428f644242910743ef6442428") not in dll
start, stack = 0x1e72357, 0x110000
vm = Uc(UC_ARCH_X86, UC_MODE_64)
for page in (0x1e72000, 0x486e000, 0x4af4000):
    vm.mem_map(page, 4096)
    vm.mem_write(page, pe.get_data(page, 4096))
vm.mem_map(stack - 4096, 8192)


def run(n, csr):
    # Stop before the host's division guard. Zero branches directly to it.
    stop = 0x1e72781 if n == 0 else (0x1e72403 if n < 2**42 else 0x1e72631)
    vm.reg_write(UC_X86_REG_MXCSR, csr)
    vm.reg_write(UC_X86_REG_RAX, n)
    vm.reg_write(UC_X86_REG_RSP, stack)
    vm.emu_start(start, stop, count=500)
    assert vm.reg_read(UC_X86_REG_RIP) == stop
    assert vm.reg_read(UC_X86_REG_RSP) == stack
    assert vm.reg_read(UC_X86_REG_MXCSR) == csr
    if n:
        assert vm.reg_read(UC_X86_REG_R8) == math.isqrt(n), (n, csr)


rng = random.Random(12)
values = {0, 1, 2, 2**63 - 1}
for root in [2, 4095, 4096, 2**21, 2**26, 2**31, 3037000499, *[rng.randrange(1, 3037000500) for _ in range(200)]]:
    values.update([root**2 - 1, root**2, root**2 + 1, rng.randrange(2**63)])
for n in values:
    for rounding in range(4):
        for flags in (0x1f80, 0x1fa1, 0x0f80, 0x0fa0):
            run(n, flags | rounding << 13)
print(f"PASS native sqrt for {len(values)-1} positive inputs, zero guard and 16 floating-point environments")
