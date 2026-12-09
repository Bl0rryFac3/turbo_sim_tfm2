// Entered by a CALL in the 0.8.0 server result handler. Keep the frame and
// incoming Win64 arguments intact. The original callee receives the return.
.text
.p2align 4
.globl tfm2_faster_days_draft
tfm2_faster_days_draft:
    cmp qword ptr [rdx], 3
    jne .Loriginal
    cmp byte ptr [rdx + 0x26b], 0
    jne .Loriginal

    // Game database and server state remain on the handler's stack.
    mov r10, [rbp + 0x23e18]
    test r10, r10
    je .Loriginal
    cmp byte ptr [r10 + 0x737], 0
    jne .Loriginal
    mov r10, [rbp + 0x23e00]
    test r10, r10
    je .Loriginal
    cmp qword ptr [r10 + 0xd68], 1
    jne .Loriginal
    cmp byte ptr [r10 + 0x1528], 0
    jne .Loriginal
    cmp byte ptr [r10 + 0x152c], 0
    jne .Loriginal

    // Empty, deleted and padding control bytes all have the top bit set.
    // The map stores 16-byte (player, team) entries before its control bytes.
    mov r11, [r10 + 0xd58]
    cmp r11, 4095
    ja .Loriginal
    mov r10, [r10 + 0xd50]
    test r10, r10
    je .Loriginal
    xor eax, eax
.Lnext:
    test byte ptr [r10 + rax], 0x80
    jz .Loccupied
    inc rax
    cmp rax, r11
    jbe .Lnext
    jmp .Loriginal
.Loccupied:
    neg rax
    shl rax, 4
    // Team IDs are zero-based. The occupied bucket and single-player count
    // establish presence; the unassigned team sentinel is -1.
    mov r11, [r10 + rax - 8]
    cmp r11, -1
    je .Loriginal

    mov rax, [rdx + 0x258]
    cmp rax, -1
    je .Loriginal
    cmp rax, r11
    je .Loriginal
    mov r10, [rdx + 0x260]
    cmp r10, -1
    je .Loriginal
    cmp r10, r11
    je .Loriginal
    cmp rax, r10
    je .Loriginal
    mov byte ptr [rdx + 0x26b], 1
    lock inc qword ptr [rip + TFM2_TURBO_DRAFT_JOBS]

.Loriginal:
    // One call site copies into its preallocated job. The other two call
    // the native helper that allocates and copies a job.
    cmp r8d, 0xa730
    je .Lcopy
    jmp qword ptr [rip + TFM2_TURBO_ORIGINAL_DISPATCH]
.Lcopy:
    jmp qword ptr [rip + TFM2_TURBO_ORIGINAL_COPY]
