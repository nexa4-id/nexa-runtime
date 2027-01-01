; Nexa direct x64 value runtime. No external symbols or relocations.
; r12 = heap, r13 = roots, r14 = frame, r15 = next free value.
; Each stack/collection entry is (payload, tag). The heap has 512 1 KiB cells.
; Tags: integer 0, boolean 1, double 2, text 3, array 4, map 5.
option casemap:none
.code
entrypoint MACRO symbol
PUBLIC symbol
symbol LABEL NEAR
ENDM

; Called by a jump. RAX points to the three Windows IAT slots or is zero on Linux.
entrypoint nx_init
    and rsp,-16
    mov ecx,161
probe_page:
    sub rsp,4096
    mov byte ptr [rsp],0
    loop probe_page
    lea r12,[rsp+4096]
    mov [r12-16],rax
    lea r13,[r12+524288]
    mov r15,r13
    mov rdi,r12
    xor eax,eax
    mov ecx,65536
    rep stosq
    jmp user_code

entrypoint nx_fail
    mov edi,1
    jmp terminate
entrypoint nx_done
    xor edi,edi
terminate:
    mov rax,[r12-16]
    test rax,rax
    jz linux_exit
    mov ecx,edi
    and rsp,-16
    sub rsp,32
    call qword ptr [rax+16]
linux_exit:
    mov eax,60
    syscall
    ud2

entrypoint nx_frame
    shl ecx,4
    mov r14,r15
    sub r14,rcx
    lea rdx,[r14+1024]
    lea rax,[r13+129024]
    cmp rdx,rax
    ja nx_fail
    mov rdi,r15
    mov r15,rdx
    mov rcx,rdx
    sub rcx,rdi
    shr ecx,3
    xor eax,eax
    rep stosq
    ret
entrypoint nx_retval
    movdqu xmm0,[r15-16]
    movdqu [r14],xmm0
    lea r15,[r14+16]
    ret
entrypoint nx_load
    shl ecx,4
    mov rdx,[r14+rcx+8]
    mov rax,[r14+rcx]
    jmp push_value
entrypoint nx_store
    shl ecx,4
    sub r15,16
    movdqu xmm0,[r15]
    movdqu [r14+rcx],xmm0
    ret
entrypoint nx_int
    xor edx,edx
    jmp push_value
entrypoint nx_bool
    mov edx,1
    jmp push_value
entrypoint nx_float
    cvtsi2sd xmm0,rax
    cvtsi2sd xmm1,rcx
    divsd xmm0,xmm1
push_double:
    movq rax,xmm0
    mov rdx,rax
    shr rdx,52
    and edx,2047
    cmp edx,2047
    je nx_fail
    mov edx,2
push_value:
    lea rcx,[r13+131072]
    cmp r15,rcx
    jae nx_fail
    mov [r15],rax
    mov [r15+8],rdx
    add r15,16
    ret

; Trace all occupied frame slots including caller temporaries. Mark before
; descending so self-references terminate. Depth is bounded by heap cells.
trace_range:
    cmp rsi,rdi
    jae traced
    cmp qword ptr [rsi+8],3
    jb trace_next
    mov rax,[rsi]
    cmp byte ptr [rax],2
    je trace_next
    mov byte ptr [rax],2
    cmp qword ptr [rsi+8],3
    je trace_next
    push rsi
    push rdi
    mov rdi,[rax+8]
    shl rdi,4
    lea rsi,[rax+16]
    add rdi,rsi
    call trace_range
    pop rdi
    pop rsi
trace_next:
    add rsi,16
    jmp trace_range
traced:
    ret
collect:
    mov rsi,r13
    mov rdi,r15
    call trace_range
    mov rsi,r12
    xor eax,eax
sweep:
    cmp byte ptr [rsi],0
    je sweep_next
    dec byte ptr [rsi]
    jnz sweep_next
    inc eax
sweep_next:
    add rsi,1024
    cmp rsi,r13
    jb sweep
    ret
entrypoint nx_gc
    call collect
    jmp nx_int
; Preserve input registers. All live references remain on the root stack.
allocate:
    push rdi
    push rsi
    push rcx
    push rdx
    xor edx,edx
retry:
    mov rax,r12
scan:
    cmp byte ptr [rax],0
    je found
    add rax,1024
    cmp rax,r13
    jb scan
    test edx,edx
    jnz nx_fail
    call collect
    mov edx,1
    jmp retry
found:
    mov byte ptr [rax],1
    mov qword ptr [rax+8],0
    pop rdx
    pop rcx
    pop rsi
    pop rdi
    ret

entrypoint nx_text
    cmp ecx,1008
    ja nx_fail
    call allocate
    mov [rax+8],rcx
    lea rdi,[rax+16]
    rep movsb
    mov edx,3
    jmp push_value
entrypoint nx_slice
    cmp qword ptr [r15-40],3
    jne nx_fail
    mov rax,[r15-24]
    or rax,[r15-8]
    jnz nx_fail
    mov rsi,[r15-48]
    mov rcx,[r15-16]
    cmp rcx,[rsi+8]
    ja nx_fail
    mov rdx,[r15-32]
    sub rcx,rdx
    jb nx_fail
    lea rsi,[rsi+rdx+16]
    call allocate
    mov [rax+8],rcx
    lea rdi,[rax+16]
    rep movsb
    sub r15,48
    mov edx,3
    jmp push_value
concat:
    cmp qword ptr [r15-8],3
    jne nx_fail
    call allocate
    mov rsi,[r15-32]
    mov rdx,[r15-16]
    mov rcx,[rsi+8]
    mov r8,[rdx+8]
    add r8,rcx
    cmp r8,1008
    ja nx_fail
    mov [rax+8],r8
    lea rdi,[rax+16]
    add rsi,16
    rep movsb
    mov rcx,[rdx+8]
    lea rsi,[rdx+16]
    rep movsb
    sub r15,32
    mov edx,3
    jmp push_value
entrypoint nx_len
    cmp qword ptr [r15-8],3
    jb nx_fail
    mov rax,[r15-16]
    mov rax,[rax+8]
    cmp qword ptr [r15-8],5
    jne length_ready
    shr rax,1
length_ready:
    sub r15,16
    jmp nx_int

entrypoint nx_array
    cmp ecx,63
    ja nx_fail
    call allocate
    mov [rax+8],rcx
    shl ecx,4
    sub r15,rcx
    mov rsi,r15
    lea rdi,[rax+16]
    rep movsb
    mov edx,4
    jmp push_value
entrypoint nx_append
    cmp qword ptr [r15-24],4
    jne nx_fail
    call allocate
    mov rsi,[r15-32]
    mov rcx,[rsi+8]
    cmp rcx,63
    jae nx_fail
    mov [rax+8],rcx
    inc qword ptr [rax+8]
    add rsi,16
    lea rdi,[rax+16]
    shl ecx,1
    rep movsq
    movdqu xmm0,[r15-16]
    movdqu [rdi],xmm0
    sub r15,32
    mov edx,4
    jmp push_value

entrypoint nx_map
    call allocate
    mov edx,5
    jmp push_value
; r8 points at map/key on stack. r9 is byte offset of key or end.
lookup:
    cmp qword ptr [r8+8],5
    jne nx_fail
    cmp qword ptr [r8+24],3
    jne nx_fail
    mov rax,[r8]
    mov r10,[rax+8]
    shl r10,4
    xor r9d,r9d
lookup_loop:
    cmp r9,r10
    je missing
    mov rsi,[rax+r9+16]
    mov rdi,[r8+16]
    mov rcx,[rsi+8]
    cmp rcx,[rdi+8]
    jne next_key
    lea rsi,[rsi+16]
    lea rdi,[rdi+16]
    repe cmpsb
    je present
next_key:
    add r9,32
    jmp lookup_loop
missing:
    xor edx,edx
    ret
present:
    mov edx,1
    ret
entrypoint nx_has
    lea r8,[r15-32]
    call lookup
    mov eax,edx
    sub r15,32
    jmp nx_bool
entrypoint nx_get
    cmp qword ptr [r15-24],4
    jne get_key
    cmp qword ptr [r15-8],0
    jne nx_fail
    mov rax,[r15-32]
    mov r9,[r15-16]
    cmp r9,[rax+8]
    jae nx_fail
    shl r9,4
    movdqu xmm0,[rax+r9+16]
    jmp got
get_key:
    lea r8,[r15-32]
    call lookup
    test edx,edx
    jz nx_fail
    movdqu xmm0,[rax+r9+32]
got:
    sub r15,16
    movdqu [r15-16],xmm0
    ret
entrypoint nx_put
    call allocate
    mov r11,rax
    lea r8,[r15-48]
    call lookup
    lea rsi,[rax+8]
    lea rdi,[r11+8]
    mov rcx,[rax+8]
    lea rcx,[rcx*2+1]
    rep movsq
    mov rax,r11
    jmp set_pair
entrypoint nx_link
    lea r8,[r15-48]
    call lookup
set_pair:
    test edx,edx
    jnz replace_pair
    cmp r9,992
    jae nx_fail
    add qword ptr [rax+8],2
    movdqu xmm0,[r15-32]
    movdqu [rax+r9+16],xmm0
replace_pair:
    movdqu xmm0,[r15-16]
    movdqu [rax+r9+32],xmm0
    sub r15,48
    mov edx,5
    jmp push_value

; Numeric operators use signed checked arithmetic or SSE2 binary64.
as_double:
    cmp qword ptr [rsi+8],2
    je already_double
    cmp qword ptr [rsi+8],0
    jne nx_fail
    cvtsi2sd xmm0,qword ptr [rsi]
    ret
already_double:
    movsd xmm0,qword ptr [rsi]
    ret
pair_double:
    lea rsi,[r15-16]
    call as_double
    movapd xmm1,xmm0
    sub r15,32
    mov rsi,r15
    jmp as_double
entrypoint nx_sqrt
    sub r15,16
    mov rsi,r15
    call as_double
    sqrtsd xmm0,xmm0
    jmp push_double
entrypoint nx_sum
    cmp qword ptr [r15-8],4
    jne nx_fail
    sub r15,16
    mov rsi,[r15]
    mov rcx,[rsi+8]
    add rsi,16
    xor eax,eax
sum_int:
    test rcx,rcx
    jz nx_int
    cmp qword ptr [rsi+8],0
    jne sum_promote
    add rax,[rsi]
    jo nx_fail
    add rsi,16
    dec rcx
    jmp sum_int
sum_promote:
    cvtsi2sd xmm1,rax
sum_fp:
    call as_double
    addsd xmm1,xmm0
    add rsi,16
    dec rcx
    jnz sum_fp
    movapd xmm0,xmm1
    jmp push_double
entrypoint nx_neg
    cmp qword ptr [r15-8],2
    je negate_fp
    cmp qword ptr [r15-8],0
    jne nx_fail
    neg qword ptr [r15-16]
    jo nx_fail
    ret
negate_fp:
    btc qword ptr [r15-16],63
    ret
entrypoint nx_add
    cmp qword ptr [r15-24],3
    je concat
    xor ecx,ecx
    jmp arithmetic
entrypoint nx_sub
    mov ecx,1
    jmp arithmetic
entrypoint nx_mul
    mov ecx,2
    jmp arithmetic
entrypoint nx_div
    mov ecx,3
arithmetic:
    mov rdx,[r15-8]
    or rdx,[r15-24]
    jnz fp_op
    sub r15,32
    mov rax,[r15]
    mov r8,[r15+16]
    test ecx,ecx
    jnz try_sub
    add rax,r8
    jo nx_fail
    jmp nx_int
try_sub:
    cmp ecx,1
    jne try_mul
    sub rax,r8
    jo nx_fail
    jmp nx_int
try_mul:
    cmp ecx,2
    jne divide_int
    imul rax,r8
    jo nx_fail
    jmp nx_int
divide_int:
    test r8,r8
    jz nx_fail
    cmp r8,-1
    jne div_normal
    neg rax
    jo nx_fail
    jmp nx_int
div_normal:
    cqo
    idiv r8
    jmp nx_int
fp_op:
    call pair_double
    test ecx,ecx
    jnz fp_sub
    addsd xmm0,xmm1
    jmp push_double
fp_sub:
    cmp ecx,1
    jne fp_mul
    subsd xmm0,xmm1
    jmp push_double
fp_mul:
    cmp ecx,2
    jne fp_div
    mulsd xmm0,xmm1
    jmp push_double
fp_div:
    divsd xmm0,xmm1
    jmp push_double

entrypoint nx_test
    sub r15,16
    cmp qword ptr [r15+8],2
    ja nx_fail
    mov rax,[r15]
    cmp qword ptr [r15+8],2
    jne integer_truth
    shl rax,1
integer_truth:
    test rax,rax
    ret
; Return a signed ordering value in eax.
entrypoint nx_compare
    mov rcx,[r15-8]
    cmp rcx,[r15-24]
    jne cmp_fp
    cmp ecx,2
    jb cmp_int
    je cmp_fp
    cmp ecx,3
    jne nx_fail
    sub r15,32
    mov rsi,[r15]
    mov rdi,[r15+16]
    mov r8,[rsi+8]
    mov r9,[rdi+8]
    lea rsi,[rsi+16]
    lea rdi,[rdi+16]
    mov rcx,r8
    cmp rcx,r9
    cmova rcx,r9
    test rcx,rcx
    jz cmp_lengths
    repe cmpsb
    jne unsigned_flags
cmp_lengths:
    cmp r8,r9
    jmp unsigned_flags
cmp_int:
    sub r15,32
    mov rax,[r15]
    cmp rax,[r15+16]
    setg al
    setl dl
    jmp ordering
cmp_fp:
    call pair_double
    ucomisd xmm0,xmm1
unsigned_flags:
    seta al
    setb dl
ordering:
    sub al,dl
    movsx eax,al
    ret

; Scalar printing. Format decimal fractions with six places, trimming zeroes.
entrypoint nx_print
    sub r15,16
    mov rax,[r15]
    mov rcx,[r15+8]
    lea rsi,[r12-64]
    mov byte ptr [rsi],10
    cmp ecx,3
    ja nx_fail
    je print_text
    cmp ecx,1
    je print_bool
    cmp ecx,2
    je print_fp
    mov r8,rax
    test rax,rax
    jns digits
    neg rax
    jmp digits
print_bool:
    mov dword ptr [rsi-4],65757274h
    test rax,rax
    jnz true_text
    mov dword ptr [rsi-4],65736c61h
    mov byte ptr [rsi-5],102
    dec rsi
true_text:
    sub rsi,4
    jmp send_buffer
print_text:
    mov rdi,[rax+8]
    lea rsi,[rax+16]
    test rdi,rdi
    jz newline
    call output_bytes
newline:
    lea rsi,[r12-64]
    jmp send_buffer
print_fp:
    mov r8,rax
    btr rax,63
    movq xmm0,rax
    cvttsd2si r9,xmm0
    test r9,r9
    js nx_fail
    cvtsi2sd xmm1,r9
    subsd xmm0,xmm1
    mov eax,1000000
    cvtsi2sd xmm1,eax
    mulsd xmm0,xmm1
    cvtsd2si eax,xmm0
    cmp eax,1000000
    jne fraction
    inc r9
    xor eax,eax
fraction:
    test eax,eax
    jz whole
    mov ecx,6
    mov r10d,10
fraction_digit:
    xor edx,edx
    div r10d
    test edx,edx
    jnz keep_digit
    lea r11,[r12-64]
    cmp rsi,r11
    je skip_zero
keep_digit:
    add dl,48
    dec rsi
    mov [rsi],dl
skip_zero:
    loop fraction_digit
    dec rsi
    mov byte ptr [rsi],46
whole:
    mov rax,r9
digits:
    mov ecx,10
print_digit:
    xor edx,edx
    div rcx
    add dl,48
    dec rsi
    mov [rsi],dl
    test rax,rax
    jnz print_digit
    test r8,r8
    jns send_buffer
    dec rsi
    mov byte ptr [rsi],45
send_buffer:
    lea rdi,[r12-63]
    sub rdi,rsi
output_bytes:
    mov rax,[r12-16]
    test rax,rax
    jz send_linux
    push rbp
    mov rbp,rsp
    and rsp,-16
    sub rsp,64
    mov ecx,-11
    call qword ptr [rax]
    mov rcx,rax
    mov rdx,rsi
    mov r8,rdi
    lea r9,[rsp+48]
    mov qword ptr [rsp+32],0
    mov rax,[r12-16]
    call qword ptr [rax+8]
    test eax,eax
    jz nx_fail
    cmp [rsp+48],edi
    jne nx_fail
    mov rsp,rbp
    pop rbp
    ret
send_linux:
    mov rdx,rdi
    mov edi,1
    mov eax,1
    syscall
    cmp rax,rdx
    jne nx_fail
    ret
user_code LABEL NEAR
END
