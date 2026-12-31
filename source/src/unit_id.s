// 0.8.1 has two specializations of this getter. Both use 0x7c0-byte records.
// Check the missing-ID sentinel directly, then check the dense list.
// The original code at +72 handles the distinct special-unit layouts.
.section .rdata,"dr"
.macro unit_id_getter symbol, base
.globl \symbol
\symbol:
    cmp rdx, [rcx + \base + 32]
    jae 2f
    mov rax, [rcx + \base + 24]
    mov eax, [rax + rdx*4]
    cmp eax, -1
    je 2f
    cmp rax, [rcx + \base + 8]
    jae 2f
    imul rax, rax, 0x7c0
    mov r8d, 1
    add rax, [rcx + \base]
    ret
    .org \symbol + 72, 0x90
2:
.endm
unit_id_getter tfm2_unit_id, 0xede8
unit_id_getter tfm2_unit_id_alt, 0xf0a8
