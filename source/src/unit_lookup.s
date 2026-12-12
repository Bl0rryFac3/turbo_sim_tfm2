// Copied over the body of the verified game's indexed unit getter, after it
// constructs its iterator. Its Win64 prologue and epilogue stay in place.
.section .rdata,"dr"
.globl tfm2_unit_lookup
tfm2_unit_lookup:
    lea rbx, [rbp - 0x40]
    cmp qword ptr [rbx], 0
    jne .Literate

    // Without an overlay the native iterator just returns successive 0x788
    // byte records between begin and end. A Rust slice fits in isize::MAX.
    imul rdx, rsi, 0x788
    jo .Labsent
    mov rax, [rbx + 8]
    add rax, rdx
    jc .Labsent
    cmp rax, [rbx + 0x10]
    jb .Lreturn
.Labsent:
    xor eax, eax
    jmp .Lreturn

    // Overlay iteration can hide or replace entries. Preserve native order.
.Literate:
    mov rcx, rbx
    .byte 0xe8
    .long 0x1befb10 - (0x3bbee39 + (. - tfm2_unit_lookup) + 4)
    test rax, rax
    je .Lreturn
    sub rsi, 1
    jae .Literate
    .org tfm2_unit_lookup + 58, 0x90
.Lreturn:
