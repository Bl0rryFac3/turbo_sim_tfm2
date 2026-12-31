"""Compare the in-package calculations with the supported game and independent models."""
from collections import deque
from hashlib import sha256
from pathlib import Path
import random
from struct import pack
import subprocess
import sys
from tempfile import TemporaryDirectory

import pefile
from unicorn import Uc, UC_ARCH_X86, UC_MODE_64, UC_PROT_READ, UC_PROT_EXEC
from unicorn.x86_const import (
    UC_X86_REG_RIP as IP, UC_X86_REG_RSP as SP, UC_X86_REG_RAX as AX,
    UC_X86_REG_RCX as CX, UC_X86_REG_RDX as DX, UC_X86_REG_R8 as R8,
    UC_X86_REG_RSI as SI, UC_X86_REG_XMM0 as X0, UC_X86_REG_XMM6 as X6,
    UC_X86_REG_MXCSR as CSR,
)

if not __debug__:
    raise SystemExit("Run with Python assertions enabled.")
game, dll = [Path(s).read_bytes() for s in sys.argv[1:]]
assert sha256(game).hexdigest() == "a4e81ecf46ce8ef3e4537574e97e6ee02a4d2f9fd612da9cc826d529a9259435"
image = pefile.PE(data=game, fast_load=True)
stack, done, base = 0x150808, 0x170000, 0x200000
read = UC_PROT_READ
rng = random.Random(160)


def machines(name, start, size, offset, count):
    asm = (Path(__file__).resolve().parents[1] / f"src/{name}.s").read_text()
    with TemporaryDirectory() as folder:
        obj, out = Path(folder) / "check.o", Path(folder) / "check.bin"
        text = asm.replace('.section .rdata,"dr"', '.text')
        subprocess.run(["as", "--64", "-o", obj, "-"], check=True, text=True,
                       input=".intel_syntax noprefix\n" + text)
        subprocess.run(["objcopy", "-j", ".text", "-O", "binary", obj, out], check=True)
        code = out.read_bytes()
    stock = image.get_data(start, size)
    assert len(code) == count and dll.count(code) == 1, name
    assert stock[offset:offset + count] in dll
    for body in [stock, stock[:offset] + code + stock[offset + count:]]:
        vm = Uc(UC_ARCH_X86, UC_MODE_64)
        vm.mem_map(start & ~4095, 4096, read | UC_PROT_EXEC)
        vm.mem_write(start, body)
        vm.mem_map(stack & ~4095, 4096)
        vm.mem_write(stack, pack("<Q", done))
        vm.mem_map(base, 0x2000, read)
        yield vm


def invoke(vm, start, pointer, length, stop=done):
    vm.reg_write(CX, pointer)
    vm.reg_write(DX, length)
    vm.reg_write(SP, stack)
    vm.emu_start(start, stop, count=250000)
    assert vm.reg_read(IP) == stop
    if stop == done:
        assert vm.reg_read(SP) == stack + 8
    return vm.reg_read(AX)


def coverage():
    start = 0x224ea70
    stock, fast = machines("coverage", start, 554, 4, 224)
    # Reject any read past the last byte. An empty slice is never readable.
    end = base + 0x2000
    def check(data, states):
        expected = max(i.bit_count() for i in states)
        for vm in (stock, fast):
            vm.mem_write(end - len(data), data)
            score = invoke(vm, start, end - len(data), len(data))
            assert expected == score, (data, score, expected)
        # The final rank code preserves the bitset in R8D.
        assert fast.reg_read(R8) == sum(1 << i for i in states)
    def step(states, mask):
        return states | {s | b for s in states for b in (1, 2, 4, 8, 16)
                         if mask & b and not s & b}
    empty = frozenset({0})
    check(b"", empty)
    queue = deque([empty])
    paths = {empty: b""}
    while queue:
        states = queue.popleft()
        for mask in range(32):
            data = paths[states] + bytes([mask])
            new = step(states, mask)
            check(data, new)
            if new not in paths:
                paths[new] = data
                queue.append(new)
    assert len(paths) == 406
    for i in range(512):
        data = bytes([i & 255]) if i < 256 else rng.randbytes(rng.randrange(1, 22))
        states = empty
        for mask in data:
            states = step(states, mask)
        check(data, states)
    print("PASS 406 reachable coverage states x 32 masks, empty slice and 512 byte sequences")


def unit_state():
    """0.8.1 indexes a per-unit bit mask in both layouts. Keep the native logic."""
    assert bytes.fromhex("4c3b81200800007348488b8118080000") not in dll
    table = 0x300000
    n = 0
    for start, offset in [(0x17c5f40, 0xef20), (0x17c07c0, 0xf1e0)]:
        vm = Uc(UC_ARCH_X86, UC_MODE_64)
        vm.mem_map(start & ~4095, 4096, read | UC_PROT_EXEC)
        vm.mem_write(start, image.get_data(start, 36))
        vm.mem_map(stack & ~4095, 4096)
        vm.mem_write(stack, pack("<Q", done))
        vm.mem_map(base, 0x10000, read)
        vm.mem_map(table, 0x1000, read)
        vm.mem_write(table, bytes(range(256)))
        for length in [0, 1, 25, 123, 256]:
            for key in [*range(256), 256, 2**64-1]:
                # Leave the pointer unmapped for absent entries.
                vm.mem_write(base + offset, pack("<QQ", table if key < length else 0, length))
                for side in [0, 1, 2, 7, 8, 2**64-1]:
                    vm.reg_write(R8, key)
                    out = invoke(vm, start, base, side)
                    expected = (key >> (side & 7)) & 1 if key < length else 0
                    assert (out & 255) == expected
                    n += 1
    print(f"PASS {n} native unit state checks across both layouts including absent entries")


def scores():
    start = 0x22585c0
    stock, fast = machines("score_sum", start, 1127, 0x6b, 712)
    # All scalar literals, including the sign of zero, agree with the host.
    for address, bits in [
        (0x49c9990, 0x80000000), (0x4a669b0, 0x40a00000),
        (0x49c7768, 0x43960000), (0x49b64b0, 0xbf800000),
        (0x49ae850, 0x3f000000),
    ]:
        assert image.get_data(address, 4) == pack("<I", bits)
    for vm in (stock, fast):
        # Map only the constants referenced by this 0.8.1 function.
        vm.mem_map(0x49a0000, 0xd0000, read)
        vm.mem_write(0x49a0000, image.get_data(0x49a0000, 0xd0000))
        vm.mem_map(0x300000, 0x80000, read)
    n = 0
    for count in (1, 2, 3, 4, 5, 7, 8, 9, 15, 16, 24, 25, 80, 114, 118, 123, 128, 255, 1024):
        for i in range(32):
            arrays = []
            for j in range(4):
                width = count + (j % 3 if i % 2 else 0)
                values = [rng.choice([0., 1., 0.12, 0.9, 1e-10, 15., 1e8]) for _ in range(width)]
                if i % 6 == 0:
                    values = [0.] * width
                elif i % 6 == 1:
                    values = [rng.uniform(-20, 20) for _ in range(width)]
                if i % 6 == 2:
                    values[-1] = [float("nan"), float("inf"), -0., 1e-40][j]
                # Force the fast loop, tail, threshold, speculative flag
                # restoration, unequal lengths and alternate control state.
                if i >= 24:
                    values = [0.] * width
                    if j == 0:
                        values[0] = [1., 2., 4.9999995, 5., 5., 6., 5.0000005, 7.][i - 24]
                    if j in [1, 2]:
                        values[-1] = 1. if i >= 28 else 3.4e38
                        if width > 1 and i < 28:
                            values[0] = 3.4e38
                arrays.append(pack("<" + "f"*width, *values))
            for vm in (stock, fast):
                for j, offset in enumerate([0xd38, 0xd20, 0xd50, 0x1068]):
                    loc = 0x300000 + j*0x10000
                    vm.mem_write(base + offset, pack("<QQ", loc, len(arrays[j])//4))
                    vm.mem_write(loc, arrays[j])
                vm.mem_write(base + 0xc30, pack("<QQ", 0x340000, 36 if i & 1 else 0))
                vm.mem_write(0x340084, pack("<f", (i-4)*.1))
            index = 0 if i >= 24 else rng.choice([0, count-1, rng.randrange(count)])
            for rounding in [0, 0x2000, 0x4000, 0x6000]:
                results = []
                for vm in (stock, fast):
                    vm.reg_write(CSR, (0x1f00 if i >= 28 else 0x1f80) | rounding | (i & 0x1f))
                    vm.reg_write(SI, 0x1234)
                    vm.reg_write(X6, 0xabc)
                    invoke(vm, start, base, index)
                    assert vm.reg_read(SI) == 0x1234 and vm.reg_read(X6) == 0xabc
                    results.append((vm.reg_read(X0) & 0xffffffff, vm.reg_read(CSR)))
                assert results[0] == results[1], (count, index, i, results)
                n += 1
    # C must be bounds checked even if its reduction would be skipped.
    for index in (0, 1, 3, 7, 31):
        for vm in (stock, fast):
            vm.mem_write(base + 0xd50, pack("<QQ", 0, index))
            vm.mem_write(0x300000 + index * 4, pack("<f", 8.0))
            vm.reg_write(CSR, 0x1f80)
            invoke(vm, start, base, index, 0x2258a13)
    print("PASS 5 out-of-range score checks")
    print(f"PASS {n} draft scores and FP status comparisons across four rounding modes")

    # When the fourth score array is absent, the host uses an additional
    # statistics routine. Exercise its standard path using the actual body.
    from unicorn.x86_const import (
        UC_X86_REG_XMM7 as X7, UC_X86_REG_XMM8 as X8, UC_X86_REG_XMM9 as X9,
        UC_X86_REG_XMM10 as X10, UC_X86_REG_XMM11 as X11,
    )
    for vm in (stock, fast):
        vm.mem_map(0x2249000, 4096, read | UC_PROT_EXEC)
        vm.mem_write(0x2249500, image.get_data(0x2249500, 0x3f9))
        vm.mem_write(base + 0x1068, pack("<QQ", 0, 0))
        vm.mem_write(base + 0xc30, pack("<QQ", 0, 0))
    fallback_rng = random.Random(160)
    n = 0
    sentinels = {k: fallback_rng.getrandbits(128) for k in (X6, X7, X8, X9, X10, X11)}
    sentinels[SI] = fallback_rng.getrandbits(64)
    for length in (1, 3, 4, 7, 9, 13, 30, 64, 123, 124, 257):
        for mode in range(16):
            index = fallback_rng.randrange(length)
            for j, off in enumerate((0xd38, 0xd20, 0xd50, 0x8, 0x20, 0xdf8, 0xe10)):
                count = length + (mode & 1 if j == 2 else 0)
                if j >= 5 and mode & 2:
                    count = 0
                loc = 0x300000 + j * 0x10000 if count else 0
                fs = [fallback_rng.uniform(-1, 10) for _ in range(count)]
                if j == 0:
                    fs[index] = 2 if mode & 4 else 12
                if j in (1, 2) and mode & 8:
                    fs[-1] = [float("inf"), float("nan")][j-1]
                for vm in (stock, fast):
                    vm.mem_write(base + off, pack("<QQ", loc, count))
                    if count:
                        vm.mem_write(loc, pack(f"<{count}f", *fs))
            for rounding in (0, 0x2000, 0x4000, 0x6000):
                results = []
                for vm in (stock, fast):
                    vm.reg_write(CSR, 0x1f80 | rounding | (mode << 2 & 0x3f))
                    for reg, val in sentinels.items():
                        vm.reg_write(reg, val)
                    invoke(vm, start, base, index)
                    assert all(vm.reg_read(reg) == val for reg, val in sentinels.items())
                    results.append((vm.reg_read(X0) & 0xffffffff, vm.reg_read(CSR)))
                assert results[0] == results[1], (length, mode, index, rounding, results)
                n += 1
    print(f"PASS {n} fallback scores including preservation of XMM6 through XMM11")


def nearby():
    """Compare 0.8.1's native five-cell scan with a model of sparse ID resolution."""
    from unicorn.x86_const import (
        UC_X86_REG_RBX as BX, UC_X86_REG_RBP as BP, UC_X86_REG_R9 as R9,
        UC_X86_REG_R10 as R10, UC_X86_REG_R11 as R11,
    )
    from struct import unpack
    assert bytes.fromhex("48897de04c896dd04c899d700100004c") not in dll
    start, end, bad = 0x1e71f3d, 0x1e72130, 0x1e72722
    grid, ids, sparse, dense = 0x300000, 0x400000, 0x500000, 0x600000
    mask, u32 = 2**64-1, 2**32-1
    rng = random.Random(1603)
    # Four packed offsets and one immediate per axis.
    assert image.get_data(0x1e71ddb, 14) == bytes.fromhex("0f28351e1fd1020f283d271fd102")
    assert image.get_data(0x1e71ecf, 22) == bytes.fromhex(
        "0f297520c74530000000000f297d00c7451001000000"
    )
    xs = image.get_data(0x4b83d00, 16) + pack("<i", 0)
    ys = image.get_data(0x4b83d10, 16) + pack("<i", 1)
    offsets = list(zip(unpack("<5i", xs), unpack("<5i", ys)))
    assert offsets == [(0, 0), (-1, 0), (0, -1), (1, 0), (0, 1)]
    vm = Uc(UC_ARCH_X86, UC_MODE_64)
    vm.mem_map(0x1e71000, 0x2000, read | UC_PROT_EXEC)
    vm.mem_write(start, image.get_data(start, end-start))
    vm.mem_map(stack & ~4095, 4096)
    vm.mem_map(grid, 0x6000, read)
    vm.mem_map(ids, 0x1000, read)
    vm.mem_map(sparse, 0x1000, read)
    vm.mem_map(dense, 0x28000, read)
    frame = stack - 8
    vm.mem_write(frame, ys)
    vm.mem_write(frame + 0x20, xs)
    vm.mem_write(frame + 0x150, pack("<Q", grid))
    vm.mem_write(frame + 0x198, pack("<Q", sparse))
    n = 0

    def check(x, y, ux, uy, limit, units, cells):
        nonlocal n
        # Deliberately reverse storage order. Two extra sparse keys model an
        # empty slot and a slot pointing exactly past the dense array.
        count = len(units)
        slots = list(reversed(range(count))) + [u32, count]
        vm.mem_write(sparse, pack(f"<{len(slots)}I", *slots))
        for uid, (tx, ty, state) in enumerate(units):
            address = dense + slots[uid] * 0x7c0
            vm.mem_write(address, pack("<QQ", tx, ty))
            vm.mem_write(address + 0x378, pack("<I", state))
        vm.mem_write(frame + 0xf8, pack("<3Q", uy, ux, mask))
        vm.mem_write(frame + 0x148, pack("<Q", 0))
        best, chosen, stop = limit, mask, end
        for i, (dx, dy) in enumerate(offsets):
            a, b = (x+dx) & u32, (y+dy) & u32
            if a >= 30 or b >= 30:
                continue
            row = cells[i]
            ptr = ids + 0x1000 - 0x280*i - 8*len(row) if row else 0
            vm.mem_write(grid + 24*(a+30*b) + 8, pack("<QQ", ptr, len(row)))
            if row:
                vm.mem_write(ptr, pack(f"<{len(row)}Q", *row))
            for uid in row:
                if uid == 77:
                    continue
                if uid >= count:
                    stop = bad
                    break
                tx, ty, state = units[uid]
                d2 = ((tx-ux)**2 + (ty-uy)**2) & mask
                if state == 3 and d2 < best:
                    best, chosen = d2, uid
            if stop == bad:
                break
        for reg, val in [(BP, frame), (SP, frame-128), (AX, grid), (CX, x), (R8, y),
                         (DX, limit), (BX, 77), (R9, len(slots)), (R10, count), (R11, dense)]:
            vm.reg_write(reg, val)
        vm.emu_start(start, stop, count=60000)
        assert vm.reg_read(IP) == stop and vm.reg_read(DX) == best
        assert vm.mem_read(frame + 0x108, 8) == pack("<Q", chosen)
        assert vm.mem_read(frame + 0x148, 8) == pack("<Q", int(chosen != mask))
        n += 1

    # The self ID is absent from the table. Ineligible unit 0 is closest.
    # Tied eligible candidates must be visited in their original order.
    coords = list(range(31)) + [31, u32, u32-1, 1 << 32, mask]
    units = [(4,4,2), (3,4,3), (5,4,3), (4,5,3), (4,3,3)]
    cells = [[77,0,1,2], [3], [4], [2], [1]]
    for x in coords:
        for y in coords:
            check(x,y,4,4,2,units,cells)
    check(1,1,4,4,1,units,cells)
    check(0,0,0,0,mask,[],[[]]*5)
    check(15,15,0,0,0,units,[[77]*64]*5)
    for j in range(5):
        for key in (len(units), len(units)+1, len(units)+2, u32, mask):
            trial = [list(row) for row in cells]
            trial[j].append(key)
            check(15,15,4,4,2,units,trial)
    for _ in range(1500):
        x, y = rng.randrange(30), rng.randrange(30)
        m = rng.choice((16, 32, 64))
        units = [(rng.getrandbits(m), rng.getrandbits(m), rng.choice((0,1,2,3,3,4)))
                 for _ in range(rng.randint(1, 80))]
        cells = [rng.choices(range(len(units)), k=rng.randrange(20)) for _ in range(5)]
        check(x,y,rng.getrandbits(m),rng.getrandbits(m),rng.getrandbits(64),units,cells)
    print(f"PASS {n} native nearby scans including ties, edges, state filters and invalid IDs")


if __name__ == "__main__":
    nearby()
    coverage()
    unit_state()
    scores()
