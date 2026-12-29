// Directly test the sparse index sentinel. The game still reads the selected
// unit field and handles missing IDs and invalid sides in its original frame.
.section .rdata,"dr"
.globl tfm2_unit_state
tfm2_unit_state:
    cmp r8, [rcx + 0x820]
    jae .Lmissing
    mov rax, [rcx + 0x818]
    mov eax, [rax + r8*4]
    cmp eax, -1
    je .Lmissing
    mov r8d, 1
    cmp rax, [rcx + 0x808]
    jae .Lnone
    cmp rdx, 1
    ja .Linvalid
    imul rax, rax, 0x788
    add rax, [rcx + 0x800]
    lea rcx, [rdx + rdx*2]
    cmp qword ptr [rax + rcx*8 + 0x80], 0
    sete al
    add rsp, 0x28
    ret
.Lmissing:
    xor r8d, r8d
    xor eax, eax
    add rsp, 0x28
    ret
    .org tfm2_unit_state + 99, 0x90
.Lnone:
    .set .Linvalid, .Lnone + 7
