// 0.8.1 handles index zero and the full overlay iterator separately.
// Here R8 is the exclusive end of the slice and RSI is a nonzero index.
// Reject unsigned indices outside the signed range and all overflow before
// comparing the candidate with the end, even for an empty slice.
.section .rdata,"dr"
.globl tfm2_unit_lookup
tfm2_unit_lookup:
    test rsi, rsi
    js .Llookup_none
    imul r15, rsi, 0x7c0
    jo .Llookup_none
    add r15, [rbp - 0x50]
    jc .Llookup_none
    cmp r15, r8
    jae .Llookup_none
    // Match the successful iterator update and use the game's epilogue.
    lea rax, [r15 + 0x7c0]
    mov [rbp - 0x50], rax
    .byte 0xeb
    .byte 0x3e45780 - (0x3e45703 + (. - tfm2_unit_lookup) + 1)
.Llookup_none:
    .byte 0xeb
    .byte 0x3e4577d - (0x3e45703 + (. - tfm2_unit_lookup) + 1)
    .org tfm2_unit_lookup + 47, 0x90
