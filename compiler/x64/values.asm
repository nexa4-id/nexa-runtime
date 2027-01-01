; Nexa direct x64 value runtime. No external symbols or relocations.
; r12 = collector context, r13 = roots, r14 = frame, r15 = next free value.
; Each stack/collection entry is (payload, tag).
; Tags: integer 0, boolean 1, double 2, text 3, array 4, map 5.
option casemap:none
.code
entrypoint MACRO symbol
PUBLIC symbol
symbol LABEL NEAR
ENDM

; Called by a jump. RAX points to the seven Windows IAT slots or is zero on Linux.
entrypoint nx_init
    and rsp,-16
    mov ecx,34
probe_page:
    sub rsp,4096
    mov byte ptr [rsp],0
    loop probe_page
    lea r12,[rsp+4096]
    mov [r12-16],rax
    lea r13,[r12+256]
    mov r15,r13
    mov rdi,r12
    xor eax,eax
    mov ecx,32
    rep stosq
    mov rax,[r12-16]
    test rax,rax
    jz start_user
    sub rsp,32
    call qword ptr [rax+24]
    add rsp,32
    mov [r12+56],rax
start_user:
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

; r12 context: young/old lists, grey stack, remembered maps, allocation
; debt, minor count, full collection flag, process heap, reclaimed count.
; Header offsets from object pointer: -48 remembered link, -40 type,
; -32 grey link, -24 byte size, -16 generation link, -8 flags.
; Allocation wrappers preserve caller registers except rax.
save_regs MACRO
    push rbp
    mov rbp,rsp
    push rbx
    push rcx
    push rdx
    push rsi
    push rdi
    push r8
    push r9
    push r10
    push r11
    and rsp,-16
    sub rsp,32
ENDM
restore_regs MACRO
    lea rsp,[rbp-72]
    pop r11
    pop r10
    pop r9
    pop r8
    pop rdi
    pop rsi
    pop rdx
    pop rcx
    pop rbx
    pop rbp
ENDM
; rcx bytes, zero-filled
raw_alloc:
    save_regs
    mov rbx,[r12-16]
    test rbx,rbx
    jz linux_alloc
    mov r8,rcx
    mov rcx,[r12+56]
    mov edx,8
    call qword ptr [rbx+32]
    test rax,rax
    jz nx_fail
    jmp allocated
linux_alloc:
    mov rsi,rcx
    xor edi,edi
    mov edx,3
    mov r10d,34
    mov r8,-1
    xor r9d,r9d
    mov eax,9
    syscall
    test rax,rax
    js nx_fail
allocated:
    restore_regs
    ret
; rax pointer, rcx size
raw_free:
    save_regs
    mov rbx,[r12-16]
    test rbx,rbx
    jz linux_free
    mov r8,rax
    mov rcx,[r12+56]
    xor edx,edx
    call qword ptr [rbx+40]
    test eax,eax
    jz nx_fail
    jmp freed
linux_free:
    mov rdi,rax
    mov rsi,rcx
    mov eax,11
    syscall
freed:
    restore_regs
    ret

; Minor collections skip old objects. Mutated old maps enter the
; remembered list once and are scanned before their young children age.
trace_range:
    cmp rsi,rdi
    jae traced
    cmp qword ptr [rsi+8],3
    jb trace_next
    mov rax,[rsi]
    test byte ptr [rax-8],1
    jnz trace_next
    cmp byte ptr [r12+48],0
    jne trace_object
    test byte ptr [rax-8],2
    jnz trace_next
trace_object:
    or byte ptr [rax-8],1
    mov rcx,[r12+16]
    mov [rax-32],rcx
    mov [r12+16],rax
trace_next:
    add rsi,16
    jmp trace_range
traced:
    ret
trace_map:
    mov rsi,[rax]
    mov rdi,[rax+16]
    shl rdi,5
    add rdi,rsi
    jmp trace_range
collect:
    mov qword ptr [r12+32],0
    mov qword ptr [r12+64],0
    mov rsi,r13
    mov rdi,r15
    call trace_range
remembered:
    mov rax,[r12+24]
    test rax,rax
    jz drain
    mov rcx,[rax-48]
    mov [r12+24],rcx
    and byte ptr [rax-8],3
    cmp byte ptr [r12+48],0
    jne remembered
    call trace_map
    jmp remembered
drain:
    mov rax,[r12+16]
    test rax,rax
    jz sweep
    mov rcx,[rax-32]
    mov [r12+16],rcx
    cmp byte ptr [rax-40],3
    je drain
    cmp byte ptr [rax-40],5
    je grey_map
    mov rdi,[rax+8]
    shl rdi,4
    lea rsi,[rax+16]
    add rdi,rsi
    call trace_range
    jmp drain
grey_map:
    call trace_map
    jmp drain
sweep:
    mov rbx,[r12]
    mov qword ptr [r12],0
    cmp byte ptr [r12+48],0
    je sweep_loop
    mov qword ptr [r12+40],0
    mov rdi,[r12+8]
    mov qword ptr [r12+8],0
    call sweep_list
sweep_loop:
    mov rdi,rbx
    call sweep_list
    mov rax,[r12+64]
    ret
sweep_list:
    test rdi,rdi
    jz swept
    mov rsi,[rdi-16]
    test byte ptr [rdi-8],1
    jz release_object
    mov byte ptr [rdi-8],2
    mov rax,[r12+8]
    mov [rdi-16],rax
    mov [r12+8],rdi
    jmp sweep_next
release_object:
    cmp byte ptr [rdi-40],5
    jne free_header
    mov rax,[rdi]
    lea rcx,[rdi+24]
    cmp rax,rcx
    jne free_table
    ; Recycle bounded, detached small maps. Do not trace cached blocks.
    cmp qword ptr [r12+88],512
    jae free_header
    mov rax,[r12+80]
    mov [rdi-16],rax
    mov [r12+80],rdi
    inc qword ptr [r12+88]
    inc qword ptr [r12+64]
    jmp sweep_next
free_table:
    mov rcx,[rdi+16]
    shl rcx,5
    call raw_free
free_header:
    mov rcx,[rdi-24]
    lea rax,[rdi-48]
    call raw_free
    inc qword ptr [r12+64]
sweep_next:
    mov rdi,rsi
    jmp sweep_list
swept:
    ret
entrypoint nx_gc
    mov byte ptr [r12+48],1
    call collect
    jmp nx_int

; rcx payload bytes, edx object kind. Keep all inputs rooted through collection.
allocate:
    save_regs
    cmp byte ptr [r12+72],0
    jne allocate_now
    cmp qword ptr [r12+32],262144
    jb allocate_now
    inc qword ptr [r12+40]
    cmp qword ptr [r12+40],8
    setae byte ptr [r12+48]
    push rcx
    push rdx
    call collect
    pop rdx
    pop rcx
allocate_now:
    add rcx,64
    jc nx_fail
    call raw_alloc
    add [r12+32],rcx
    add rax,48
    mov [rax-24],rcx
    mov [rax-40],rdx
    mov rdi,[r12]
    mov [rax-16],rdi
    mov [r12],rax
    restore_regs
    ret

entrypoint nx_text
    mov edx,3
    call allocate
    mov [rax+8],rcx
    lea rdi,[rax+16]
    rep movsb
    jmp push_value
; UTF-8 scalar offsets. Text is validated before literal emission.
skip_chars:
    test rcx,rcx
    jz skip_done
    cmp rsi,rdi
    jae nx_fail
skip_cont:
    inc rsi
    cmp rsi,rdi
    jae skip_end
    mov al,[rsi]
    and al,192
    cmp al,128
    je skip_cont
skip_end:
    dec rcx
    jmp skip_chars
skip_done:
    ret
entrypoint nx_slice
    cmp qword ptr [r15-40],3
    jne nx_fail
    mov rax,[r15-24]
    or rax,[r15-8]
    jnz nx_fail
    mov rsi,[r15-48]
    mov rdi,[rsi+8]
    lea rax,[rdi+1]
    cmp [rsi],rax
    jne slice_unicode
    mov rcx,[r15-16]
    cmp rcx,rdi
    ja nx_fail
    mov rax,[r15-32]
    sub rcx,rax
    jb nx_fail
    lea rsi,[rsi+rax+16]
    jmp slice_copy
slice_unicode:
    add rsi,16
    add rdi,rsi
    mov rcx,[r15-32]
    call skip_chars
    mov r8,rsi
    mov rcx,[r15-16]
    sub rcx,[r15-32]
    jb nx_fail
    call skip_chars
    mov rcx,rsi
    sub rcx,r8
    mov rsi,r8
slice_copy:
    mov edx,3
    call allocate
    mov [rax+8],rcx
    lea rdi,[rax+16]
    rep movsb
    sub r15,48
    jmp push_value
concat:
    cmp qword ptr [r15-8],3
    jne nx_fail
    mov rsi,[r15-32]
    mov r8,[r15-16]
    mov rcx,[rsi+8]
    add rcx,[r8+8]
    jc nx_fail
    mov edx,3
    call allocate
    mov [rax+8],rcx
    mov rcx,[rsi+8]
    lea rdi,[rax+16]
    add rsi,16
    rep movsb
    mov rcx,[r8+8]
    lea rsi,[r8+16]
    rep movsb
    sub r15,32
    jmp push_value
entrypoint nx_len
    cmp qword ptr [r15-8],3
    jb nx_fail
    mov rsi,[r15-16]
    mov rax,[rsi+8]
    jne length_ready
    mov r8,rsi
    cmp qword ptr [rsi],0
    je count_start
    mov rax,[rsi]
    dec rax
    jmp length_ready
count_start:
    mov rcx,rax
    xor eax,eax
    add rsi,16
count_chars:
    test rcx,rcx
    jz cache_count
    mov dl,[rsi]
    and dl,192
    cmp dl,128
    je skip_byte
    inc rax
skip_byte:
    inc rsi
    dec rcx
    jmp count_chars
cache_count:
    lea rcx,[rax+1]
    mov [r8],rcx
length_ready:
    sub r15,16
    jmp nx_int

entrypoint nx_utf8
    cmp qword ptr [r15-8],3
    jne nx_fail
    mov rsi,[r15-16]
    mov rcx,[rsi+8]
    shl rcx,4
    mov edx,4
    call allocate
    mov rcx,[rsi+8]
    mov [rax+8],rcx
    lea rdi,[rax+16]
    add rsi,16
utf8_loop:
    test rcx,rcx
    jz utf8_done
    movzx r8d,byte ptr [rsi]
    mov [rdi],r8
    inc rsi
    add rdi,16
    dec rcx
    jmp utf8_loop
utf8_done:
    sub r15,16
    jmp push_value

entrypoint nx_array
    shl rcx,4
    mov edx,4
    call allocate
    sub r15,rcx
    mov rsi,r15
    lea rdi,[rax+16]
    shr rcx,4
    mov [rax+8],rcx
    shl rcx,1
    rep movsq
    jmp push_value
entrypoint nx_append
    cmp qword ptr [r15-24],4
    jne nx_fail
    mov rsi,[r15-32]
    mov rcx,[rsi+8]
    inc rcx
    shl rcx,4
    mov edx,4
    call allocate
    mov rcx,[rsi+8]
    mov [rax+8],rcx
    inc qword ptr [rax+8]
    add rsi,16
    lea rdi,[rax+16]
    shl rcx,1
    rep movsq
    movdqu xmm0,[r15-16]
    movdqu [rdi],xmm0
    sub r15,32
    jmp push_value

entrypoint nx_map
    ; Store the first eight buckets with the object. Larger tables are
    ; separately owned. Only the object allocation is freed before growth.
    mov edx,5
    mov rax,[r12+80]
    test rax,rax
    jz new_map
    mov rcx,[rax-16]
    mov [r12+80],rcx
    dec qword ptr [r12+88]
    mov r8,rax
    ; A recycled block has no live children. Reset its metadata and buckets.
    lea rdi,[rax-8]
    mov ecx,36
    xor eax,eax
    rep stosq
    mov rax,r8
    mov rcx,[r12]
    mov [rax-16],rcx
    mov [r12],rax
    add qword ptr [r12+32],328
    jmp init_map
new_map:
    mov ecx,264
    call allocate
init_map:
    mov qword ptr [rax+16],8
    lea rcx,[rax+24]
    mov [rax],rcx
    jmp push_value

; FNV-1a over UTF-8 key bytes. Tables have power-of-two capacity.
; r8 key slot, r9 map, returns r10 slot and edx presence.
lookup:
    cmp qword ptr [r8+8],3
    jne nx_fail
    mov rsi,[r8]
    mov rcx,[rsi+8]
    add rsi,16
    mov eax,2166136261
hash_loop:
    test rcx,rcx
    jz probe_key
    movzx edx,byte ptr [rsi]
    xor eax,edx
    imul eax,eax,16777619
    inc rsi
    dec rcx
    jmp hash_loop
probe_key:
    mov r10,[r9+16]
    dec r10
    and rax,r10
    mov r10,rax
    shl r10,5
    add r10,[r9]
    cmp qword ptr [r10+8],0
    je missing
    mov rsi,[r10]
    mov rdi,[r8]
    mov rcx,[rsi+8]
    cmp rcx,[rdi+8]
    jne next_key
    lea rsi,[rsi+16]
    lea rdi,[rdi+16]
    repe cmpsb
    je present
next_key:
    inc rax
    jmp probe_key
missing:
    xor edx,edx
    ret
present:
    mov edx,1
    ret
find_key:
    cmp qword ptr [r15-24],5
    jne nx_fail
    mov r9,[r15-32]
    lea r8,[r15-16]
    jmp lookup
entrypoint nx_has
    call find_key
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
    call find_key
    test edx,edx
    jz nx_fail
    movdqu xmm0,[r10+16]
got:
    sub r15,16
    movdqu [r15-16],xmm0
    ret

entrypoint nx_put
    cmp qword ptr [r15-40],5
    jne nx_fail
    mov ecx,8
    mov edx,5
    call allocate
    mov r9,rax
    mov rax,[r15-48]
    mov rcx,[rax+8]
    mov [r9+8],rcx
    mov rcx,[rax+16]
    mov [r9+16],rcx
    shl rcx,5
    add [r12+32],rcx
    mov rsi,[rax]
    call raw_alloc
    mov [r9],rax
    mov rdi,rax
    rep movsb
    jmp ensure_room
entrypoint nx_link
    cmp qword ptr [r15-40],5
    jne nx_fail
    mov r9,[r15-48]
    cmp byte ptr [r9-8],2
    jne ensure_room
    mov byte ptr [r9-8],6
    mov rax,[r12+24]
    mov [r9-48],rax
    mov [r12+24],r9
ensure_room:
    mov rcx,[r9+8]
    add rcx,rcx
    cmp rcx,[r9+16]
    jb set_pair
    mov r8,[r9]
    mov rcx,[r9+16]
    shl rcx,5
    lea r11,[r8+rcx]
    push r8
    push rcx
    shl qword ptr [r9+16],1
    shl rcx,1
    add [r12+32],rcx
    call raw_alloc
    mov [r9],rax
rehash:
    cmp qword ptr [r8+8],0
    je rehash_next
    call lookup
    movdqu xmm0,[r8]
    movdqu xmm1,[r8+16]
    movdqu [r10],xmm0
    movdqu [r10+16],xmm1
rehash_next:
    add r8,32
    cmp r8,r11
    jb rehash
    pop rcx
    pop rax
    lea rdx,[r9+24]
    cmp rax,rdx
    je set_pair
    call raw_free
set_pair:
    lea r8,[r15-32]
    call lookup
    test edx,edx
    jnz replace_pair
    inc qword ptr [r9+8]
    movdqu xmm0,[r15-32]
    movdqu [r10],xmm0
replace_pair:
    movdqu xmm0,[r15-16]
    movdqu [r10+16],xmm0
    sub r15,48
    mov rax,r9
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
; The compiler stages read UTF-8 source or Core IR on stdin.
entrypoint nx_input
    mov ecx,1048577
    mov edx,3
    call allocate
    mov rbx,rax
    lea rsi,[rax+16]
    mov edi,1048577
read_more:
    mov rax,[r12-16]
    test rax,rax
    jz read_linux
    push rbp
    mov rbp,rsp
    and rsp,-16
    sub rsp,64
    mov ecx,-10
    call qword ptr [rax]
    mov rcx,rax
    mov rdx,rsi
    mov r8,rdi
    lea r9,[rsp+48]
    mov qword ptr [rsp+48],0
    mov qword ptr [rsp+32],0
    mov rax,[r12-16]
    call qword ptr [rax+48]
    mov eax,[rsp+48]
    mov rsp,rbp
    pop rbp
    jmp read_count
read_linux:
    mov rdx,rdi
    push rdi
    xor edi,edi
    xor eax,eax
    syscall
    pop rdi
    test rax,rax
    js nx_fail
read_count:
    test eax,eax
    jz read_done
    add rsi,rax
    sub rdi,rax
    jz nx_fail
    jmp read_more
read_done:
    sub rsi,rbx
    sub rsi,16
    mov [rbx+8],rsi
    mov rax,rbx
    mov edx,3
    jmp push_value

entrypoint nx_str
    cmp qword ptr [r15-8],0
    jne nx_fail
    sub r15,16
    mov rax,[r15]
    mov r8,rax
    lea rsi,[r12-64]
    test rax,rax
    jns str_positive
    neg rax
str_positive:
    mov ecx,10
str_digit:
    xor edx,edx
    div rcx
    add dl,48
    dec rsi
    mov [rsi],dl
    test rax,rax
    jnz str_digit
    test r8,r8
    jns str_done
    dec rsi
    mov byte ptr [rsi],45
str_done:
    lea rcx,[r12-64]
    sub rcx,rsi
    jmp nx_text

entrypoint nx_decimal
    cmp qword ptr [r15-8],3
    jne nx_fail
    sub r15,16
    mov rsi,[r15]
    mov rcx,[rsi+8]
    add rsi,16
    test rcx,rcx
    jz nx_fail
    xor eax,eax
    xor r8d,r8d
    cmp byte ptr [rsi],45
    jne parse_digit
    inc r8d
    inc rsi
    dec rcx
    jz nx_fail
parse_digit:
    movzx edx,byte ptr [rsi]
    sub edx,48
    cmp edx,9
    ja nx_fail
    imul rax,rax,10
    jo nx_fail
    sub rax,rdx
    jo nx_fail
    inc rsi
    loop parse_digit
    test r8d,r8d
    jnz nx_int
    neg rax
    jo nx_fail
    jmp nx_int

; Find delimiter r9 from r8 up to r10 (exclusive), return cursor in r8.
find_part:
    mov rcx,[r9+8]
    mov rax,r10
    sub rax,r8
    cmp rax,rcx
    jb find_end
    lea rdi,[r9+16]
    mov rsi,r8
    test rcx,rcx
    jz find_return
    repe cmpsb
    je find_return
    inc r8
    jmp find_part
find_end:
    mov r8,r10
find_return:
    ret
two_texts:
    cmp qword ptr [r15-24],3
    jne nx_fail
    cmp qword ptr [r15-8],3
    jne nx_fail
    mov r8,[r15-32]
    mov r9,[r15-16]
    mov r10,[r8+8]
    add r8,16
    add r10,r8
    ret
entrypoint nx_contains
    call two_texts
    call find_part
    cmp r8,r10
    setb al
    cmp qword ptr [r9+8],0
    sete dl
    or al,dl
    jmp text_bool
entrypoint nx_prefix
    call two_texts
    mov rdx,r8
    call find_part
    cmp rdx,r8
    sete al
    cmp qword ptr [r9+8],0
    sete dl
    cmp r8,r10
    setne cl
    or dl,cl
    and al,dl
text_bool:
    sub r15,32
    movzx eax,al
    jmp nx_bool

entrypoint nx_split
    call two_texts
    cmp qword ptr [r9+8],0
    je nx_fail
    mov r11d,1
count_parts:
    call find_part
    cmp r8,r10
    je parts_ready
    add r8,[r9+8]
    inc r11
    jmp count_parts
parts_ready:
    call two_texts
    mov rcx,r11
    shl rcx,4
    mov edx,4
    call allocate
    mov rbx,rax
    call push_value
    ; Keep the new array young until all its elements are installed.
    mov byte ptr [r12+72],1
split_part:
    mov r11,r8
    call find_part
    mov rcx,r8
    sub rcx,r11
    mov edx,3
    call allocate
    mov [rax+8],rcx
    lea rdi,[rax+16]
    mov rsi,r11
    rep movsb
    mov rcx,[rbx+8]
    shl rcx,4
    mov [rbx+rcx+16],rax
    mov [rbx+rcx+24],rdx
    inc qword ptr [rbx+8]
    cmp r8,r10
    je split_done
    add r8,[r9+8]
    jmp split_part
split_done:
    mov byte ptr [r12+72],0
    sub r15,48
    mov rax,rbx
    mov edx,4
    jmp push_value

; Binary output from the machine stage, in chunks of byte values.
emit_array:
    mov rbx,rax
    mov rcx,[rbx+8]
    test rcx,rcx
    jz emit_empty
    call raw_alloc
    mov rsi,rax
    mov rdi,rcx
    lea rdx,[rbx+16]
    xor ecx,ecx
emit_loop:
    cmp qword ptr [rdx+8],0
    jne nx_fail
    mov rax,[rdx]
    cmp rax,255
    ja nx_fail
    mov [rsi+rcx],al
    add rdx,16
    inc rcx
    cmp rcx,rdi
    jb emit_loop
    push rsi
    push rdi
    call output_bytes
    pop rcx
    pop rax
    call raw_free
emit_empty:
    ret

entrypoint nx_print
    sub r15,16
    mov rax,[r15]
    mov rcx,[r15+8]
    lea rsi,[r12-64]
    mov byte ptr [rsi],10
    cmp ecx,4
    je emit_array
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
