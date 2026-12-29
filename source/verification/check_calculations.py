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

assert __debug__
game, dll = [Path(s).read_bytes() for s in sys.argv[1:]]
assert sha256(game).hexdigest() == "7aa5b1308f7527b7de09196ef351a5552546084d93130f5af46eb0f6f779c794"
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
    start = 0x169fdd0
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
    start, invalid = 0x1c02aa0, 0x1c02b0e
    stock, fast = machines("unit_state", start, 132, 4, 99)
    table, units = 0x300000, 0x400000
    for vm in (stock, fast):
        vm.mem_map(table, 4096, read)
        vm.mem_map(units, 0x80000, read)
    n = 0
    for length in [0, 1, 25, 123, 256]:
        for key in [0, 1, max(0, length-1), length, 2**64-1]:
            for slot in [0, 1, 25, 255, 0xfffffffe, 0xffffffff]:
                for count in [0, 25, 256, 2**32 if slot == 0xffffffff else 10]:
                    for side in [0, 1, 2, 2**64-1]:
                        for value in [0, 1, 2**63]:
                            hit = key < length and slot != 0xffffffff and slot < count
                            stop = invalid if hit and side > 1 else done
                            results = []
                            for vm in (stock, fast):
                                vm.mem_write(base + 0x800, pack("<5Q", units if hit else 0,
                                             count, 0, table if key < length else 0, length))
                                if key < length:
                                    vm.mem_write(table + 4*key, pack("<I", slot))
                                if hit and side < 2:
                                    vm.mem_write(units + slot*0x788 + 0x80 + side*24, pack("<Q", value))
                                vm.reg_write(R8, key)
                                out = invoke(vm, start, base, side, stop)
                                if stop == done:
                                    assert (out & 255) == int(hit and value == 0)
                                results.append((out, vm.reg_read(R8), vm.reg_read(SP), vm.reg_read(CX)))
                            assert results[0] == results[1]
                            n += 1
    print(f"PASS {n} unit state checks including invalid sides, sparse and missing units")


def scores():
    start = 0x16a9a00
    stock, fast = machines("score_sum", start, 1127, 0x6b, 712)
    # All scalar literals, including the sign of zero, agree with the host.
    for address, bits in [
        (0x47b14d0, 0x80000000), (0x4846e20, 0x40a00000),
        (0x47af808, 0x43960000), (0x479e3f0, 0xbf800000),
        (0x4796790, 0x3f000000),
    ]:
        assert image.get_data(address, 4) == pack("<I", bits)
    for vm in (stock, fast):
        # Map only the constants referenced by this 0.8.0 function.
        vm.mem_map(0x4760000, 0x1a0000, read)
        vm.mem_write(0x4760000, image.get_data(0x4760000, 0x1a0000))
        vm.mem_map(0x300000, 0x50000, read)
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
            invoke(vm, start, base, index, 0x16a9e53)
    print("PASS 5 out-of-range score checks")
    print(f"PASS {n} draft scores and FP status comparisons across four rounding modes")


def nearby():
    """Use the host's five-cell ordering, then check against a separate model."""
    from unicorn.x86_const import (
        UC_X86_REG_RBX as BX, UC_X86_REG_RBP as BP, UC_X86_REG_RDI as DI,
        UC_X86_REG_R11 as R11, UC_X86_REG_R12 as R12, UC_X86_REG_R13 as R13,
        UC_X86_REG_R14 as R14, UC_X86_REG_R15 as R15,
    )
    from struct import unpack
    start, end, bad = 0x1c05b99, 0x1c05dd0, 0x1c0638a
    grid, ids, positions = 0x300000, 0x400000, 0x500000
    mask, u32 = 2**64-1, 2**32-1
    rng = random.Random(1603)
    # The last offsets are immediates just before the scan.
    assert image.get_data(0x1c05a62, 14) == bytes.fromhex("0f283557f4d4020f283d60f4d402")
    assert image.get_data(0x1c05b32, 34) == bytes.fromhex(
        "0f29b510010000c78520010000000000000f29bdf0000000c7850001000001000000"
    )
    xs = image.get_data(0x1c05a69+0x2d4f457, 16) + pack("<i", 0)
    ys = image.get_data(0x1c05a70+0x2d4f460, 16) + pack("<i", 1)
    offsets = list(zip(unpack("<5i", xs), unpack("<5i", ys)))
    assert offsets == [(0, 0), (-1, 0), (0, -1), (1, 0), (0, 1)]
    host, fast = machines("nearby", start, end-start, 0, end-start)
    for vm in (host, fast):
        vm.mem_map(bad & ~4095, 4096, read | UC_PROT_EXEC)
        vm.mem_map(grid, 0x6000, read)
        vm.mem_map(ids, 0x1000, read)
        vm.mem_map(positions, 0x3000, read)
    preserved = {BP: stack, SP: stack-128, DI: 88, R13: 0x12345, SI: 19,
                 R12: 0x12345678, R14: positions, R15: 77, X6: 0x1357, CSR: 0x1fa0}

    def check(x, y, ux, uy, limit, units, cells):
        table = bytearray()
        for item in units:
            table.extend(pack("<3Q", *item))
        frame = bytearray(0x240)
        def field(disp, num):
            frame[64+disp:72+disp] = pack("<Q", num)
        field(-40, grid)
        field(0x1b0, y)
        field(0x1a8, ux)
        field(0x198, uy)
        field(0x20, 123)
        field(0x28, 456)
        frame[64+0x110:64+0x124] = xs
        frame[64+0xf0:64+0x104] = ys
        best, flag, px, py, invalid = limit, 0, 123, 456, None
        for i, (dx, dy) in enumerate(offsets):
            a, b = (x+dx) & u32, (y+dy) & u32
            if a >= 30 or b >= 30:
                continue
            row = cells[i]
            ptr = ids+0x1000-256*i-4*len(row) if row else 0
            for vm in (host, fast):
                vm.mem_write(grid+24*(a+30*b)+8, pack("<QQ", ptr, len(row)))
                if row:
                    vm.mem_write(ptr, pack(f"<{len(row)}I", *row))
            host_di = preserved[DI]
            for idx in row:
                if idx >= len(units):
                    invalid = idx
                    break
                uid, tx, ty = units[idx]
                d2 = ((tx-ux)**2 + (ty-uy)**2) & mask
                if uid != 77:
                    host_di = uy
                if uid != 77 and d2 < best:
                    best, px, py = d2, tx, ty
                    flag = (((tx-ux)**2 & mask) & ~255) | 1
            if invalid is not None:
                break
        stop = bad if invalid is not None else end
        results = []
        for vm in (host, fast):
            for reg, val in preserved.items():
                vm.reg_write(reg, val)
            vm.reg_write(BX, len(units))
            vm.reg_write(R11, x)
            vm.reg_write(DX, limit)
            vm.mem_write(stack-64, bytes(frame))
            if table:
                vm.mem_write(positions, bytes(table))
            vm.emu_start(start, stop, count=60000)
            assert vm.reg_read(IP) == stop and vm.reg_read(BX) == len(units)
            # The non-returning bounds handler uses RCX and RBX. At that
            # branch only, the host still has its Y scratch value in RDI
            # after a non-self candidate. The mod already restored RDI.
            expected = preserved.copy()
            if invalid is not None and vm is host:
                expected[DI] = host_di
            assert all(vm.reg_read(k) == v for k, v in expected.items())
            assert vm.reg_read(DX) == best
            if invalid is not None:
                assert vm.reg_read(CX) == invalid
            assert unpack("<Q", vm.mem_read(stack+0x158, 8))[0] == flag
            assert unpack("<2Q", vm.mem_read(stack+0x20, 16)) == (px, py)
            results.append(vm.mem_read(stack-64, len(frame)))
        assert results[0] == results[1]

    # Each valid origin, wrapped edges and just-outside coordinates. First
    # strictly closer entry wins, with a self entry preceding the tie.
    coords = list(range(31)) + [31, u32, u32-1, 1 << 32, mask]
    units = [(77,4,4),(1,3,4),(2,5,4),(3,4,5),(4,4,3)]
    cells = [[0,1,2],[3],[4],[2],[1]]
    for x in coords:
        for y in coords:
            check(x,y,4,4,2,units,cells)
    check(1,1,4,4,1,units,cells)
    check(0,0,0,0,mask,[],[[]]*5)
    check(15,15,0,0,0,units,[[0]*64]*5)
    for j in range(5):
        for index in (len(units), u32):
            trial = [list(row) for row in cells]
            trial[j].append(index)
            check(15,15,4,4,2,units,trial)
    for _ in range(1500):
        x, y = rng.randrange(30), rng.randrange(30)
        m = rng.choice((16, 32, 64))
        units = [(rng.randrange(80),rng.getrandbits(m),rng.getrandbits(m))
                 for _ in range(rng.randint(1, 80))]
        cells = [rng.choices(range(len(units)), k=rng.randrange(20)) for _ in range(5)]
        check(x,y,rng.getrandbits(m),rng.getrandbits(m),rng.getrandbits(64),units,cells)
    print(f"PASS {len(coords)**2+1513} nearby scans including ties, edges and invalid IDs")


if __name__ == "__main__":
    nearby()
    coverage()
    unit_state()
    scores()
