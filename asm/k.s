.intel_syntax noprefix

.section .rodata
.align 32
_c0:     .float 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0
_c1:     .int   1, 1, 1, 1, 1, 1, 1, 1

.section .text
.global _z0
.type   _z0, @function

_z0:
    push    rbx
    push    r12
    push    r13
    push    r14

    mov     r8d, esi
    mov     r12, rdx
    mov     rsi, [r12]

    vmovaps ymm9,  [r12 + 64]
    vmovaps ymm11, [r12 + 128]
    vmovaps ymm12, [r12 + 160]

    vbroadcastss ymm13, dword ptr [r12 + 12]

    vxorps  ymm14, ymm14, ymm14
    vmovaps ymm15, [rip + _c0]

    vmovaps ymm8,  [r12 + 32]

    xor     ecx, ecx

.align 32
.L0:
    cmp     ecx, r8d
    jge     .L1

    vcvttps2dq ymm5, ymm8
    vcvtdq2ps  ymm3, ymm5
    vsubps     ymm3, ymm8, ymm3

    vpcmpeqd   ymm1, ymm1, ymm1
    vgatherdps ymm0, [rsi + ymm5 * 4], ymm1

    vmovdqa    ymm4, [rip + _c1]
    vpaddd     ymm5, ymm5, ymm4
    vpcmpeqd   ymm1, ymm1, ymm1
    vgatherdps ymm4, [rsi + ymm5 * 4], ymm1

    vsubps     ymm4, ymm4, ymm0
    vfmadd231ps ymm0, ymm3, ymm4

    vmovaps     ymm6, [r12 + 352]
    vmovaps     ymm7, [r12 + 384]

    vmovaps     ymm1, [r12 + 192]
    vmulps      ymm1, ymm1, ymm0
    vaddps      ymm1, ymm1, ymm6

    vmovaps     ymm6, [r12 + 224]
    vmulps      ymm6, ymm6, ymm0
    vaddps      ymm6, ymm6, ymm7
    vmovaps     ymm7, [r12 + 288]
    vfnmadd231ps ymm6, ymm7, ymm1

    vmovaps     ymm7, [r12 + 256]
    vmulps      ymm7, ymm7, ymm0
    vmovaps     ymm2, [r12 + 320]
    vfnmadd231ps ymm7, ymm2, ymm1

    vmovaps     [r12 + 352], ymm6
    vmovaps     [r12 + 384], ymm7

    vmovaps     ymm0, ymm1

    vmulps  ymm1, ymm0, ymm11
    vmulps  ymm2, ymm0, ymm12

    vhaddps ymm1, ymm1, ymm2
    vhaddps ymm1, ymm1, ymm1

    vextractf128 xmm2, ymm1, 1
    vaddps       xmm1, xmm1, xmm2

    vmovlps [rdi], xmm1

    add     rdi, 8

    vaddps  ymm8, ymm8, ymm9
    vcmpps  ymm5, ymm8, ymm13, 0x0d
    vandps  ymm5, ymm5, ymm13
    vsubps  ymm8, ymm8, ymm5

    inc     ecx
    jmp     .L0

.L1:
    vmovaps [r12 + 32], ymm8

    vzeroupper

    pop     r14
    pop     r13
    pop     r12
    pop     rbx
    ret

.size _z0, . - _z0
