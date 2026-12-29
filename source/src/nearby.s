// Five adjacent cells, scanned in the game's order. The host initialized the
// best squared distance in RDX and cleared the result at RBP+0x158.
.section .rdata,"dr"
.globl tfm2_nearby
tfm2_nearby:
    mov [rbp - 0x20], rdi
    mov [rbp - 0x30], r13
    mov [rbp + 0x170], r11
    mov [rbp - 0x18], r14
    // Interior queries need only two range checks. Their five cell
    // displacements in a 30-wide grid are 0, -1, -30, +1, +30.
    lea ecx, [r11 - 1]
    cmp ecx, 27
    ja .Lnear_boundary
    mov eax, [rbp + 0x1b0]
    lea ecx, [rax - 1]
    cmp ecx, 27
    ja .Lnear_boundary
    imul eax, eax, 30
    add eax, r11d
    imul rax, rax, 24
    add rax, [rbp - 0x28]
    movabs r10, 0x1e01e2ff00
.Lnear_interior:
    movsx rcx, r10b
    imul rcx, rcx, 24
    add rcx, rax
    shr r10, 8
.Lnear_cell:
    mov rdi, [rcx + 16]
    test rdi, rdi
    jz .Lnear_next
    mov r11, [rcx + 8]
    lea rdi, [r11 + rdi*4]
.Lnear_scan:
    mov ecx, [r11]
    cmp rcx, rbx
    jae .Lnear_bad
    lea rcx, [rcx + rcx*2]
    cmp [r14 + rcx*8], r15
    je .Lnear_skip
    mov r13, [r14 + rcx*8 + 8]
    mov r9, [r14 + rcx*8 + 16]
    // Squaring either sign gives the same low 64 bits, even on overflow.
    mov rcx, r13
    mov r8, r9
    sub rcx, [rbp + 0x1a8]
    sub r8, [rbp + 0x198]
    imul rcx, rcx
    imul r8, r8
    add r8, rcx
    cmp r8, rdx
    jae .Lnear_skip
    mov cl, 1
    mov [rbp + 0x158], rcx
    mov [rbp + 0x20], r13
    mov [rbp + 0x28], r9
    mov rdx, r8
.Lnear_skip:
    add r11, 4
    cmp r11, rdi
    jne .Lnear_scan
.Lnear_next:
    // Nonempty packed suffixes are >=30. The edge loop uses indices 1..5.
    cmp r10, 5
    ja .Lnear_interior
    je .Lnear_exit
    test r10, r10
    jne .Lnear_edge
.Lnear_exit:
    mov rdi, [rbp - 0x20]
    mov r13, [rbp - 0x30]
    jmp .Lnear_return
.Lnear_boundary:
    xor r10d, r10d
.Lnear_edge:
    mov ecx, [rbp + r10*4 + 0x110]
    mov eax, [rbp + r10*4 + 0xf0]
    add ecx, [rbp + 0x170]
    add eax, [rbp + 0x1b0]
    inc r10
    cmp ecx, 30
    jae .Lnear_next
    cmp eax, 30
    jae .Lnear_next
    imul eax, eax, 30
    add ecx, eax
    imul rcx, rcx, 24
    add rcx, [rbp - 0x28]
    jmp .Lnear_cell
.Lnear_bad:
    mov rdi, [rbp - 0x20]
    mov r13, [rbp - 0x30]
    jmp .Lnear_bounds
    .org tfm2_nearby + 567, 0x90
.Lnear_return:
    .set .Lnear_bounds, .Lnear_return + 0x5ba
