// The game handles zero and negative inputs before entering this path.
// Save the caller's MXCSR, including exception flags and rounding mode.
.section .rdata,"dr"
.globl tfm2_integer_sqrt
tfm2_integer_sqrt:
    stmxcsr [rsp + 0x28]
    test byte ptr [rsp + 0x29], 0x10
    je .Lmask_precision
    // Only inexact precision can be raised here. If masked and already
    // sticky, no FP state can change. SSE instructions below preserve ZF.
    test byte ptr [rsp + 0x28], 0x20
.Lcompute:
    pxor xmm0, xmm0
    cvtsi2sd xmm0, rcx
    sqrtsd xmm0, xmm0
    cvttsd2si rax, xmm0
    jne .Lcorrect
    ldmxcsr [rsp + 0x28]
.Lcorrect:
    // The rounded estimate q differs from floor(sqrt(n)) by at most one.
    // Subtract when n < q*q and add when n >= (q+1)*(q+1).
    // Both estimates and the corrected root of a positive i64 fit in u32.
    lea r8, [rax + 1]
    mov r9, rax
    imul r8, r8
    imul r9, r9
    cmp rcx, r9
    sbb eax, 0
    cmp rcx, r8
    sbb eax, -1
    add rsp, 0x38
    ret
.Lmask_precision:
    // Arrive with ZF set. Preserve it so we always restore MXCSR here.
    mov dword ptr [rsp + 0x30], 0x1f80
    ldmxcsr [rsp + 0x30]
    jmp .Lcompute
    .org tfm2_integer_sqrt + 90, 0x90
