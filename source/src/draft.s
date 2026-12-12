// Entered by a CALL in the 0.8.0 server result handler. Keep the frame and
// incoming Win64 arguments intact. The original callee receives the return.
.text
.p2align 4
.globl tfm2_faster_days_draft
tfm2_faster_days_draft:
    movzx eax, byte ptr [rip + TFM2_TURBO_MODE]
    test al, al
    je .Loriginal
    cmp qword ptr [rdx], 3
    jne .Loriginal
    cmp byte ptr [rdx + 0x26b], 0
    jne .Loriginal
    cmp al, 1
    je .Lcheck_match
    cmp al, 2
    jne .Loriginal
    // Smart Turbo keeps the opening and closing decisions with the AI.
    // These two per-set pick lengths come from the 0.8.0 draft job.
    // Only use the shortcut when both teams have one to three picks.
    mov rax, [rdx + 0x88]
    dec rax
    cmp rax, 2
    ja .Loriginal
    mov rax, [rdx + 0xa0]
    dec rax
    cmp rax, 2
    ja .Loriginal

.Lcheck_match:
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

    // A Reporter can cover several teams. The server's team assignment
    // can only protect one, so consult the calendar route for these drafts.
    mov r11, [rbp + 0x23e18]
    cmp byte ptr [r11 + 0x740], 3
    jne .Lmark
    cmp qword ptr [rdx + 0x1b8], 3
    ja .Loriginal
    jmp tfm2_reporter_draft

.Lmark:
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

.p2align 4
.ifndef TFM2_RELAY_EMULATION
.seh_proc tfm2_reporter_draft
.endif
tfm2_reporter_draft:
    sub rsp, 0xb8
    .ifndef TFM2_RELAY_EMULATION
    .seh_stackalloc 0xb8
    .seh_endprologue
    .endif

    // Match the game's route call. The draft job carries the competition
    // type and fixture ID. The teams occupy the two stack arguments.
    mov [rsp + 0x20], rax
    mov [rsp + 0x28], r10
    mov [rsp + 0x30], rcx
    mov [rsp + 0x38], rdx
    mov [rsp + 0x40], r8
    mov [rsp + 0x48], r9
    movaps [rsp + 0x50], xmm0
    movaps [rsp + 0x60], xmm1
    movaps [rsp + 0x70], xmm2
    movaps [rsp + 0x80], xmm3
    movaps [rsp + 0x90], xmm4
    movaps [rsp + 0xa0], xmm5
    mov r8, [rdx + 0x1b8]
    mov r9, [rdx + 0x1c0]
    mov rcx, r11
    mov rdx, [rbp + 0x23e00]
    call qword ptr [rip + TFM2_TURBO_CALENDAR_ROUTE]

    // The original callee still receives the arguments from its call site.
    mov rcx, [rsp + 0x30]
    mov rdx, [rsp + 0x38]
    mov r8, [rsp + 0x40]
    mov r9, [rsp + 0x48]
    movaps xmm0, [rsp + 0x50]
    movaps xmm1, [rsp + 0x60]
    movaps xmm2, [rsp + 0x70]
    movaps xmm3, [rsp + 0x80]
    movaps xmm4, [rsp + 0x90]
    movaps xmm5, [rsp + 0xa0]
    test al, al
    je .Lreporter_full_match
    add rsp, 0xb8
    jmp .Lmark
.Lreporter_full_match:
    add rsp, 0xb8
    jmp .Loriginal
    .ifndef TFM2_RELAY_EMULATION
    .seh_endproc
    .endif
