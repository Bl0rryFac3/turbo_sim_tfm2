// Resolve a unit ID through the game's sparse index. A dword load zero-extends
// the index. Check the missing-ID sentinel directly, then check the dense list.
// The original routine at +72 still handles the special unit and absent IDs.
.section .rdata,"dr"
.globl tfm2_unit_id
tfm2_unit_id:
    cmp rdx, [rcx + 0x820]
    jae .Lspecial_unit
    mov rax, [rcx + 0x818]
    mov eax, [rax + rdx*4]
    cmp eax, -1
    je .Lspecial_unit
    cmp rax, [rcx + 0x808]
    jae .Lspecial_unit
    imul rax, rax, 0x788
    mov r8d, 1
    add rax, [rcx + 0x800]
    ret
    .org tfm2_unit_id + 72, 0x90
.Lspecial_unit:
