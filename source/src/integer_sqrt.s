// Positive i64 input in RCX. The verified prologue reserves 56 bytes.
// Preserve the caller's FP state, including status flags and exception masks.
.section .rdata,"dr"
.globl tfm2_integer_sqrt
tfm2_integer_sqrt:
    stmxcsr [rsp + 0x28]
    // A positive integer square root can only raise inexact precision.
    test byte ptr [rsp + 0x29], 0x10
    je .Lmask_precision
.Lcompute:
    pxor xmm0, xmm0
    cvtsi2sd xmm0, rcx
    sqrtsd xmm0, xmm0
    cvttsd2si rax, xmm0
    ldmxcsr [rsp + 0x28]

    // The rounded estimate is within one integer for every positive i64.
    // Compare both squares as unsigned integers for an exact floor.
    lea r8, [rax + 1]
    mov r9, rax
    imul r8, r8
    imul r9, r9
    xor r10d, r10d
    cmp rcx, r8
    setae r10b
    cmp rcx, r9
    sbb r10, 0
    add rax, r10
    add rsp, 0x38
    ret

.Lmask_precision:
    mov dword ptr [rsp + 0x30], 0x1f80
    ldmxcsr [rsp + 0x30]
    jmp .Lcompute
