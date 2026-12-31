// 0.8.1 has already checked the index in A and B. The incoming values are
// R8 = A, RAX = len(A), R9 = len(B), XMM1 = A[index]. All arrays stay
// immutable until the game uses the three totals to finish this score.
// The original Win64 frame has 32 bytes of unused outgoing argument space.
.section .rdata,"dr"
.globl tfm2_score_sum
tfm2_score_sum:
    mov r10, [rcx + 0xd20]
    cmp rax, r9
    jne .Lseparate
    cmp rax, [rcx + 0xd58]
    jne .Lseparate
    // A trap must occur in the game's scalar operation order. Only
    // overlap independent sums while all six FP exceptions are masked.
    stmxcsr [rsp]
    mov esi, [rsp]
    and esi, 0x1f80
    cmp esi, 0x1f80
    jne .Lseparate

    mov r11, [rcx + 0xd50]
    movss xmm0, [rip + .LminusZero]
    movaps xmm2, xmm0
    movaps xmm10, xmm0
    xor esi, esi
    // Each stream has one accumulator. Even a partial block is added
    // left to right, starting at -0.0, using scalar single precision.
    mov r9, rax
    and r9, -4
    je .Ltail
.Lblock:
    addss xmm0, [r8 + rsi*4]
    addss xmm2, [r10 + rsi*4]
    addss xmm10, [r11 + rsi*4]
    addss xmm0, [r8 + rsi*4 + 4]
    addss xmm2, [r10 + rsi*4 + 4]
    addss xmm10, [r11 + rsi*4 + 4]
    addss xmm0, [r8 + rsi*4 + 8]
    addss xmm2, [r10 + rsi*4 + 8]
    addss xmm10, [r11 + rsi*4 + 8]
    addss xmm0, [r8 + rsi*4 + 12]
    addss xmm2, [r10 + rsi*4 + 12]
    addss xmm10, [r11 + rsi*4 + 12]
    add rsi, 4
    cmp rsi, r9
    jb .Lblock
    cmp rsi, rax
    je .Ltotals
.Ltail:
    addss xmm0, [r8 + rsi*4]
    addss xmm2, [r10 + rsi*4]
    addss xmm10, [r11 + rsi*4]
    inc rsi
    cmp rsi, rax
    jb .Ltail
.Ltotals:
    ucomiss xmm0, [rip + .Lfive]
    jb .Lrestore
    divss xmm2, xmm0
    mov esi, 1
    jmp .Lscore

.Lrestore:
    // Below the threshold (or unordered), the game skips B and C.
    // Discard their FP status and recompute only A to reproduce its flags.
    ldmxcsr [rsp]
    mov r9, rax
.Lseparate:
    movss xmm0, [rip + .LminusZero]
    xor esi, esi
.LsumA:
    addss xmm0, [r8 + rsi*4]
    inc rsi
    cmp rsi, rax
    jb .LsumA
    xorps xmm2, xmm2
    ucomiss xmm0, [rip + .Lfive]
    jb .LcheckC
    movss xmm2, [rip + .LminusZero]
    xor esi, esi
.LsumB:
    addss xmm2, [r10 + rsi*4]
    inc rsi
    cmp rsi, r9
    jb .LsumB
    divss xmm2, xmm0
.LcheckC:
    mov r9, [rcx + 0xd58]
    cmp rdx, r9
    // Preserve the original bounds error path for an invalid C index.
    .byte 0x0f, 0x83
    .long 0x2258a13 - (0x225862b + (. - tfm2_score_sum) + 4)
    mov r11, [rcx + 0xd50]
    xor esi, esi

.Lscore:
    // Keep the original arithmetic order. A second reduction of A uses
    // the same initial bits, rounding mode, input and order as the first.
    movss [rsp + 8], xmm0
    movss xmm0, [r10 + rdx*4]
    divss xmm0, xmm1
    subss xmm0, xmm2
    movss xmm2, [rip + .Lfive]
    addss xmm2, xmm1
    movaps xmm7, xmm1
    divss xmm7, xmm2
    mulss xmm0, xmm7
    movss xmm2, [rsp + 8]
    divss xmm0, [rip + .Lscale]
    movss xmm8, [rip + .LminusOne]
    movss xmm9, [r11 + rdx*4]
    ucomiss xmm2, [rip + .Lfive]
    jb .Ldefault
    test esi, esi
    jne .Ldivide
    movss xmm10, [rip + .LminusZero]
.LsumC:
    addss xmm10, [r11 + rsi*4]
    inc rsi
    cmp rsi, r9
    jb .LsumC
.Ldivide:
    divss xmm10, xmm2
    jmp .Lresume
.Ldefault:
    movss xmm10, [rip + .Lhalf]
    jmp .Lresume

    // Bit patterns verified against the game's read-only constants.
.LminusZero: .long 0x80000000
.Lfive:      .long 0x40a00000
.Lscale:     .long 0x43960000
.LminusOne:  .long 0xbf800000
.Lhalf:      .long 0x3f000000
    .org tfm2_score_sum + 712, 0x90
.Lresume:
