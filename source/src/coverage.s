// The game already reserved its 0x48-byte frame. RCX points to the bytes
// of allowed slots, RDX is their count. Only the five low bits participate.
// State s is reachable with exactly popcount(s) assignments or unreachable.
// Store those 32 reachability flags in one word, starting with just s=0.
// A transition for slot k maps s -> s+k only if !(s & k). Always shift
// the PREVIOUS word (r9d) so one candidate can only occupy one slot.
.section .rdata,"dr"
.globl tfm2_coverage
tfm2_coverage:
    mov eax, 1
    test rdx, rdx
    je .Lrank
.Lcandidate:
    movzx r8d, byte ptr [rcx]
    mov r9d, eax

    mov r10d, r9d
    and r10d, 0x55555555
    shl r10d, 1
    or r10d, eax
    test r8b, 1
    cmovne eax, r10d

    mov r10d, r9d
    and r10d, 0x33333333
    shl r10d, 2
    or r10d, eax
    test r8b, 2
    cmovne eax, r10d

    mov r10d, r9d
    and r10d, 0x0f0f0f0f
    shl r10d, 4
    or r10d, eax
    test r8b, 4
    cmovne eax, r10d

    mov r10d, r9d
    and r10d, 0x00ff00ff
    shl r10d, 8
    or r10d, eax
    test r8b, 8
    cmovne eax, r10d

    shl r9d, 16
    or r9d, eax
    test r8b, 16
    cmovne eax, r9d

    inc rcx
    dec rdx
    jne .Lcandidate
.Lrank:
    // Each test selects the states with exactly 5, 4, 3, 2 or 1 slots.
    mov r8d, eax
    mov eax, 5
    test r8d, r8d
    js .Lcovered
    dec eax
    test r8d, 0x68808000
    jne .Lcovered
    dec eax
    test r8d, 0x16686880
    jne .Lcovered
    dec eax
    test r8d, 0x01161668
    jne .Lcovered
    xor eax, eax
    test r8d, 0x00010116
    setne al
.Lcovered:
    add rsp, 0x48
    ret
    .org tfm2_coverage + 224, 0x90
