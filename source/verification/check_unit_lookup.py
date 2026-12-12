"""Compare the release DLL's indexed lookup with TFM2's original getter and iterator."""
import hashlib
import struct
import subprocess
import sys
import tempfile
from pathlib import Path

import pefile
from unicorn import Uc, UC_ARCH_X86, UC_MODE_64
from unicorn.x86_const import (
    UC_X86_REG_RAX, UC_X86_REG_RBX, UC_X86_REG_RCX, UC_X86_REG_RDX,
    UC_X86_REG_RBP, UC_X86_REG_RSI, UC_X86_REG_RDI, UC_X86_REG_RIP, UC_X86_REG_RSP,
)

if len(sys.argv) != 3:
    raise SystemExit("Usage: python check_unit_lookup.py <TeamfightManager2.exe> <Turbo_Sim.dll>")
game = Path(sys.argv[1]).read_bytes()
assert hashlib.sha256(game).hexdigest() == "7aa5b1308f7527b7de09196ef351a5552546084d93130f5af46eb0f6f779c794"
pe = pefile.PE(data=game, fast_load=True)
dll = Path(sys.argv[2]).read_bytes()
start, site, epilogue, end = 0x3bbee10, 0x3bbee39, 0x3bbee73, 0x3bbee7c
next_entry, next_end = 0x1befb10, 0x1befce1
asm = Path(__file__).resolve().parents[1] / "src/unit_lookup.s"
with tempfile.TemporaryDirectory() as temp:
    obj, binary = Path(temp) / "lookup.o", Path(temp) / "lookup.bin"
    text = asm.read_text().replace('.section .rdata,"dr"', '.text')
    subprocess.run(["as", "--64", "-o", obj, "-"], input=".intel_syntax noprefix\n" + text,
                   text=True, check=True)
    subprocess.run(["objcopy", "-O", "binary", "-j", ".text", obj, binary], check=True)
    code = binary.read_bytes()
assert len(code) == epilogue - site and dll.count(code) == 1
assert dll.count(pe.get_data(site, len(code))) >= 1

# The virtual method constructs the iterator in caller-provided storage.
# Supply that method, then execute the actual getter and native next operation.
arena, factory, done, stack = 0x100000, 0x200000, 0x201000, 0x300000
stride, units, overlay, controls = 0x788, arena + 0x2000, arena + 0x100, arena + 0x20000

def words(*values):
    return struct.pack("<" + "Q" * len(values), *values)

def make_vm(patched):
    vm = Uc(UC_ARCH_X86, UC_MODE_64)
    for first, last in ((start, end), (next_entry, next_end)):
        vm.mem_map(first & ~4095, 4096)
        vm.mem_write(first, pe.get_data(first, last - first))
    if patched:
        vm.mem_write(site, code)
    vm.mem_map(arena, 0x22000)
    vm.mem_map(stack, 0x10000)
    vm.mem_map(factory, 0x2000)
    vm.mem_write(arena, words(arena + 0x300, arena + 0x500))
    vm.mem_write(arena + 0x718, words(factory))
    # Copy eight qwords from RDX into the iterator out-parameter in RCX.
    for i in range(8):
        vm.mem_write(factory + i * 8, bytes([0x48, 0x8b, 0x42, i*8, 0x48, 0x89, 0x41, i*8]))
    vm.mem_write(factory + 64, b"\xc3")
    return vm

def run(vm, size, index, kind):
    has_overlay = kind != "slice"
    replaced = kind == "replacement"
    vm.mem_write(arena + 0x300, words(overlay if has_overlay else 0, units, units + size * stride,
                                      controls, controls + 16, 0, int(replaced), int(replaced)))
    vm.mem_write(overlay + 0x10, words(controls, 0, 0, int(replaced), 0, 0))
    vm.mem_write(controls, (b"\x00" if replaced else b"\xff") + b"\xff" * 15)
    vm.mem_write(controls - 0x790, words(1))
    for i in range(size):
        vm.mem_write(units + i * stride + 0x640, words(i))
    sp = stack + 0x8008
    vm.mem_write(sp, words(done))
    for reg, value in ((UC_X86_REG_RCX, arena), (UC_X86_REG_RDX, index), (UC_X86_REG_RSP, sp)):
        vm.reg_write(reg, value)
    saved = (UC_X86_REG_RBX, UC_X86_REG_RBP, UC_X86_REG_RSI, UC_X86_REG_RDI)
    for reg in saved:
        vm.reg_write(reg, 0x12340000 + reg)
    vm.emu_start(start, done, count=100000)
    assert vm.reg_read(UC_X86_REG_RIP) == done and vm.reg_read(UC_X86_REG_RSP) == sp + 8
    assert all(vm.reg_read(reg) == 0x12340000 + reg for reg in saved)
    return vm.reg_read(UC_X86_REG_RAX)

stock, optimized = make_vm(False), make_vm(True)
cases = 0
for kind in ["slice", "empty overlay", "replacement"]:
    for size in [0, 1, 2, 8, 48]:
        expected = [units + i * stride for i in range(size) if kind != "replacement" or i != 1]
        if kind == "replacement":
            expected.append(controls - 0x788)
        for index in [*range(size + 3), (1 << 63) // stride, 1 << 63, (1 << 64) - 1]:
            native = run(stock, size, index, kind)
            assert native == (expected[index] if index < len(expected) else 0), (kind, size, index)
            assert native == run(optimized, size, index, kind), (kind, size, index)
            cases += 1
print(f"PASS {cases} indexed lookups against the native iterator and expected pointer order")
