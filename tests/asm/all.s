# jcc-as 전체 시험 파일(all.s)
# 1부 실측 입력(facts/m1~m9)에서 GNU as 2.47이 받고 1부 EBNF도 통과하는 문장을 모았어요.
# 명령 180개 전부 + 지시자 + 메모리 주소·식·재배치 형식. 라벨 정의는 맨 앞 몇 개만 두고,
# 나머지 이름 참조는 정의 없는 바깥 이름(재배치)로 남아요.
.intel_syntax noprefix

#============================================================
# 섹션 .text
#============================================================
.text
all_start:
# --- .balign
  .balign 8,0x90
# --- .byte
  .byte 0x90,0xc3
  .byte 0xcc
  .byte 0xe9
  .byte 0x66
  .byte 0x48,0x89,0xd8
  .byte 0x48,0x8b,0xc3
# --- .long
  .long .Ltarget-.-4
  .long .Lx-.
# --- .p2align
  .p2align 3
  .p2align 3,0
# --- .quad
  .quad target
  .quad .Lx
  .quad g
# --- .zero
  .zero 128
  .zero 126
  .zero 127
# --- adc
  adc r8,r9
  adc al,cl
  adc al,BYTE PTR [r8]
  adc BYTE PTR [r8],al
  adc al,7
  adc ax,cx
  adc ax,WORD PTR [r8]
  adc WORD PTR [r8],ax
  adc ax,7
  adc eax,ecx
  adc eax,DWORD PTR [r8]
  adc DWORD PTR [r8],eax
  adc eax,7
  adc rax,rcx
  adc rax,QWORD PTR [r8]
  adc QWORD PTR [r8],rax
  adc rax,7
# --- add
  add r8,-129
  add r8,-128
  add r8,127
  add r8,128
  add r8,r9
  add al,cl
  add al,BYTE PTR [r8]
  add BYTE PTR [r8],al
  add al,7
  add ax,cx
  add ax,WORD PTR [r8]
  add WORD PTR [r8],ax
  add ax,7
  add eax,ecx
  add eax,DWORD PTR [r8]
  add DWORD PTR [r8],eax
  add eax,7
  add rax,rcx
  add rax,QWORD PTR [r8]
  add QWORD PTR [r8],rax
  add rax,7
  add rax,127
  add rax,128
  add rbx,1
  add rax,OFFSET FLAT:ext
  add rbx,-129
  add rbx,-128
  add rbx,127
  add rbx,128
  add al,1
  add bl,1
  add rsp,8
  add eax,DWORD PTR [rdx]
  add	edx, eax
  add	eax, edx
# --- addsd
  addsd xmm0,xmm1
  addsd xmm8,xmm9
  addsd xmm8,QWORD PTR [r12]
  addsd	xmm0, xmm0
# --- addss
  addss xmm0,xmm1
  addss xmm8,xmm9
  addss xmm8,DWORD PTR [r12]
# --- and
  and r8,r9
  and rax,128
  and al,cl
  and al,BYTE PTR [r8]
  and BYTE PTR [r8],al
  and al,7
  and ax,cx
  and ax,WORD PTR [r8]
  and WORD PTR [r8],ax
  and ax,7
  and eax,ecx
  and eax,DWORD PTR [r8]
  and DWORD PTR [r8],eax
  and eax,7
  and rax,rcx
  and rax,QWORD PTR [r8]
  and QWORD PTR [r8],rax
  and rax,7
  and	eax, 1
# --- call
  call fun@PLT
  call target
  call .Lend
  call rax
  call QWORD PTR [r12]
  call external
  call external@PLT
  call .Ltarget
  call fun
  call g
  call	"puts"
# --- cbw
  cbw
# --- cdq
  cdq
# --- cdqe
  cdqe
# --- cld
  cld
# --- cmova
  cmova r8,r9
# --- cmovae
  cmovae r8,r9
# --- cmovb
  cmovb r8,r9
# --- cmovbe
  cmovbe r8,r9
# --- cmovc
  cmovc r8,r9
# --- cmove
  cmove ax,cx
  cmove eax,ecx
  cmove rax,rcx
  cmove r8,QWORD PTR [r12]
  cmove r8,r9
# --- cmovg
  cmovg r8,r9
# --- cmovge
  cmovge r8,r9
# --- cmovl
  cmovl r8,r9
# --- cmovle
  cmovle r8,r9
# --- cmovna
  cmovna r8,r9
# --- cmovnae
  cmovnae r8,r9
# --- cmovnb
  cmovnb r8,r9
# --- cmovnbe
  cmovnbe r8,r9
# --- cmovnc
  cmovnc r8,r9
# --- cmovne
  cmovne r8,r9
  cmovne rax,QWORD PTR [rax]
# --- cmovng
  cmovng r8,r9
# --- cmovnge
  cmovnge r8,r9
# --- cmovnl
  cmovnl r8,r9
# --- cmovnle
  cmovnle r8,r9
# --- cmovno
  cmovno r8,r9
# --- cmovnp
  cmovnp r8,r9
# --- cmovns
  cmovns r8,r9
# --- cmovnz
  cmovnz r8,r9
# --- cmovo
  cmovo r8,r9
# --- cmovp
  cmovp r8,r9
# --- cmovpe
  cmovpe r8,r9
# --- cmovpo
  cmovpo r8,r9
# --- cmovs
  cmovs r8,r9
# --- cmovz
  cmovz r8,r9
# --- cmp
  cmp al,cl
  cmp BYTE PTR [r8],al
  cmp al,7
  cmp al,BYTE PTR [r8]
  cmp ax,cx
  cmp WORD PTR [r8],ax
  cmp ax,7
  cmp ax,WORD PTR [r8]
  cmp eax,ecx
  cmp DWORD PTR [r8],eax
  cmp eax,7
  cmp eax,DWORD PTR [r8]
  cmp rax,rcx
  cmp QWORD PTR [r8],rax
  cmp rax,7
  cmp rax,QWORD PTR [r8]
  cmp r8,-129
  cmp r8,-128
  cmp r8,127
  cmp r8,128
  cmp dil,sil
  cmp eax,eax
  cmp rbx,1
  cmp	rax, QWORD PTR [rbp-16]
# --- comisd
  comisd xmm0,xmm1
  comisd xmm8,xmm9
  comisd xmm8,QWORD PTR [r12]
  comisd	xmm0, QWORD PTR .LC0[rip]
# --- comiss
  comiss xmm0,xmm1
  comiss xmm8,xmm9
  comiss xmm8,DWORD PTR [r12]
# --- cqo
  cqo
# --- cvtsd2ss
  cvtsd2ss xmm0,xmm1
  cvtsd2ss xmm8,xmm9
  cvtsd2ss xmm8,QWORD PTR [r12]
# --- cvtsi2sd
  cvtsi2sd xmm8,r9d
  cvtsi2sd xmm8,r9
  cvtsi2sd xmm8,DWORD PTR [r12]
  cvtsi2sd xmm8,QWORD PTR [r13]
  cvtsi2sd	xmm0, rax
  cvtsi2sd	xmm0, rdx
# --- cvtsi2ss
  cvtsi2ss xmm8,r9d
  cvtsi2ss xmm8,r9
  cvtsi2ss xmm8,DWORD PTR [r12]
  cvtsi2ss xmm8,QWORD PTR [r13]
# --- cvtss2sd
  cvtss2sd xmm0,xmm1
  cvtss2sd xmm8,xmm9
  cvtss2sd xmm8,DWORD PTR [r12]
# --- cvttsd2si
  cvttsd2si rax,xmm0
  cvttsd2si r8d,xmm9
  cvttsd2si r8,xmm9
  cvttsd2si r8d,QWORD PTR [r12]
  cvttsd2si r8,QWORD PTR [r13]
  cvttsd2si	rax, xmm0
# --- cvttss2si
  cvttss2si r8d,xmm9
  cvttss2si r8,xmm9
  cvttss2si r8d,DWORD PTR [r12]
  cvttss2si r8,DWORD PTR [r13]
# --- cwd
  cwd
# --- cwde
  cwde
# --- dec
  dec al
  dec r8
# --- div
  div cl
  div cx
  div ecx
  div rcx
# --- divsd
  divsd xmm0,xmm1
  divsd xmm8,xmm9
  divsd xmm8,QWORD PTR [r12]
# --- divss
  divss xmm0,xmm1
  divss xmm8,xmm9
  divss xmm8,DWORD PTR [r12]
# --- faddp
  faddp
  faddp st(1),st(0)
  faddp st(2),st(0)
  faddp st(3),st(0)
  faddp st(4),st(0)
  faddp st(5),st(0)
  faddp st(6),st(0)
  faddp st(7),st(0)
  faddp	st(1), st
# --- fchs
  fchs
# --- fdivp
  fdivp
  fdivp st(1),st(0)
  fdivp st(2),st(0)
  fdivp st(3),st(0)
  fdivp st(4),st(0)
  fdivp st(5),st(0)
  fdivp st(6),st(0)
  fdivp st(7),st(0)
# --- fdivrp
  fdivrp
  fdivrp st(1),st(0)
  fdivrp st(2),st(0)
  fdivrp st(3),st(0)
  fdivrp st(4),st(0)
  fdivrp st(5),st(0)
  fdivrp st(6),st(0)
  fdivrp st(7),st(0)
# --- fild
  fild WORD PTR [rax]
  fild DWORD PTR [rax]
  fild QWORD PTR [rax]
  fild QWORD PTR [r13]
# --- fistp
  fistp WORD PTR [rax]
  fistp DWORD PTR [rax]
  fistp QWORD PTR [rax]
  fistp QWORD PTR [r13]
  fistp	QWORD PTR -16[rbp]
# --- fld
  fld st(1)
  fld DWORD PTR [rax]
  fld QWORD PTR [rax]
  fld TBYTE PTR [rax]
  fld st(0)
  fld st(2)
  fld st(3)
  fld st(4)
  fld st(5)
  fld st(6)
  fld st(7)
  fld TBYTE PTR [r13]
  fld	TBYTE PTR 16[rbp]
  fld	TBYTE PTR 32[rbp]
  fld	TBYTE PTR [rbp+16]
  fld	TBYTE PTR [rbp+32]
# --- fld1
  fld1
# --- fldcw
  fldcw WORD PTR [rax]
  fldcw WORD PTR [r13]
  fldcw	WORD PTR -4[rbp]
  fldcw	WORD PTR -2[rbp]
# --- fldz
  fldz
# --- fmulp
  fmulp
  fmulp st(1),st(0)
  fmulp st(2),st(0)
  fmulp st(3),st(0)
  fmulp st(4),st(0)
  fmulp st(5),st(0)
  fmulp st(6),st(0)
  fmulp st(7),st(0)
# --- fnstcw
  fnstcw WORD PTR [rax]
  fnstcw WORD PTR [r13]
  fnstcw	WORD PTR -2[rbp]
# --- fstp
  fstp QWORD PTR [rax]
  fstp TBYTE PTR [rax]
  fstp DWORD PTR [rax]
  fstp st(0)
  fstp st(1)
  fstp st(2)
  fstp st(3)
  fstp st(4)
  fstp st(5)
  fstp st(6)
  fstp st(7)
  fstp TBYTE PTR [r13]
# --- fsubp
  fsubp
  fsubp st(1),st(0)
  fsubp st(2),st(0)
  fsubp st(3),st(0)
  fsubp st(4),st(0)
  fsubp st(5),st(0)
  fsubp st(6),st(0)
  fsubp st(7),st(0)
# --- fsubrp
  fsubrp
  fsubrp st(1),st(0)
  fsubrp st(2),st(0)
  fsubrp st(3),st(0)
  fsubrp st(4),st(0)
  fsubrp st(5),st(0)
  fsubrp st(6),st(0)
  fsubrp st(7),st(0)
# --- fucomip
  fucomip st(0),st(0)
  fucomip st(0),st(1)
  fucomip st(0),st(2)
  fucomip st(0),st(3)
  fucomip st(0),st(4)
  fucomip st(0),st(5)
  fucomip st(0),st(6)
  fucomip st(0),st(7)
# --- fxch
  fxch st(1)
  fxch
  fxch st(0)
  fxch st(2)
  fxch st(3)
  fxch st(4)
  fxch st(5)
  fxch st(6)
  fxch st(7)
# --- idiv
  idiv cl
  idiv cx
  idiv ecx
  idiv rcx
  idiv	QWORD PTR [rbp-16]
# --- imul
  imul cl
  imul cx
  imul ecx
  imul rcx
  imul r8,r9,-128
  imul r8,r9,128
  imul rax,7
  imul eax,DWORD PTR [rcx],3
  imul ax,cx
  imul eax,ecx
  imul r8,r9
  imul rax,rbx,127
  imul rax,rbx,128
# --- inc
  inc al
  inc r8
  inc WORD PTR [rcx]
# --- ja
  ja .Lyes_ja
  ja .Lend
# --- jae
  jae .Lyes_jae
  jae .Lend
# --- jb
  jb .Lyes_jb
  jb .Lend
# --- jbe
  jbe .Lyes_jbe
  jbe .Lend
# --- jc
  jc .Lyes_jc
  jc .Lend
# --- je
  je .Lyes_je
  je external
  je .Lend
  je .Ltarget
  je ext
# --- jg
  jg .Lyes_jg
  jg .Lend
# --- jge
  jge .Lyes_jge
  jge .Lend
  jge	.L2
# --- jl
  jl .Lyes_jl
  jl .Lend
# --- jle
  jle .Lyes_jle
  jle .Lend
# --- jmp
  jmp external
  jmp .Lbegin
  jmp rax
  jmp QWORD PTR [r12]
  jmp .Lend
  jmp .Ltarget
  jmp ext
  jmp fun@PLT
  jmp	.L3
  jmp	.L4
  jmp	.L7
# --- jna
  jna .Lyes_jna
  jna .Lend
# --- jnae
  jnae .Lyes_jnae
  jnae .Lend
# --- jnb
  jnb .Lyes_jnb
  jnb .Lend
  jnb	.L6
# --- jnbe
  jnbe .Lyes_jnbe
  jnbe .Lend
# --- jnc
  jnc .Lyes_jnc
  jnc .Lend
# --- jne
  jne .Lyes_jne
  jne .Lend
# --- jng
  jng .Lyes_jng
  jng .Lend
# --- jnge
  jnge .Lyes_jnge
  jnge .Lend
# --- jnl
  jnl .Lyes_jnl
  jnl .Lend
# --- jnle
  jnle .Lyes_jnle
  jnle .Lend
# --- jno
  jno .Lyes_jno
  jno .Lend
# --- jnp
  jnp .Lyes_jnp
  jnp .Lend
# --- jns
  jns .Lyes_jns
  jns .Lend
# --- jnz
  jnz .Lyes_jnz
  jnz .Lend
# --- jo
  jo .Lyes_jo
  jo .Lend
# --- jp
  jp .Lyes_jp
  jp .Lend
# --- jpe
  jpe .Lyes_jpe
  jpe .Lend
# --- jpo
  jpo .Lyes_jpo
  jpo .Lend
# --- js
  js .Lyes_js
  js .Lend
  js	.L2
# --- jz
  jz .Lyes_jz
  jz .Lend
# --- lea
  lea ax,[rcx+8]
  lea eax,[rcx+8]
  lea rax,[rcx+rdx*4+16]
  lea rax,[rip+.Ltarget]
  lea rax,[rip+obj@GOTPCREL]
  lea rax,[rip+target]
  lea rax,[rip+ext]
  lea rax,[rax+t@tpoff]
# --- leave
  leave
# --- mov
  mov rax,rbx
  mov rax,QWORD PTR [rbx]
  mov QWORD PTR [rbx],rax
  mov rax,QWORD PTR [rbx+8]
  mov BYTE PTR [rax],1
  mov rax,QWORD PTR ext@GOTPCREL[rip]
  mov eax,DWORD PTR [rax]
  mov edi, 42
  mov rax, rbx
  mov eax,42
  mov ax,42
  mov al,42
  mov r8,rax
  mov r15d,eax
  mov ah,bl
  mov spl,al
  mov eax,DWORD PTR fs:t@tpoff
  mov rax,QWORD PTR t@gottpoff[rip]
  mov eax,7
  mov rax,42
  mov rax,-1
  mov rax,0xffffffff
  mov rax,QWORD PTR [rcx]
  mov QWORD PTR [rcx],rax
  mov BYTE PTR [rcx],42
  mov al,cl
  mov ax,cx
  mov eax,ecx
  mov rax,rcx
  mov r8d,10
  mov r9d,20
  mov eax,0
  mov eax,1
  mov rax,r8
  mov rcx,rdx
  mov eax,60
  mov edi,42
  mov	rbp, rsp
  mov	WORD PTR -4[rbp], ax
  mov	rax, QWORD PTR -16[rbp]
  mov rcx,QWORD PTR [0x7fffffff]
  mov rcx,QWORD PTR [-2147483648]
  mov QWORD PTR fs:[r13+r12*4+128],42
  mov rax,QWORD PTR [rax]
  mov rax,QWORD PTR [rbx+16]
  mov rax,QWORD PTR [rbx-8]
  mov rax,QWORD PTR [rbx-2147483648]
  mov rax,QWORD PTR [rbx+2147483647]
  mov rax,QWORD PTR [rbp-129]
  mov rax,QWORD PTR [rbp-128]
  mov rax,QWORD PTR [rbp+127]
  mov rax,QWORD PTR [rbp+128]
  mov rax,QWORD PTR fs:[rbp-8]
  mov ax,WORD PTR fs:[r8]
  mov rax,OFFSET FLAT:ext
  mov eax,OFFSET FLAT:ext
  mov rax,[rbx]
  mov bpl,al
  mov sil,al
  mov dil,al
  mov al,ah
  mov r8b,al
  mov rax,QWORD PTR [rbx+128]
  mov rax,2147483648
  mov rax,0xffffffffffffffff
  mov eax,0xffffffff
  mov rax,QWORD PTR [rax+r12*8]
  mov rax,QWORD PTR [r13+r12*8]
  mov r8,QWORD PTR [r12+r9*4]
  mov rax,QWORD PTR [rip+ext]
  mov rax,QWORD PTR [rip+16]
  mov rax,QWORD PTR [rip]
  mov BYTE PTR [rip+ext],1
  mov QWORD PTR [rip+ext],1
  mov rax,QWORD PTR [rbx+rcx*1+16]
  mov rax,QWORD PTR [rbx+rcx*2+16]
  mov rax,QWORD PTR [rbx+rcx*4+16]
  mov rax,QWORD PTR [rbx+rcx*8+16]
  mov WORD PTR [rax],1
  mov DWORD PTR [rax],1
  mov QWORD PTR [rax],1
  mov ax,0x1234
  mov eax,0x12345678
  mov rax,QWORD PTR [r13+128]
  mov rax,QWORD PTR [rsp+128]
  mov rax,QWORD PTR [r12+128]
  mov rax,QWORD PTR [rbp]
  mov rax,QWORD PTR [r13]
  mov rax,QWORD PTR [rsp]
  mov rax,QWORD PTR [r12]
  mov rax,QWORD PTR [rbp+ext]
  mov rax,QWORD PTR [r13+ext+8]
  mov al,bl
  mov ax,bx
  mov eax,ebx
  mov rax,QWORD PTR [rip+obj@GOTPCREL+8]
  mov rax,QWORD PTR obj@GOTPCREL[rip]
  mov eax,DWORD PTR obj@GOTPCREL[rip]
  mov eax,DWORD PTR fs:[rax]
  mov DWORD PTR [rip+ext],7
  mov eax,OFFSET FLAT:ext+4
  mov rcx,QWORD PTR [ext]
  mov rax,OFFSET FLAT:ext-8
  mov eax,DWORD PTR fs:[t@tpoff+4]
  mov rax,QWORD PTR fs:0
  mov rdx,QWORD PTR ext@GOTPCREL[rip]
  mov	edi, OFFSET FLAT:.LC0
  mov	eax, 0
  mov	QWORD PTR [rbp-8], rdi
  mov	QWORD PTR [rbp-16], rsi
  mov	rax, QWORD PTR [rbp-8]
  mov	edx, DWORD PTR "g"[rip]
  mov	eax, DWORD PTR "z"[rip]
  mov	rax, QWORD PTR "s"[rip]
  mov	rdx, rax
  mov	eax, 42
# --- movabs
  movabs al,BYTE PTR [0x123456789abcdef0]
  movabs BYTE PTR [0x123456789abcdef0],al
  movabs rax,QWORD PTR [0x123456789abcdef0]
  movabs QWORD PTR [0x123456789abcdef0],rax
  movabs rax,42
  movabs rax,0x0123456789abcdef
  movabs rax,OFFSET FLAT:ext
  movabs rax,1
  movabs rax,OFFSET FLAT:ext+8
  movabs	rdx, -9223372036854775808
# --- movaps
  movaps xmm2,XMMWORD PTR [rax]
  movaps xmm0,XMMWORD PTR [rip+data+1]
  movaps XMMWORD PTR [rip+data+1],xmm0
  movaps xmm0,xmm1
  movaps xmm8,xmm9
  movaps xmm8,XMMWORD PTR [r12]
  movaps XMMWORD PTR [r13],xmm8
# --- movd
  movd xmm8,r9d
  movd r9d,xmm8
  movd xmm8,DWORD PTR [r12]
  movd DWORD PTR [r13],xmm8
# --- movq
  movq xmm8,r9
  movq r9,xmm8
  movq xmm8,xmm9
  movq xmm8,QWORD PTR [r12]
  movq QWORD PTR [r13],xmm8
# --- movsb
  movsb
# --- movsd
  movsd xmm1,QWORD PTR [rax]
  movsd xmm0,xmm1
  movsd xmm8,xmm9
  movsd xmm8,QWORD PTR [r12]
  movsd QWORD PTR [r13],xmm8
  movsd	QWORD PTR [rbp-8], xmm0
  movsd	xmm0, QWORD PTR [rbp-8]
  movsd	xmm1, QWORD PTR .LC0[rip]
# --- movss
  movss xmm15,xmm0
  movss xmm0,DWORD PTR [rax]
  movss xmm0,xmm1
  movss xmm8,xmm9
  movss xmm8,DWORD PTR [r12]
  movss DWORD PTR [r13],xmm8
# --- movsx
  movsx ax,cl
  movsx eax,cl
  movsx rax,cl
  movsx eax,cx
  movsx rax,WORD PTR [rcx]
  movsx	eax, al
# --- movsxd
  movsxd rax,ecx
  movsxd r8,DWORD PTR [r12]
# --- movzx
  movzx ax,cl
  movzx eax,cl
  movzx rax,cl
  movzx eax,cx
  movzx rax,WORD PTR [rcx]
  movzx eax,r8b
  movzx	eax, WORD PTR -2[rbp]
  movzx	eax, BYTE PTR [rax]
# --- mul
  mul cl
  mul cx
  mul ecx
  mul rcx
# --- mulsd
  mulsd xmm0,xmm1
  mulsd xmm8,xmm9
  mulsd xmm8,QWORD PTR [r12]
# --- mulss
  mulss xmm0,xmm1
  mulss xmm8,xmm9
  mulss xmm8,DWORD PTR [r12]
# --- neg
  neg rax
  neg BYTE PTR [rcx]
# --- nop
# --- not
  not rax
  not WORD PTR [rcx]
# --- or
  or r8,r9
  or BYTE PTR [rcx],1
  or al,cl
  or al,BYTE PTR [r8]
  or BYTE PTR [r8],al
  or al,7
  or ax,cx
  or ax,WORD PTR [r8]
  or WORD PTR [r8],ax
  or ax,7
  or eax,ecx
  or eax,DWORD PTR [r8]
  or DWORD PTR [r8],eax
  or eax,7
  or rax,rcx
  or rax,QWORD PTR [r8]
  or QWORD PTR [r8],rax
  or rax,7
  or	ah, 12
  or	rdx, rax
# --- pop
  pop rbx
  pop r8
  pop ax
  pop QWORD PTR [rcx]
  pop	rbp
# --- push
  push rax
  push r8
  push ax
  push QWORD PTR [rcx]
  push -128
  push 128
  push	rbp
# --- pxor
  pxor xmm0,XMMWORD PTR [rip+data+0]
  pxor xmm0,XMMWORD PTR [rip+data+1]
  pxor xmm0,xmm1
  pxor xmm8,xmm9
  pxor xmm8,XMMWORD PTR [r12]
  pxor	xmm0, xmm0
# --- rep
  rep movsb
# --- ret
# --- sal
  sal r8,2
  sal	rax, 2
# --- sar
  sar rax,255
  sar r8,cl
# --- sbb
  sbb r8,r9
  sbb al,cl
  sbb al,BYTE PTR [r8]
  sbb BYTE PTR [r8],al
  sbb al,7
  sbb ax,cx
  sbb ax,WORD PTR [r8]
  sbb WORD PTR [r8],ax
  sbb ax,7
  sbb eax,ecx
  sbb eax,DWORD PTR [r8]
  sbb DWORD PTR [r8],eax
  sbb eax,7
  sbb rax,rcx
  sbb rax,QWORD PTR [r8]
  sbb QWORD PTR [r8],rax
  sbb rax,7
# --- seta
  seta r8b
# --- setae
  setae r8b
# --- setb
  setb r8b
# --- setbe
  setbe r8b
# --- setc
  setc r8b
# --- sete
  sete r8b
  sete al
  sete BYTE PTR [r12]
  sete ah
  sete spl
# --- setg
  setg r8b
# --- setge
  setge r8b
# --- setl
  setl r8b
# --- setle
  setle r8b
# --- setna
  setna r8b
# --- setnae
  setnae r8b
# --- setnb
  setnb r8b
# --- setnbe
  setnbe r8b
# --- setnc
  setnc r8b
# --- setne
  setne r8b
# --- setng
  setng r8b
# --- setnge
  setnge r8b
# --- setnl
  setnl r8b
# --- setnle
  setnle r8b
# --- setno
  setno r8b
# --- setnp
  setnp r8b
# --- setns
  setns r8b
# --- setnz
  setnz r8b
# --- seto
  seto r8b
# --- setp
  setp r8b
# --- setpe
  setpe r8b
# --- setpo
  setpo r8b
# --- sets
  sets r8b
# --- setz
  setz r8b
# --- shl
  shl rax,0
  shl eax,32
  shl rax,64
  shl r8,2
  shl BYTE PTR [rcx],1
# --- shr
  shr r8,1
  shr r8
  shr	rdx
# --- sqrtsd
  sqrtsd xmm0,xmm1
  sqrtsd xmm8,xmm9
  sqrtsd xmm8,QWORD PTR [r12]
# --- sqrtss
  sqrtss xmm0,xmm1
  sqrtss xmm8,xmm9
  sqrtss xmm8,DWORD PTR [r12]
# --- std
  std
# --- sub
  sub rax,128
  sub r8,r9
  sub al,cl
  sub al,BYTE PTR [r8]
  sub BYTE PTR [r8],al
  sub al,7
  sub ax,cx
  sub ax,WORD PTR [r8]
  sub WORD PTR [r8],ax
  sub ax,7
  sub eax,ecx
  sub eax,DWORD PTR [r8]
  sub DWORD PTR [r8],eax
  sub eax,7
  sub rax,rcx
  sub rax,QWORD PTR [r8]
  sub QWORD PTR [r8],rax
  sub rax,7
  sub rbx,1
  sub rsp,8
# --- subsd
  subsd xmm0,xmm1
  subsd xmm8,xmm9
  subsd xmm8,QWORD PTR [r12]
  subsd	xmm0, xmm1
# --- subss
  subss xmm0,xmm1
  subss xmm8,xmm9
  subss xmm8,DWORD PTR [r12]
# --- syscall
  syscall
# --- test
  test al,cl
  test BYTE PTR [r8],al
  test al,7
  test ax,cx
  test WORD PTR [r8],ax
  test ax,7
  test eax,ecx
  test DWORD PTR [r8],eax
  test eax,7
  test rax,rcx
  test QWORD PTR [r8],rax
  test rax,7
  test r8,1
  test rax,-2147483648
  test rax,2147483647
  test rax,1
  test rbx,1
  test	rax, rax
# --- ucomisd
  ucomisd xmm0,xmm1
  ucomisd xmm8,xmm9
  ucomisd xmm8,QWORD PTR [r12]
# --- ucomiss
  ucomiss xmm0,xmm1
  ucomiss xmm8,xmm9
  ucomiss xmm8,DWORD PTR [r12]
# --- ud2
  ud2
# --- xor
  xor r8,r9
  xor eax,eax
  xor al,cl
  xor al,BYTE PTR [r8]
  xor BYTE PTR [r8],al
  xor al,7
  xor ax,cx
  xor ax,WORD PTR [r8]
  xor WORD PTR [r8],ax
  xor ax,7
  xor eax,ecx
  xor eax,DWORD PTR [r8]
  xor DWORD PTR [r8],eax
  xor eax,7
  xor rax,rcx
  xor rax,QWORD PTR [r8]
  xor QWORD PTR [r8],rax
  xor rax,7
  xor edi,edi
  xor	rax, QWORD PTR [rbp-16]
  xor	rax, rdx
# --- xorpd
  xorpd xmm0,XMMWORD PTR [rip+data+0]
  xorpd xmm0,XMMWORD PTR [rip+data+1]
  xorpd xmm0,xmm1
  xorpd xmm8,xmm9
  xorpd xmm8,XMMWORD PTR [r12]
# --- xorps
  xorps xmm0,XMMWORD PTR [rip+data+0]
  xorps xmm0,XMMWORD PTR [rip+data+1]
  xorps xmm0,xmm1
  xorps xmm8,xmm9
  xorps xmm8,XMMWORD PTR [r12]

#============================================================
# 섹션 .data
#============================================================
.data
  .byte 2
  .byte 8-3-1,8-(3-1),-(3+1)
  .byte 42,0x2a,052,0b101010
  .byte 17
  .byte 0,127,128,255,-1,-128
  .byte 51
  .byte 65
  .byte 0
  .p2align 4,0
  .p2align 0
  .p2align 3,,6
  .p2align 3,,0
  .ascii "A#B" # tail
  .ascii "A\0B"
  .quad ext+4
  .quad 7
  .quad -1,0x0123456789abcdef
  .quad "name"
  .quad external+8
  .quad external-.
  .quad alias,shifted
  .quad 0x3ff8000000000000
  .quad 0xc000000000000000,0
  .quad missing
  .quad 0x0123456789abcdef,-1
  .quad target-.
  .quad ext-.
  .quad ext-.-8
  .quad ext+8
  .quad .Lbegin
  .quad	.LC0
  .float 1.0,0.1,-0.0
  .float 1e-45
  .float 1.5,-2.0,0.0
  .float 1.000000059604644775390625
  .float 1.000000059604644775390626
  .float -0.0
  .double 1.0,0.1
  .double 1.5,-2.0,0.0
  .double 1.00000000000000011102230246251565404236316680908203125
  .long external-.
  .long 0x12345678,-2147483648
  .long 4294967295
  .long target-.
  .long ext-.
  .long ext-.-4
  .long ext+4
  .long 0x12345678
  .long ext
  .long	7
  .align 0
  .align 8,0xbb
  .align 4
  .align 8
  .balign 0
  .balign 8
  .short 0x1234,-32768,65535
  .string "A\0B",""
  .value -2,0x1234
  .zero 3,0x41
  .zero 3

#============================================================
# 섹션 .bss
#============================================================
.bss
  .zero 1
  .zero 4
  .zero 8
  .zero 16
  .zero	4
  .balign 16

#============================================================
# 섹션 .section .tdata
#============================================================
.section .tdata
  .balign 4

#============================================================
# 섹션 .section .preinit_array
#============================================================
.section .preinit_array
  .quad f
  .quad init

#============================================================
# 섹션 .section .rodata.str1.1
#============================================================
.section .rodata.str1.1
  .string "jcc"

#============================================================
# 섹션 .section .custom
#============================================================
.section .custom
  .byte 66
  .byte 67
  .byte 0x5a

#============================================================
# 섹션 .section .rodata
#============================================================
.section .rodata
  .asciz "OK"
  .string	"jcc"
  .long	0
  .long	1138753536

#============================================================
# 섹션 .section .rodata.cst8
#============================================================
.section .rodata.cst8
  .quad 42

#============================================================
# 섹션 .section .fini_array
#============================================================
.section .fini_array
  .quad fini

#============================================================
# 섹션 .section .data
#============================================================
.section .data
  .quad ext

#============================================================
# 이름·심벌 지시자, 이름 차이, 바깥 이름 재배치 (손으로 쓴 부분)
#============================================================
.file "all.s"
.ident "jcc-as all.s"
.text
.globl sym_func
.type sym_func, @function
sym_func:
  mov eax, 1
  ret
.size sym_func, .-sym_func
.local sym_local
sym_local:
  nop
.weak sym_weak
sym_weak:
  ret
.globl sym_hidden
.hidden sym_hidden
sym_hidden: ret
.globl sym_prot
.protected sym_prot
sym_prot: ret
.globl sym_int
.internal sym_int
sym_int: ret
.set CONST_EIGHT, 8
  mov eax, CONST_EIGHT
  call sym_func
  jmp sym_local
.Lbegin:
  nop
  nop
.Lend:
.data
.globl sym_data
.type sym_data, @object
.size sym_data, 8
sym_data:
  .quad 0
  .byte 42
  .byte 34
  .long .Lend-.Lbegin
  .quad sym_func
  .quad sym_data+8
  .long ext32+4
  .quad ext64
.comm sym_common, 16, 8

.section .note.GNU-stack,"",@progbits
