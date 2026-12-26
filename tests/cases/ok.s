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
  addsd xmm0,xmm1
  addsd xmm8,xmm9
  addsd xmm8,QWORD PTR [r12]
  addsd	xmm0, xmm0
  addss xmm0,xmm1
  addss xmm8,xmm9
  addss xmm8,DWORD PTR [r12]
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
  cbw
  cdq
  cdqe
  cld
  cmova r8,r9
  cmovae r8,r9
  cmovb r8,r9
  cmovbe r8,r9
  cmovc r8,r9
  cmove ax,cx
  cmove eax,ecx
  cmove rax,rcx
  cmove r8,QWORD PTR [r12]
  cmove r8,r9
  cmovg r8,r9
  cmovge r8,r9
  cmovl r8,r9
  cmovle r8,r9
  cmovna r8,r9
  cmovnae r8,r9
  cmovnb r8,r9
  cmovnbe r8,r9
  cmovnc r8,r9
  cmovne r8,r9
  cmovne rax,QWORD PTR [rax]
  cmovng r8,r9
  cmovnge r8,r9
  cmovnl r8,r9
  cmovnle r8,r9
  cmovno r8,r9
  cmovnp r8,r9
  cmovns r8,r9
  cmovnz r8,r9
  cmovo r8,r9
  cmovp r8,r9
  cmovpe r8,r9
  cmovpo r8,r9
  cmovs r8,r9
  cmovz r8,r9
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
  comisd xmm0,xmm1
  comisd xmm8,xmm9
  comisd xmm8,QWORD PTR [r12]
  comisd	xmm0, QWORD PTR .LC0[rip]
  comiss xmm0,xmm1
  comiss xmm8,xmm9
  comiss xmm8,DWORD PTR [r12]
  cqo
  cvtsd2ss xmm0,xmm1
  cvtsd2ss xmm8,xmm9
  cvtsd2ss xmm8,QWORD PTR [r12]
  cvtsi2sd xmm8,r9d
  cvtsi2sd xmm8,r9
  cvtsi2sd xmm8,DWORD PTR [r12]
  cvtsi2sd xmm8,QWORD PTR [r13]
  cvtsi2sd	xmm0, rax
  cvtsi2sd	xmm0, rdx
  cvtsi2ss xmm8,r9d
  cvtsi2ss xmm8,r9
  cvtsi2ss xmm8,DWORD PTR [r12]
  cvtsi2ss xmm8,QWORD PTR [r13]
  cvtss2sd xmm0,xmm1
  cvtss2sd xmm8,xmm9
  cvtss2sd xmm8,DWORD PTR [r12]
  cvttsd2si rax,xmm0
  cvttsd2si r8d,xmm9
  cvttsd2si r8,xmm9
  cvttsd2si r8d,QWORD PTR [r12]
  cvttsd2si r8,QWORD PTR [r13]
  cvttsd2si	rax, xmm0
  cvttss2si r8d,xmm9
  cvttss2si r8,xmm9
  cvttss2si r8d,DWORD PTR [r12]
  cvttss2si r8,DWORD PTR [r13]
  cwd
  cwde
  dec al
  dec r8
  div cl
  div cx
  div ecx
  div rcx
  divsd xmm0,xmm1
  divsd xmm8,xmm9
  divsd xmm8,QWORD PTR [r12]
  divss xmm0,xmm1
  divss xmm8,xmm9
  divss xmm8,DWORD PTR [r12]
  faddp
  faddp st(1),st(0)
  faddp st(2),st(0)
  faddp st(3),st(0)
  faddp st(4),st(0)
  faddp st(5),st(0)
  faddp st(6),st(0)
  faddp st(7),st(0)
  faddp	st(1), st
  fchs
  fdivp
  fdivp st(1),st(0)
  fdivp st(2),st(0)
  fdivp st(3),st(0)
  fdivp st(4),st(0)
  fdivp st(5),st(0)
  fdivp st(6),st(0)
  fdivp st(7),st(0)
  fdivrp
  fdivrp st(1),st(0)
  fdivrp st(2),st(0)
  fdivrp st(3),st(0)
  fdivrp st(4),st(0)
  fdivrp st(5),st(0)
  fdivrp st(6),st(0)
  fdivrp st(7),st(0)
  fild WORD PTR [rax]
  fild DWORD PTR [rax]
  fild QWORD PTR [rax]
  fild QWORD PTR [r13]
  fistp WORD PTR [rax]
  fistp DWORD PTR [rax]
  fistp QWORD PTR [rax]
  fistp QWORD PTR [r13]
  fistp	QWORD PTR -16[rbp]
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
  fld1
  fldcw WORD PTR [rax]
  fldcw WORD PTR [r13]
  fldcw	WORD PTR -4[rbp]
  fldcw	WORD PTR -2[rbp]
  fldz
  fmulp
  fmulp st(1),st(0)
  fmulp st(2),st(0)
  fmulp st(3),st(0)
  fmulp st(4),st(0)
  fmulp st(5),st(0)
  fmulp st(6),st(0)
  fmulp st(7),st(0)
  fnstcw WORD PTR [rax]
  fnstcw WORD PTR [r13]
  fnstcw	WORD PTR -2[rbp]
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
  fsubp
  fsubp st(1),st(0)
  fsubp st(2),st(0)
  fsubp st(3),st(0)
  fsubp st(4),st(0)
  fsubp st(5),st(0)
  fsubp st(6),st(0)
  fsubp st(7),st(0)
  fsubrp
  fsubrp st(1),st(0)
  fsubrp st(2),st(0)
  fsubrp st(3),st(0)
  fsubrp st(4),st(0)
  fsubrp st(5),st(0)
  fsubrp st(6),st(0)
  fsubrp st(7),st(0)
  fucomip st(0),st(0)
  fucomip st(0),st(1)
  fucomip st(0),st(2)
  fucomip st(0),st(3)
  fucomip st(0),st(4)
  fucomip st(0),st(5)
  fucomip st(0),st(6)
  fucomip st(0),st(7)
  fxch st(1)
  fxch
  fxch st(0)
  fxch st(2)
  fxch st(3)
  fxch st(4)
  fxch st(5)
  fxch st(6)
  fxch st(7)
  idiv cl
  idiv cx
  idiv ecx
  idiv rcx
  idiv	QWORD PTR [rbp-16]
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
  inc al
  inc r8
  inc WORD PTR [rcx]
  ja .Lyes_ja
  ja .Lend
  jae .Lyes_jae
  jae .Lend
  jb .Lyes_jb
  jb .Lend
  jbe .Lyes_jbe
  jbe .Lend
  jc .Lyes_jc
  jc .Lend
  je .Lyes_je
  je external
  je .Lend
  je .Ltarget
  je ext
  jg .Lyes_jg
  jg .Lend
  jge .Lyes_jge
  jge .Lend
  jge	.L2
  jl .Lyes_jl
  jl .Lend
  jle .Lyes_jle
  jle .Lend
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
  jna .Lyes_jna
  jna .Lend
  jnae .Lyes_jnae
  jnae .Lend
  jnb .Lyes_jnb
  jnb .Lend
  jnb	.L6
  jnbe .Lyes_jnbe
  jnbe .Lend
  jnc .Lyes_jnc
  jnc .Lend
  jne .Lyes_jne
  jne .Lend
  jng .Lyes_jng
  jng .Lend
  jnge .Lyes_jnge
  jnge .Lend
  jnl .Lyes_jnl
  jnl .Lend
  jnle .Lyes_jnle
  jnle .Lend
  jno .Lyes_jno
  jno .Lend
  jnp .Lyes_jnp
  jnp .Lend
  jns .Lyes_jns
  jns .Lend
  jnz .Lyes_jnz
  jnz .Lend
  jo .Lyes_jo
  jo .Lend
  jp .Lyes_jp
  jp .Lend
  jpe .Lyes_jpe
  jpe .Lend
  jpo .Lyes_jpo
  jpo .Lend
  js .Lyes_js
  js .Lend
  js	.L2
  jz .Lyes_jz
  jz .Lend
  lea ax,[rcx+8]
  lea eax,[rcx+8]
  lea rax,[rcx+rdx*4+16]
  lea rax,[rip+.Ltarget]
  lea rax,[rip+obj@GOTPCREL]
  lea rax,[rip+target]
  lea rax,[rip+ext]
  lea rax,[rax+t@tpoff]
  leave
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
  movaps xmm2,XMMWORD PTR [rax]
  movaps xmm0,XMMWORD PTR [rip+data+1]
  movaps XMMWORD PTR [rip+data+1],xmm0
  movaps xmm0,xmm1
  movaps xmm8,xmm9
  movaps xmm8,XMMWORD PTR [r12]
  movaps XMMWORD PTR [r13],xmm8
  movd xmm8,r9d
  movd r9d,xmm8
  movd xmm8,DWORD PTR [r12]
  movd DWORD PTR [r13],xmm8
  movq xmm8,r9
  movq r9,xmm8
  movq xmm8,xmm9
  movq xmm8,QWORD PTR [r12]
  movq QWORD PTR [r13],xmm8
  movsb
  movsd xmm1,QWORD PTR [rax]
  movsd xmm0,xmm1
  movsd xmm8,xmm9
  movsd xmm8,QWORD PTR [r12]
  movsd QWORD PTR [r13],xmm8
  movsd	QWORD PTR [rbp-8], xmm0
  movsd	xmm0, QWORD PTR [rbp-8]
  movsd	xmm1, QWORD PTR .LC0[rip]
  movss xmm15,xmm0
  movss xmm0,DWORD PTR [rax]
  movss xmm0,xmm1
  movss xmm8,xmm9
  movss xmm8,DWORD PTR [r12]
  movss DWORD PTR [r13],xmm8
  movsx ax,cl
  movsx eax,cl
  movsx rax,cl
  movsx eax,cx
  movsx rax,WORD PTR [rcx]
  movsx	eax, al
  movsxd rax,ecx
  movsxd r8,DWORD PTR [r12]
  movzx ax,cl
  movzx eax,cl
  movzx rax,cl
  movzx eax,cx
  movzx rax,WORD PTR [rcx]
  movzx eax,r8b
  movzx	eax, WORD PTR -2[rbp]
  movzx	eax, BYTE PTR [rax]
  mul cl
  mul cx
  mul ecx
  mul rcx
  mulsd xmm0,xmm1
  mulsd xmm8,xmm9
  mulsd xmm8,QWORD PTR [r12]
  mulss xmm0,xmm1
  mulss xmm8,xmm9
  mulss xmm8,DWORD PTR [r12]
  neg rax
  neg BYTE PTR [rcx]
  not rax
  not WORD PTR [rcx]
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
  pop rbx
  pop r8
  pop ax
  pop QWORD PTR [rcx]
  pop	rbp
  push rax
  push r8
  push ax
  push QWORD PTR [rcx]
  push -128
  push 128
  push	rbp
  pxor xmm0,XMMWORD PTR [rip+data+0]
  pxor xmm0,XMMWORD PTR [rip+data+1]
  pxor xmm0,xmm1
  pxor xmm8,xmm9
  pxor xmm8,XMMWORD PTR [r12]
  pxor	xmm0, xmm0
  sal r8,2
  sal	rax, 2
  sar rax,255
  sar r8,cl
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
  seta r8b
  setae r8b
  setb r8b
  setbe r8b
  setc r8b
  sete r8b
  sete al
  sete BYTE PTR [r12]
  sete ah
  sete spl
  setg r8b
  setge r8b
  setl r8b
  setle r8b
  setna r8b
  setnae r8b
  setnb r8b
  setnbe r8b
  setnc r8b
  setne r8b
  setng r8b
  setnge r8b
  setnl r8b
  setnle r8b
  setno r8b
  setnp r8b
  setns r8b
  setnz r8b
  seto r8b
  setp r8b
  setpe r8b
  setpo r8b
  sets r8b
  setz r8b
  shl rax,0
  shl eax,32
  shl rax,64
  shl r8,2
  shl BYTE PTR [rcx],1
  shr r8,1
  shr r8
  shr	rdx
  sqrtsd xmm0,xmm1
  sqrtsd xmm8,xmm9
  sqrtsd xmm8,QWORD PTR [r12]
  sqrtss xmm0,xmm1
  sqrtss xmm8,xmm9
  sqrtss xmm8,DWORD PTR [r12]
  std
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
  subsd xmm0,xmm1
  subsd xmm8,xmm9
  subsd xmm8,QWORD PTR [r12]
  subsd	xmm0, xmm1
  subss xmm0,xmm1
  subss xmm8,xmm9
  subss xmm8,DWORD PTR [r12]
  syscall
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
  ucomisd xmm0,xmm1
  ucomisd xmm8,xmm9
  ucomisd xmm8,QWORD PTR [r12]
  ucomiss xmm0,xmm1
  ucomiss xmm8,xmm9
  ucomiss xmm8,DWORD PTR [r12]
  ud2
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
  xorpd xmm0,XMMWORD PTR [rip+data+0]
  xorpd xmm0,XMMWORD PTR [rip+data+1]
  xorpd xmm0,xmm1
  xorpd xmm8,xmm9
  xorpd xmm8,XMMWORD PTR [r12]
  xorps xmm0,XMMWORD PTR [rip+data+0]
  xorps xmm0,XMMWORD PTR [rip+data+1]
  xorps xmm0,xmm1
  xorps xmm8,xmm9
  xorps xmm8,XMMWORD PTR [r12]
  mov eax, 1
  ret
  nop
sym_hidden: ret
sym_prot: ret
sym_int: ret
  mov eax, CONST_EIGHT
  call sym_func
  jmp sym_local
mov  rax, rbx
push -1
push [rbx]
ret# 공백 없이 붙은 주석
	mov edi, 42
	nop
	$tmp_9: nop
	ret
	call "count.0"
	jmp  .L.str
mov     eax, 0
mov     eax, 1234567
mov     eax, 017
mov     eax, 0xFF
mov     eax, 0Xab
mov     eax, 0b1010
mov     eax, 0B1
mov   eax, +(4)
mov  rax, QWORD PTR [rbx+rcx*8-16]
mov  rax, QWORD PTR[rbx]
lea  rax, [rip+msg@GOTPCREL]
mov  rax, OFFSET FLAT:msg
call puts@PLT
mov  rax, QWORD PTR fs:0
	ret # 따옴표 이름 라벨
call   "quoted.name"
a: nop
mov ah,r8b
same: nop
same: ret
mov [rax],1
b: ret
mov eax,rbx
f: nop
a: ret
add rax,0x100000000
add QWORD PTR [rax],QWORD PTR [rcx]
and rax,0x100000000
cbw ax
cqo rax
dec rax,1
div 5
movzx r8d,ah
idiv rax,rcx,rdx
imul al,cl
imul rax,rcx,0x100000000
inc 1
lea rax,rcx
mov QWORD PTR [rax],0x100000000
mov QWORD PTR [rax],QWORD PTR [rcx]
mov eax,rcx
movabs r8,rcx
movsx ax,ecx
movsxd rax,cx
movzx eax,1
movzx ax,ecx
mul rax,rcx
neg rax,1
not 1
pop 1
pop eax
push 0x100000000
push eax
sar rax,256
shl rax,dl
shr rax,rcx
xor eax,rcx
call eax
cld rax
cmove al,cl
cmove rax,1
cmove QWORD PTR [rax],rcx
cmovb al,cl
cmovbe al,cl
cmovl al,cl
cmovle al,cl
cmovo al,cl
cmovp al,cl
cmovs al,cl
cmp rax,0x100000000
cmp QWORD PTR [rax],QWORD PTR [rcx]
cmp [rax],1
cmp eax,rcx
je rax
jb rax
jbe rax
jl rax
jle rax
jmp eax
jo rax
jp rax
js rax
leave rax
sete 1
setb 1
setbe 1
setl 1
setle 1
seto 1
setp 1
sets 1
std 1
syscall 60
test rax,0x100000000
test QWORD PTR [rax],QWORD PTR [rcx]
ud2 1
addsd QWORD PTR [rax],xmm0
comiss DWORD PTR [rax],xmm0
cvtss2sd xmm0,QWORD PTR [rax]
cvtsi2sd xmm0,ax
cvttsd2si ax,xmm0
movaps xmm0,QWORD PTR [rax]
movd xmm0,ax
movq xmm0,ax
movsd QWORD PTR [rax],QWORD PTR [rcx]
movss xmm0,QWORD PTR [rax]
mulss xmm0,QWORD PTR [rax]
sqrtss xmm0,1
ucomisd xmm0,DWORD PTR [rax]
xorps xmm0,QWORD PTR [rax]
pxor xmm0,rax
faddp QWORD PTR [rax]
fchs st(0)
fdivp st(1),st(2)
fdivrp QWORD PTR [rax]
fild rax
fild TBYTE PTR [rax]
fistp rax
fistp TBYTE PTR [rax]
fld [rax]
fld XMMWORD PTR [rax]
fld1 st(0)
fldcw ax
fldcw DWORD PTR [rax]
fldz 0
fmulp st(1),st(2)
fnstcw DWORD PTR [rax]
fstp WORD PTR [rax]
fsubp st(1),st(2)
fsubrp QWORD PTR [rax]
fucomip st(1),st(0)
fucomip QWORD PTR [rax]
mov rax,QWORD PTR [rbx-2147483649]
mov rax,QWORD PTR [rbx+2147483648]
mov rax,QWORD PTR [rbp+0x100000000]
mov ah,BYTE PTR [r8]
add rax,2147483648
mov rax,QWORD PTR [rax-rcx*4]
mov rcx,QWORD PTR [rcx*4+2147483648]
mov rax,QWORD PTR fun@PLT[rip]
mov rax,QWORD PTR ext@GOTPCREL[rbx]
mov rax,QWORD PTR [rip+rax]
mov rax,QWORD PTR [rip+rcx*4]
mov rax,QWORD PTR [rip+2147483648]
mov QWORD PTR [rax],2147483648
mov rax,QWORD PTR [rax+rbx+rcx]
mov eax,QWORD PTR [rax]
mov rax, rbx
mov eax, 1
mov rax, [rbx+rcx*8+16]
mov ax, bx
push rbp # 스택에 rbp 보관
lea rdi, msg[rip] # 아직 모르는 msg 주소
call puts # 주소를 모르는 puts
xor eax, eax # 돌려줄 값 0
pop rbp # 보관한 rbp 되돌림
ret # 부른 곳으로
callprobe: call .Linner
.Lafter: ret
.Linner: lea rax,.Lafter[rip]
cmp QWORD PTR [rsp],rax
sete al # 같으면 1
movzx eax,al # 영으로 넓혀 반환
ret # ② 내부 복귀
sext: mov al,-1
movsx rax,al
ret
zext: mov al,-1
movzx eax,al
mov eax,42
mov ax,42
mov al,42
mov r8,rax
mov r15d,eax
mov ah,bl
mov spl,al
movss xmm15,xmm0
fld st(1)
axwrite: mov rax,-1
alwrite: mov rax,-1
eaxwrite: mov rax,-1
mov rax,rbx
mov rax,QWORD PTR [rbx]
mov QWORD PTR [rbx],rax
mov rax,QWORD PTR [rbx+8]
mov BYTE PTR [rax],1
pushpop: mov rdx,rsp
push 42
mov rcx,rsp
sub rdx,rcx
pop rax
sete al
flags: mov al,127
add al,1
mov al,0
sub al,1
setc dil
movzx edi,dil
mov eax,60
syscall
compare: xor eax,eax
cmp dil,sil
setb al
setl dl
cvttsd2si rax,xmm0
movss xmm0,DWORD PTR [rax]
movsd xmm1,QWORD PTR [rax]
movaps xmm2,XMMWORD PTR [rax]
x87sum: fld1
fld1
faddp st(1),st
mov rax,QWORD PTR ext@GOTPCREL[rip]
mov eax,DWORD PTR [rax]
call fun@PLT
mov eax,DWORD PTR fs:t@tpoff
mov rax,QWORD PTR t@gottpoff[rip]
  a: b: mov rax, 1
	first: second: mov edi, 42# tail
Name: nop
name: ret
.Lbegin: nop
jmp .Lbegin
"name": ret
mov rax,[rbx]
nop
anchor: ret
local0: nop
.Lgone: nop
weak0: ret
.Lx: nop
.Lx: ret
lea rax,[rip+ext]
_start: ret
g: ret
call g
push r8
mov QWORD PTR fs:[r13+r12*4+128],42
mov edi,42
mov al,bl
mov ax,bx
mov eax,ebx
push rax
push ax
movss xmm8,xmm9
movsd xmm8,xmm9
ucomisd xmm8,xmm9
movq xmm8,r9
mov rax,QWORD PTR fs:[rbp-8]
mov ax,WORD PTR fs:[r8]
movsb
mov rax,r8
mov r8,QWORD PTR [r12+r9*4]
mov bpl,al
mov sil,al
mov dil,al
mov al,ah
mov r8b,al
mov rax,QWORD PTR [rbx+128]
mov rax,rsp
mov rax,r12
add rbx,1
sub rbx,1
cmp rbx,1
mov rax,QWORD PTR [rbx+rcx*1+16]
mov rax,QWORD PTR [rbx+rcx*2+16]
mov rax,QWORD PTR [rbx+rcx*4+16]
mov rax,QWORD PTR [rbx+rcx*8+16]
mov rax,QWORD PTR [rax+r12*8]
mov rax,QWORD PTR [r13+r12*8]
mov eax,100
mov r12d,3
mov edi,eax
mov rax,QWORD PTR [rcx*4+16]
mov rax,QWORD PTR [r12*8]
mov rax,QWORD PTR [0x12345678]
mov rax,QWORD PTR [rbp]
mov rax,QWORD PTR [r13]
mov rax,QWORD PTR [rsp]
mov rax,QWORD PTR [r12]
add rbx,-129
add rbx,-128
add rbx,127
add rbx,128
add eax,0xffffffff
add rax,0xffffffffffffffff
add eax,128
add rax,127
add rax,128
test rax,1
test rbx,1
add bl,1
mov ax,0x1234
mov eax,0x12345678
mov rax,-1
mov rax,2147483648
movabs rax,1
mov rax,0xffffffffffffffff
mov rax,0xffffffff
mov eax,0xffffffff
add rax,OFFSET FLAT:ext
mov rax,OFFSET FLAT:ext
movabs rax,OFFSET FLAT:ext
mov eax,OFFSET FLAT:ext
imul rax,rbx,127
imul rax,rbx,128
jmp .Ltarget
.Ltarget: ret
je .Ltarget
jmp ext
je ext
call .Ltarget
jmp .Lmissing
_start: jmp ext
mov rax,QWORD PTR [rax]
mov rax,QWORD PTR [rbx+16]
mov rax,QWORD PTR [rbx-8]
mov WORD PTR [rax],1
mov DWORD PTR [rax],1
mov QWORD PTR [rax],1
mov rax,QWORD PTR [rax+rsp]
mov rax,QWORD PTR [rsp+rax]
mov rax,QWORD PTR [rbp+128]
mov rax,QWORD PTR [r13+128]
mov rax,QWORD PTR [rsp+128]
mov rax,QWORD PTR [r12+128]
mov rcx,QWORD PTR [0x7fffffff]
mov rcx,QWORD PTR [-2147483648]
mov rax,QWORD PTR [rip+16]
mov rax,QWORD PTR [rip]
lea rax,[rip+.Ltarget]
mov rax,QWORD PTR [rip+ext]
mov BYTE PTR [rip+ext],1
mov QWORD PTR [rip+ext],1
jmp fun@PLT
lea rax,[rax+t@tpoff]
call fun@PLT+4
mov rax,QWORD PTR [rip+ext@GOTPCREL+8]
mov rax,QWORD PTR [rbp-129]
mov rax,QWORD PTR [rbp-128]
mov rax,QWORD PTR [rbp+127]
mov rax,QWORD PTR [rbx-2147483648]
mov rax,QWORD PTR [rbx+2147483647]
mov rax,QWORD PTR [rbp+ext]
mov rax,QWORD PTR [r13+ext+8]
mov rax,QWORD PTR [rbx+.Lend-.Lbegin]
mov rax,QWORD PTR [rcx]
mov QWORD PTR [rcx],rax
mov BYTE PTR [rcx],42
mov al,cl
mov ax,cx
mov eax,ecx
mov rax,rcx
mov eax,0x1234
mov rax,42
movabs rax,42
movabs rax,0x0123456789abcdef
movabs al,BYTE PTR [0x123456789abcdef0]
movabs BYTE PTR [0x123456789abcdef0],al
movabs rax,QWORD PTR [0x123456789abcdef0]
movabs QWORD PTR [0x123456789abcdef0],rax
movzx ax,cl
movzx eax,cl
movzx rax,cl
movzx eax,cx
movzx rax,WORD PTR [rcx]
mov cl,0x80
movsx ax,cl
movsx eax,cl
movsx rax,cl
movsx eax,cx
movsx rax,WORD PTR [rcx]
movsxd rax,ecx
movsxd r8,DWORD PTR [r12]
mov ecx,-128
lea ax,[rcx+8]
lea eax,[rcx+8]
lea rax,[rcx+rdx*4+16]
mov ecx,4096
mov edx,3
pop r8
pop ax
push QWORD PTR [rcx]
pop QWORD PTR [rcx]
push -128
push 128
mov r8,rsp
mov rdx,r8
sub rdx,rsp
movzx eax,ax
push rsp
sub rax,r8
pop rsp
sub rsp,16
mov QWORD PTR [rsp],42
mov QWORD PTR [rsp+8],7
pop QWORD PTR [rsp]
add rsp,8
cbw
cwde
cdqe
mov rax,0
mov al,0x80
mov ax,0xff80
mov eax,-128
cwd
cdq
cqo
mov eax,0xffef
mov eax,-17
mov rax,-17
add rax,QWORD PTR [r8]
add QWORD PTR [r8],rax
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
add rax,7
sub rax,QWORD PTR [r8]
sub QWORD PTR [r8],rax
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
sub rax,7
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
add r8,r9
sub r8,r9
adc r8,r9
sbb r8,r9
add r8,-129
add r8,-128
add r8,127
add r8,128
sub rax,128
mov eax,255
mov eax,127
mov eax,7
adc rax,5
mov eax,0
sbb rax,5
mov eax,15
inc al
dec al
inc r8
dec r8
inc WORD PTR [rcx]
inc rax
dec rax
neg rax
not rax
neg BYTE PTR [rcx]
not WORD PTR [rcx]
mov rax,5
mov eax,128
neg al
and rax,QWORD PTR [r8]
and QWORD PTR [r8],rax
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
and rax,7
or rax,QWORD PTR [r8]
or QWORD PTR [r8],rax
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
or rax,7
xor rax,QWORD PTR [r8]
xor QWORD PTR [r8],rax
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
xor rax,7
and r8,r9
or r8,r9
xor r8,r9
and rax,128
or BYTE PTR [rcx],1
xor eax,eax
mov eax,0xf0
and rax,0x3c
or rax,0x3c
xor rax,0x3c
shl r8,2
sal r8,2
shr r8,1
shr r8
sar r8,cl
shl BYTE PTR [rcx],1
mov rax,-16
shr rax,2
mov ecx,2
sar rax,cl
shl eax,32
mov eax,3
shl rax,64
shl eax,0
sar rax,2
mov ecx,4
idiv rcx
imul cl
imul cx
imul ecx
imul rcx
imul ax,cx
imul eax,ecx
imul r8,r9
imul r8,r9,-128
imul r8,r9,128
imul rax,7
imul eax,DWORD PTR [rcx],3
mov rax,-7
mov ecx,5
imul rax,rcx
mov rax,99
mov rcx,-7
imul rax,rcx,5
mov rax,0x7fffffffffffffff
imul rax,2
mul cl
mul cx
mul ecx
mul rcx
div cl
div cx
div ecx
div rcx
idiv cl
idiv cx
idiv ecx
mov eax,17
xor edx,edx
mov al,-17
mov edx,4
xor ecx,ecx
xor edi,edi
mov edx,5
mov rax,0x8000000000000000
mov rcx,-1
cmp rax,rcx
cmp QWORD PTR [r8],rax
cmp rax,QWORD PTR [r8]
test rax,rcx
test QWORD PTR [r8],rax
test rax,7
cmp r8,-129
cmp r8,-128
cmp r8,127
cmp r8,128
test r8,1
test rax,-2147483648
test rax,2147483647
mov eax,0x80
cmp al,127
test al,0x0f
movabs rax,0x8000000000000000
cmovl eax,eax
jl .Lyes
ud2
movzx edx,dl
jmp .Lend
jmp rax
jmp QWORD PTR [r12]
jmp external
call external
call external@PLT
je external
call .Lend
call rax
call QWORD PTR [r12]
leave
sub rsp,8
call .Linner
jmp .Ldone
lea rdx,[rip+.Lreturn]
sub rax,rdx
push rbp
mov rbp,rsp
ret 8
cld
std
mov rcx,rdx
mov esi,17
mov edi,33
mov rax,rsi
mov rdx,rdi
lea rsi,[rip+src]
lea rdi,[rip+dst]
mov ecx,7
movzx eax,BYTE PTR [rip+dst]
mov rdx,rcx
shr rax,10
and eax,1
pop rdx
shr rdx,10
and edx,1
cmp eax,eax
jo .Lend
jo .Lyes_jo
mov eax,1
jb .Lend
jb .Lyes_jb
je .Lend
je .Lyes_je
jbe .Lend
jbe .Lyes_jbe
js .Lend
js .Lyes_js
jp .Lend
jp .Lyes_jp
jl .Lend
jl .Lyes_jl
jle .Lend
jle .Lyes_jle
seto r8b
movzx eax,r8b
setb r8b
sete r8b
sete BYTE PTR [r12]
sete ah
sete spl
setbe r8b
sets r8b
setp r8b
setl r8b
setle r8b
cmovo r8,r9
mov r8d,10
mov r9d,20
cmovb r8,r9
cmove r8,r9
mov ecx,42
cmp ecx,ecx
cmovne eax,ecx
cmovne rax,rcx
cmovne rax,QWORD PTR [rax]
cmove ax,cx
cmove eax,ecx
cmove rax,rcx
cmove r8,QWORD PTR [r12]
cmovne ax,cx
cmovbe r8,r9
cmovs r8,r9
cmovp r8,r9
cmovl r8,r9
cmovle r8,r9
movaps xmm0,XMMWORD PTR [rsi]
movaps xmm1,XMMWORD PTR [rdx]
mov rax,QWORD PTR [rsi]
mov r8b,127
add r8b,1
pop r10
movss xmm0,xmm1
movss xmm8,DWORD PTR [r12]
movss DWORD PTR [r13],xmm8
movsd xmm0,xmm1
movsd xmm8,QWORD PTR [r12]
movsd QWORD PTR [r13],xmm8
movss xmm0,DWORD PTR [rdx]
movsd xmm0,QWORD PTR [rdx]
movss DWORD PTR [rdi+48],xmm1
movsd QWORD PTR [rdi+48],xmm1
movaps xmm0,xmm1
movaps xmm8,xmm9
movaps xmm8,XMMWORD PTR [r12]
movaps XMMWORD PTR [r13],xmm8
movaps XMMWORD PTR [rdi+48],xmm0
movaps xmm0,XMMWORD PTR [rip+data+1]
movaps XMMWORD PTR [rip+data+1],xmm0
movd xmm8,r9d
movd r9d,xmm8
movd xmm8,DWORD PTR [r12]
movd DWORD PTR [r13],xmm8
movq r9,xmm8
movq xmm8,xmm9
movq xmm8,QWORD PTR [r12]
movq QWORD PTR [r13],xmm8
movd xmm0,eax
movq xmm0,rax
movq xmm0,xmm1
movq xmm0,QWORD PTR [rdx]
movd eax,xmm1
movq rax,xmm1
cvtsi2ss xmm8,r9d
cvtsi2ss xmm8,r9
cvtsi2ss xmm8,DWORD PTR [r12]
cvtsi2ss xmm8,QWORD PTR [r13]
cvtsi2sd xmm8,r9d
cvtsi2sd xmm8,r9
cvtsi2sd xmm8,DWORD PTR [r12]
cvtsi2sd xmm8,QWORD PTR [r13]
cvtsi2ss xmm0,eax
cvtsi2sd xmm0,eax
cvtsi2ss xmm0,rax
cvtsi2sd xmm0,rax
cvtsi2ss xmm0,1
cvttss2si r8d,xmm9
cvttss2si r8,xmm9
cvttss2si r8d,DWORD PTR [r12]
cvttss2si r8,DWORD PTR [r13]
cvttsd2si r8d,xmm9
cvttsd2si r8,xmm9
cvttsd2si r8d,QWORD PTR [r12]
cvttsd2si r8,QWORD PTR [r13]
cvttsd2si eax,xmm1
cvttsd2si rax,xmm1
cvtss2sd xmm0,xmm1
cvtss2sd xmm8,xmm9
cvtss2sd xmm8,DWORD PTR [r12]
cvtsd2ss xmm0,xmm1
cvtsd2ss xmm8,xmm9
cvtsd2ss xmm8,QWORD PTR [r12]
cvtss2sd xmm0,DWORD PTR [rdx]
cvtsd2ss xmm0,QWORD PTR [rdx]
movaps xmm0,XMMWORD PTR [rip+data]
movaps xmm1,XMMWORD PTR [rip+one]
cvtss2sd xmm0,xmm0
movaps XMMWORD PTR [rip+out],xmm0
addss xmm0,xmm1
addss xmm8,xmm9
addss xmm8,DWORD PTR [r12]
subsd xmm0,xmm1
addsd xmm0,xmm1
addsd xmm8,xmm9
addsd xmm8,QWORD PTR [r12]
subss xmm0,xmm1
subss xmm8,xmm9
subss xmm8,DWORD PTR [r12]
subsd xmm8,xmm9
subsd xmm8,QWORD PTR [r12]
addss DWORD PTR [rax],DWORD PTR [rcx]
mulss xmm0,xmm1
mulss xmm8,xmm9
mulss xmm8,DWORD PTR [r12]
divsd xmm0,xmm1
mulsd xmm0,xmm1
mulsd xmm8,xmm9
mulsd xmm8,QWORD PTR [r12]
divss xmm0,xmm1
divss xmm8,xmm9
divss xmm8,DWORD PTR [r12]
divsd xmm8,xmm9
divsd xmm8,QWORD PTR [r12]
pxor xmm1,xmm1
sqrtss xmm0,xmm1
sqrtss xmm8,xmm9
sqrtss xmm8,DWORD PTR [r12]
sqrtsd xmm0,xmm1
sqrtsd xmm8,xmm9
sqrtsd xmm8,QWORD PTR [r12]
sqrtss xmm0,xmm0
ucomiss xmm0,xmm1
ucomiss xmm8,xmm9
ucomiss xmm8,DWORD PTR [r12]
ucomisd xmm0,xmm1
ucomisd xmm8,QWORD PTR [r12]
comiss xmm0,xmm1
comiss xmm8,xmm9
comiss xmm8,DWORD PTR [r12]
comisd xmm0,xmm1
comisd xmm8,xmm9
comisd xmm8,QWORD PTR [r12]
xorps xmm0,xmm1
xorps xmm8,xmm9
xorps xmm8,XMMWORD PTR [r12]
pxor xmm0,xmm1
xorpd xmm0,xmm1
xorpd xmm8,xmm9
xorpd xmm8,XMMWORD PTR [r12]
pxor xmm8,xmm9
pxor xmm8,XMMWORD PTR [r12]
xorps xmm0,XMMWORD PTR [rip+data+1]
xorpd xmm0,XMMWORD PTR [rip+data+1]
pxor xmm0,XMMWORD PTR [rip+data+1]
xorps xmm0,xmm0
xorpd xmm0,xmm0
pxor xmm0,xmm0
xorpd XMMWORD PTR [rax],xmm0
fld DWORD PTR [rax]
fld QWORD PTR [rax]
fld TBYTE PTR [rax]
fstp DWORD PTR [rax]
fstp QWORD PTR [rax]
fstp TBYTE PTR [rax]
fstp st(0)
fstp st(1)
fstp st(2)
fstp st(3)
fstp st(4)
fstp st(5)
fstp st(6)
fstp st(7)
fstp TBYTE PTR [r13]
fld DWORD PTR [rsi]
fld QWORD PTR [rsi]
fld st(7)
fld TBYTE PTR [rsi]
fld TBYTE PTR [rdx]
fstp TBYTE PTR [rdi]
	fld	TBYTE PTR 16[rbp]
	fld	TBYTE PTR 32[rbp]
	faddp	st(1), st
fstp DWORD PTR [rdi]
fstp QWORD PTR [rdi]
fld TBYTE PTR [r13]
fild WORD PTR [rax]
fild DWORD PTR [rax]
fild QWORD PTR [rax]
fild QWORD PTR [r13]
fild WORD PTR [rsi]
fild DWORD PTR [rsi]
fild QWORD PTR [rsi]
fild QWORD PTR [rip+maximum]
fistp WORD PTR [rax]
fistp DWORD PTR [rax]
fistp QWORD PTR [rax]
fistp QWORD PTR [r13]
fistp QWORD PTR [rdi]
fistp WORD PTR [rdi]
fistp DWORD PTR [rdi]
fistp WORD PTR [rip+result]
fldz
faddp st(1),st(0)
faddp
fmulp st(1),st(0)
faddp st(7),st(0)
fmulp st(7),st(0)
fld TBYTE PTR [rip+twelve]
fld TBYTE PTR [rip+three]
faddp st(2),st(0)
fld TBYTE PTR [rip+number]
fsubp st(1),st(0)
fsubrp st(1),st(0)
fsubp
fsubrp
fdivp st(1),st(0)
fdivrp st(1),st(0)
fdivp
fdivrp
fucomip st(0),st(0)
fucomip st(0),st(1)
fucomip st(0),st(2)
fucomip st(0),st(3)
fucomip st(0),st(4)
fucomip st(0),st(5)
fucomip st(0),st(6)
fucomip st(0),st(7)
pop QWORD PTR [rip+result+8]
fld TBYTE PTR [rip+special]
fxch
fxch st(7)
fchs
fxch st(0)
fxch st(1)
fnstcw WORD PTR [rax]
fnstcw WORD PTR [r13]
fldcw WORD PTR [rax]
fldcw WORD PTR [r13]
fstp DWORD PTR [rip+result]
fnstcw WORD PTR [rip+result]
fldcw WORD PTR [rip+newcw]
fnstcw WORD PTR [rdi]
mov ax,WORD PTR [rdi]
or ax,0x0c00
mov WORD PTR [rdi+2],ax
fldcw WORD PTR [rdi+2]
fnstcw WORD PTR [rdi+16]
mov ax,WORD PTR [rdi+16]
mov WORD PTR [rdi+18],ax
fldcw WORD PTR [rdi+18]
fldcw WORD PTR [rdi+16]
	fnstcw	WORD PTR -2[rbp]
	movzx	eax, WORD PTR -2[rbp]
	or	ah, 12
	mov	WORD PTR -4[rbp], ax
	fldcw	WORD PTR -4[rbp]
	fistp	QWORD PTR -16[rbp]
	fldcw	WORD PTR -2[rbp]
	mov	rax, QWORD PTR -16[rbp]
f: ret
g: nop
l: nop
w: ret
x: ret
h: nop
p: nop
i: ret
movabs rax,OFFSET FLAT:ext+8
mov eax,OFFSET FLAT:ext+4
mov rax,OFFSET FLAT:ext-8
mov rcx,QWORD PTR [ext]
mov DWORD PTR [rip+ext],7
call fun
mov rax,QWORD PTR [rip+fun@PLT]
_start: lea rax,[rip+target]
target: nop
mov rax,QWORD PTR obj@GOTPCREL[rip]
mov eax,DWORD PTR obj@GOTPCREL[rip]
lea rax,[rip+obj@GOTPCREL]
mov rax,QWORD PTR [rip+obj@GOTPCREL+8]
mov rax,QWORD PTR fs:0
mov eax,DWORD PTR fs:[rax]
mov eax,DWORD PTR fs:[t@tpoff+4]
mov eax, rbx
add rax, 0x100000000
mov rax,[rax+rbx]
mov rax,[rax+rbx+rcx]
mov rax,[rax*2+rbx*4]
.Lend: ret
mov rdx,QWORD PTR ext@GOTPCREL[rip]
add eax,DWORD PTR [rdx]
	push	rbp
	mov	rbp, rsp
	mov	eax, 42
	pop	rbp
	mov	QWORD PTR [rbp-8], rdi
	mov	QWORD PTR [rbp-16], rsi
	mov	rax, QWORD PTR [rbp-8]
	cmp	rax, QWORD PTR [rbp-16]
	jge	.L2
	cqo
	idiv	QWORD PTR [rbp-16]
	jmp	.L3
	sal	rax, 2
	xor	rax, QWORD PTR [rbp-16]
	mov	edx, DWORD PTR "g"[rip]
	mov	eax, DWORD PTR "z"[rip]
	add	edx, eax
	mov	rax, QWORD PTR "s"[rip]
	movzx	eax, BYTE PTR [rax]
	movsx	eax, al
	add	eax, edx
	test	rax, rax
	js	.L2
	pxor	xmm0, xmm0
	cvtsi2sd	xmm0, rax
	jmp	.L4
	mov	rdx, rax
	shr	rdx
	and	eax, 1
	or	rdx, rax
	cvtsi2sd	xmm0, rdx
	addsd	xmm0, xmm0
	movsd	QWORD PTR [rbp-8], xmm0
	movsd	xmm0, QWORD PTR [rbp-8]
	comisd	xmm0, QWORD PTR .LC0[rip]
	jnb	.L6
	cvttsd2si	rax, xmm0
	jmp	.L7
	movsd	xmm1, QWORD PTR .LC0[rip]
	subsd	xmm0, xmm1
	movabs	rdx, -9223372036854775808
	xor	rax, rdx
	fld	TBYTE PTR [rbp+16]
	fld	TBYTE PTR [rbp+32]
	mov	edi, OFFSET FLAT:.LC0
	call	"puts"
	mov	eax, 0
mov edi, OFFSET FLAT:.LC0
call "puts"
mov eax, 0
call target
jmp target
target: ret
x: mov rax, fs:[rbx+8]  # 값 읽기
mov rax, fs:0
mov rax, fs :0
mov rax, fs : 0
mov rax ,rbx
mov rax, 0x10
mov eax, OFFSET FLAT:msg
mov eax, OFFSET FLAT : msg
	adc  # c
	add  # c
	addsd  # c
	addss  # c
	and  # c
	call  # c
	cbw  # c
	cdq  # c
	cdqe  # c
	cld  # c
	cmova  # c
	cmovae  # c
	cmovb  # c
	cmovbe  # c
	cmovc  # c
	cmove  # c
	cmovg  # c
	cmovge  # c
	cmovl  # c
	cmovle  # c
	cmovna  # c
	cmovnae  # c
	cmovnb  # c
	cmovnbe  # c
	cmovnc  # c
	cmovne  # c
	cmovng  # c
	cmovnge  # c
	cmovnl  # c
	cmovnle  # c
	cmovno  # c
	cmovnp  # c
	cmovns  # c
	cmovnz  # c
	cmovo  # c
	cmovp  # c
	cmovpe  # c
	cmovpo  # c
	cmovs  # c
	cmovz  # c
	cmp  # c
	comisd  # c
	comiss  # c
	cqo  # c
	cvtsd2ss  # c
	cvtsi2sd  # c
	cvtsi2ss  # c
	cvtss2sd  # c
	cvttsd2si  # c
	cvttss2si  # c
	cwd  # c
	cwde  # c
	dec  # c
	div  # c
	divsd  # c
	divss  # c
	faddp  # c
	fchs  # c
	fdivp  # c
	fdivrp  # c
	fild  # c
	fistp  # c
	fld  # c
	fld1  # c
	fldcw  # c
	fldz  # c
fmulp
	fmulp  # c
	fnstcw  # c
	fstp  # c
	fsubp  # c
	fsubrp  # c
	fucomip  # c
	fxch  # c
	idiv  # c
	imul  # c
	inc  # c
	ja  # c
	jae  # c
	jb  # c
	jbe  # c
	jc  # c
	je  # c
	jg  # c
	jge  # c
	jl  # c
	jle  # c
	jmp  # c
	jna  # c
	jnae  # c
	jnb  # c
	jnbe  # c
	jnc  # c
	jne  # c
	jng  # c
	jnge  # c
	jnl  # c
	jnle  # c
	jno  # c
	jnp  # c
	jns  # c
	jnz  # c
	jo  # c
	jp  # c
	jpe  # c
	jpo  # c
	js  # c
	jz  # c
	lea  # c
	leave  # c
	mov  # c
	movabs  # c
	movaps  # c
	movd  # c
	movq  # c
	movsb  # c
	movsd  # c
	movss  # c
	movsx  # c
	movsxd  # c
	movzx  # c
	mul  # c
	mulsd  # c
	mulss  # c
	neg  # c
	nop  # c
	not  # c
	or  # c
	pop  # c
	push  # c
	pxor  # c
	ret  # c
	sal  # c
	sar  # c
	sbb  # c
	seta  # c
	setae  # c
	setb  # c
	setbe  # c
	setc  # c
	sete  # c
	setg  # c
	setge  # c
	setl  # c
	setle  # c
	setna  # c
	setnae  # c
	setnb  # c
	setnbe  # c
	setnc  # c
	setne  # c
	setng  # c
	setnge  # c
	setnl  # c
	setnle  # c
	setno  # c
	setnp  # c
	setns  # c
	setnz  # c
	seto  # c
	setp  # c
	setpe  # c
	setpo  # c
	sets  # c
	setz  # c
	shl  # c
	shr  # c
	sqrtsd  # c
	sqrtss  # c
	std  # c
	sub  # c
	subsd  # c
	subss  # c
	syscall  # c
	test  # c
	ucomisd  # c
	ucomiss  # c
	ud2  # c
	xor  # c
	xorpd  # c
	xorps  # c
push ah
push al
push bh
push bl
push bp
push bpl
push bx
push ch
push cl
push cx
push dh
push di
push dil
push dl
push dx
push ebp
push ebx
push ecx
push edi
push edx
push esi
push esp
push r10
push r10b
push r10d
push r10w
push r11
push r11b
push r11d
push r11w
push r12
push r12b
push r12d
push r12w
push r13
push r13b
push r13d
push r13w
push r14
push r14b
push r14d
push r14w
push r15
push r15b
push r15d
push r15w
push r8b
push r8d
push r8w
push r9
push r9b
push r9d
push r9w
push rbx
push rcx
push rdi
push rdx
push rsi
push si
push sil
push sp
push spl
push st
push xmm0
push xmm1
push xmm10
push xmm11
push xmm12
push xmm13
push xmm14
push xmm15
push xmm2
push xmm3
push xmm4
push xmm5
push xmm6
push xmm7
push xmm8
push xmm9
mov eax, BYTE PTR [rax]
mov eax, BYTE  PTR[rax]
mov eax,BYTE	PTR	[rax+8]
mov eax, WORD PTR [rax]
mov eax, WORD  PTR[rax]
mov eax,WORD	PTR	[rax+8]
mov eax, DWORD PTR [rax]
mov eax, DWORD  PTR[rax]
mov eax,DWORD	PTR	[rax+8]
mov eax, QWORD PTR [rax]
mov eax, QWORD  PTR[rax]
mov eax,QWORD	PTR	[rax+8]
mov eax, XMMWORD PTR [rax]
mov eax, XMMWORD  PTR[rax]
mov eax,XMMWORD	PTR	[rax+8]
mov eax, TBYTE PTR [rax]
mov eax, TBYTE  PTR[rax]
mov eax,TBYTE	PTR	[rax+8]
jmp $.
"$." : nop
$. : $.: ret
jmp bzabZ_Z8
"bzabZ_Z8" : nop
bzabZ_Z8 : bzabZ_Z8: ret
jmp _
"_" : nop
_ : _: ret
jmp zZ$_b9
"zZ$_b9" : nop
zZ$_b9 : zZ$_b9: ret
jmp Z
"Z" : nop
Z : Z: ret
jmp Az
"Az" : nop
Az : Az: ret
jmp a$zZ$910
"a$zZ$910" : nop
a$zZ$910 : a$zZ$910: ret
jmp zZzz9az
"zZzz9az" : nop
zZzz9az : zZzz9az: ret
jmp .1aba_Az_
".1aba_Az_" : nop
.1aba_Az_ : .1aba_Az_: ret
jmp Zz
"Zz" : nop
Zz : Zz: ret
jmp b0.a$18$
"b0.a$18$" : nop
b0.a$18$ : b0.a$18$: ret
jmp _ba__a
"_ba__a" : nop
_ba__a : _ba__a: ret
jmp A81$988$
"A81$988$" : nop
A81$988$ : A81$988$: ret
jmp .zb.b$b
".zb.b$b" : nop
.zb.b$b : .zb.b$b: ret
jmp $$zb989
"$$zb989" : nop
$$zb989 : $$zb989: ret
jmp ZAz
"ZAz" : nop
ZAz : ZAz: ret
jmp Z1.$aA0_
"Z1.$aA0_" : nop
Z1.$aA0_ : Z1.$aA0_: ret
jmp aZ0Az9
"aZ0Az9" : nop
aZ0Az9 : aZ0Az9: ret
jmp a08$bz_z8
"a08$bz_z8" : nop
a08$bz_z8 : a08$bz_z8: ret
jmp az1.
"az1." : nop
az1. : az1.: ret
jmp A01
"A01" : nop
A01 : A01: ret
jmp z80z1
"z80z1" : nop
z80z1 : z80z1: ret
jmp A
"A" : nop
A : A: ret
jmp $98a0
"$98a0" : nop
$98a0 : $98a0: ret
jmp .Za$z19a
".Za$z19a" : nop
.Za$z19a : .Za$z19a: ret
jmp z
"z" : nop
z : z: ret
jmp b$9az91Zz
"b$9az91Zz" : nop
b$9az91Zz : b$9az91Zz: ret
jmp $baAZZb
"$baAZZb" : nop
$baAZZb : $baAZZb: ret
jmp b
"b" : nop
b : b: ret
jmp A9
"A9" : nop
A9 : A9: ret
jmp _8Z8$Z
"_8Z8$Z" : nop
_8Z8$Z : _8Z8$Z: ret
jmp AaZ
"AaZ" : nop
AaZ : AaZ: ret
jmp A1__ba1.A
"A1__ba1.A" : nop
A1__ba1.A : A1__ba1.A: ret
jmp aZza
"aZza" : nop
aZza : aZza: ret
jmp _89a1
"_89a1" : nop
_89a1 : _89a1: ret
jmp z.b809
"z.b809" : nop
z.b809 : z.b809: ret
jmp zA.z
"zA.z" : nop
zA.z : zA.z: ret
jmp z$1
"z$1" : nop
z$1 : z$1: ret
jmp a
"a" : nop
a : a: ret
jmp $.0
"$.0" : nop
$.0 : $.0: ret
jmp az99
"az99" : nop
az99 : az99: ret
jmp z9Z
"z9Z" : nop
z9Z : z9Z: ret
jmp $a
"$a" : nop
$a : $a: ret
jmp A08.9b1
"A08.9b1" : nop
A08.9b1 : A08.9b1: ret
jmp zbA$AA..1
"zbA$AA..1" : nop
zbA$AA..1 : zbA$AA..1: ret
jmp .zb_zA
".zb_zA" : nop
.zb_zA : .zb_zA: ret
jmp .8b8zz90
".8b8zz90" : nop
.8b8zz90 : .8b8zz90: ret
jmp $8
"$8" : nop
$8 : $8: ret
jmp bA
"bA" : nop
bA : bA: ret
jmp aA09
"aA09" : nop
aA09 : aA09: ret
jmp A8a.9Zz1
"A8a.9Zz1" : nop
A8a.9Zz1 : A8a.9Zz1: ret
jmp bAA_b
"bAA_b" : nop
bAA_b : bAA_b: ret
jmp z0Z
"z0Z" : nop
z0Z : z0Z: ret
jmp .
"." : nop
. : .: ret
jmp b.
"b." : nop
b. : b.: ret
jmp a.900z
"a.900z" : nop
a.900z : a.900z: ret
jmp .a.Z$Zz
".a.Z$Zz" : nop
.a.Z$Zz : .a.Z$Zz: ret
jmp _Z810A
"_Z810A" : nop
_Z810A : _Z810A: ret
jmp z8190Az
"z8190Az" : nop
z8190Az : z8190Az: ret
jmp Aa1Ab98
"Aa1Ab98" : nop
Aa1Ab98 : Aa1Ab98: ret
jmp _bA08b__
"_bA08b__" : nop
_bA08b__ : _bA08b__: ret
jmp _$a8Z.__
"_$a8Z.__" : nop
_$a8Z.__ : _$a8Z.__: ret
jmp Z8
"Z8" : nop
Z8 : Z8: ret
jmp ZaA1
"ZaA1" : nop
ZaA1 : ZaA1: ret
jmp a9$a.1zaA
"a9$a.1zaA" : nop
a9$a.1zaA : a9$a.1zaA: ret
jmp a8z_$A_Aa
"a8z_$A_Aa" : nop
a8z_$A_Aa : a8z_$A_Aa: ret
jmp $A9a8A
"$A9a8A" : nop
$A9a8A : $A9a8A: ret
jmp $0
"$0" : nop
$0 : $0: ret
jmp bz91z019
"bz91z019" : nop
bz91z019 : bz91z019: ret
jmp A0A9
"A0A9" : nop
A0A9 : A0A9: ret
jmp $z0b0.$9
"$z0b0.$9" : nop
$z0b0.$9 : $z0b0.$9: ret
jmp _a8zb18
"_a8zb18" : nop
_a8zb18 : _a8zb18: ret
jmp .8a8$zb
".8a8$zb" : nop
.8a8$zb : .8a8$zb: ret
jmp $z__A$z0_
"$z__A$z0_" : nop
$z__A$z0_ : $z__A$z0_: ret
jmp _$9
"_$9" : nop
_$9 : _$9: ret
jmp b1
"b1" : nop
b1 : b1: ret
jmp $Z$b_1$
"$Z$b_1$" : nop
$Z$b_1$ : $Z$b_1$: ret
jmp A.
"A." : nop
A. : A.: ret
jmp A0aAZz9
"A0aAZz9" : nop
A0aAZz9 : A0aAZz9: ret
jmp bb0_$
"bb0_$" : nop
bb0_$ : bb0_$: ret
jmp b8_$
"b8_$" : nop
b8_$ : b8_$: ret
jmp AaZa0.A9
"AaZa0.A9" : nop
AaZa0.A9 : AaZa0.A9: ret
jmp b10z0_
"b10z0_" : nop
b10z0_ : b10z0_: ret
jmp a0Z80b_0
"a0Z80b_0" : nop
a0Z80b_0 : a0Z80b_0: ret
jmp .aaZz
".aaZz" : nop
.aaZz : .aaZz: ret
jmp b_ZZ80Z.
"b_ZZ80Z." : nop
b_ZZ80Z. : b_ZZ80Z.: ret
jmp A0A_
"A0A_" : nop
A0A_ : A0A_: ret
jmp Z00b$Z
"Z00b$Z" : nop
Z00b$Z : Z00b$Z: ret
jmp Aa_1.a1a
"Aa_1.a1a" : nop
Aa_1.a1a : Aa_1.a1a: ret
jmp a0a1_0Ab$
"a0a1_0Ab$" : nop
a0a1_0Ab$ : a0a1_0Ab$: ret
jmp $9Az
"$9Az" : nop
$9Az : $9Az: ret
jmp bZ$z9Z_8a
"bZ$z9Z_8a" : nop
bZ$z9Z_8a : bZ$z9Z_8a: ret
jmp AZ
"AZ" : nop
AZ : AZ: ret
jmp abb
"abb" : nop
abb : abb: ret
jmp bZ8$8ZA.
"bZ8$8ZA." : nop
bZ8$8ZA. : bZ8$8ZA.: ret
jmp _zA$9$
"_zA$9$" : nop
_zA$9$ : _zA$9$: ret
jmp z81ZAA_9
"z81ZAA_9" : nop
z81ZAA_9 : z81ZAA_9: ret
jmp aZbA8
"aZbA8" : nop
aZbA8 : aZbA8: ret
jmp bA98b80a.
"bA98b80a." : nop
bA98b80a. : bA98b80a.: ret
jmp ..
".." : nop
.. : ..: ret
jmp _bb0A..A8
"_bb0A..A8" : nop
_bb0A..A8 : _bb0A..A8: ret
jmp $z
"$z" : nop
$z : $z: ret
jmp _ZA.
"_ZA." : nop
_ZA. : _ZA.: ret
jmp A1z.a90.A
"A1z.a90.A" : nop
A1z.a90.A : A1z.a90.A: ret
jmp _0__Z
"_0__Z" : nop
_0__Z : _0__Z: ret
jmp _0z0$1$Ab
"_0z0$1$Ab" : nop
_0z0$1$Ab : _0z0$1$Ab: ret
jmp aAa$00
"aAa$00" : nop
aAa$00 : aAa$00: ret
jmp .aA180Z$
".aA180Z$" : nop
.aA180Z$ : .aA180Z$: ret
jmp bZ0
"bZ0" : nop
bZ0 : bZ0: ret
jmp zZ_
"zZ_" : nop
zZ_ : zZ_: ret
jmp A1baazaa.
"A1baazaa." : nop
A1baazaa. : A1baazaa.: ret
jmp b_bba$z88
"b_bba$z88" : nop
b_bba$z88 : b_bba$z88: ret
jmp $$
"$$" : nop
$$ : $$: ret
jmp b.a
"b.a" : nop
b.a : b.a: ret
jmp Z_zba1Az
"Z_zba1Az" : nop
Z_zba1Az : Z_zba1Az: ret
jmp a00_9..ba
"a00_9..ba" : nop
a00_9..ba : a00_9..ba: ret
jmp $
"$" : nop
$ : $: ret
jmp _b8..zazb
"_b8..zazb" : nop
_b8..zazb : _b8..zazb: ret
jmp .$
".$" : nop
.$ : .$: ret
jmp _9$a.
"_9$a." : nop
_9$a. : _9$a.: ret
jmp Zbz90_11
"Zbz90_11" : nop
Zbz90_11 : Zbz90_11: ret
jmp .Z$A0zzb
".Z$A0zzb" : nop
.Z$A0zzb : .Z$A0zzb: ret
jmp _Za0zZ
"_Za0zZ" : nop
_Za0zZ : _Za0zZ: ret
jmp z8
"z8" : nop
z8 : z8: ret
jmp Z9$..b8
"Z9$..b8" : nop
Z9$..b8 : Z9$..b8: ret
jmp _.ZAz8.Z
"_.ZAz8.Z" : nop
_.ZAz8.Z : _.ZAz8.Z: ret
jmp ba00_a
"ba00_a" : nop
ba00_a : ba00_a: ret
jmp bZz
"bZz" : nop
bZz : bZz: ret
jmp $Az99b.b
"$Az99b.b" : nop
$Az99b.b : $Az99b.b: ret
jmp zZ8z
"zZ8z" : nop
zZ8z : zZ8z: ret
jmp _$
"_$" : nop
_$ : _$: ret
jmp Z0
"Z0" : nop
Z0 : Z0: ret
jmp Zb_ba
"Zb_ba" : nop
Zb_ba : Zb_ba: ret
jmp $b8Z0
"$b8Z0" : nop
$b8Z0 : $b8Z0: ret
mov  eax,-128
mov	rdx	,r8
xorpd xmm0	,   xmm1
mov 	 rcx	,QWORDPTR   [ 0x7fffffff]
mov	rcx   ,QWORDPTR[0x7fffffff]
mov	rax,0x7fffffffffffffff
mov  rax   ,0x7fffffffffffffff
ja  .Lyes_ja
ja 	 .Lyes_ja
seto	r8b
ucomisd	xmm0	,xmm1
sub 	 DWORD PTR[r8]	,eax
sub	DWORDPTR [	r8 ],	eax
mov	rax	,QWORD	PTR	[   rbp-8	]
setb	al
or 	 rax,0x3c
or  rax ,0x3c
movzx rax,	cl
ucomisd 	 xmm8	,xmm9
xor 	 eax,	ecx
xor  eax	, ecx
a :nop
a	:nop
cmovne 	 r8,r9
subss xmm8   ,xmm9
mov rax   ,QWORDPTR[rsp+rax ]
mov  bpl   ,	al
mov 	 bpl,al
or rax ,   QWORD   PTR[r8	]
or  rax,QWORD   PTR   [r8 ]
mov	al,	ah
add  eax,edx
push	r8
movsd  xmm8,	QWORDPTR[r12]
movsd	xmm8,QWORD   PTR[r12]
fdivp  st(1),st   (0)
w	:ret
w:ret
movzx 	 eax,	ax
movzx	eax ,ax
mov	rax, QWORDPTR[rsp	]
cmp  al,7
shl	eax,32
shl  eax,32
or  BYTEPTR[rcx],1
or  BYTE	PTR[	rcx   ] , 1
cmovl r8 ,   r9
cmovl r8   ,r9
movss 	 xmm8,xmm9
movss	xmm8	,xmm9
mov  sil	,al
mov 	 sil   ,al
fld	st(1 )
fld  st(1)
je 	 .Lyes_je
idiv	cl
imul  rax ,rcx
imul	rax,   rcx
fld TBYTE   PTR	32 [ rbp]
faddp  st( 6 ) ,   st( 0)
faddp  st(6 ),st	(0)
movsxd	rax,   cx
movsxd 	 rax,cx
jmp  .Ltarget
mov 	 ax,bx
xor  ax, cx
xor	ax,cx
cmp	QWORDPTR	[	rax],QWORDPTR   [rcx ]
cmp  QWORDPTR[rax] ,QWORD   PTR   [	rcx]
movss  xmm0 ,	xmm1
movss 	 xmm0   ,	xmm1
fldcw WORDPTR[rdi+2]
shr 	 rdx,   10
shr rdx, 10
pop 	 rax
movss	xmm8,xmm9
add	bl ,1
add	bl	,1
js 	 .Lend
js  .Lend
mov	al ,42
pxor 	 xmm8,   XMMWORDPTR [r12	]
pxor  xmm8,XMMWORD   PTR[   r12 ]
test  rbx,1
test  rbx, 1
comisd  xmm0,xmm1
movaps  XMMWORDPTR [ rdi+   48	],xmm0
or BYTEPTR[	r8   ],   al
idiv 	 rcx
idiv	rcx
mov	BYTEPTR[rax   ],1
pop QWORDPTR	[rip+result+	8]
pop  QWORD PTR[rip+   result+8	]
add  ax   ,   7
add 	 ax,7
mov  eax   ,   60
mov 	 eax ,60
or	eax,DWORD PTR[   r8]
or  eax,DWORD	PTR   [r8]
fmulp  st(	2),st(   0)
fmulp	st(2),st	(0	)
alwrite:mov  rax ,-	1
alwrite :mov rax,-1
fstp	st(1 )
mov  rax, QWORDPTR[rbx	+128]
mov rax,QWORDPTR[rbx+	128   ]
mov	rax   ,-1
mov 	 rax   ,	-   1
cmp dil,   sil
.Lend:ret
.Lend:   ret
xor	rax ,QWORDPTR[	r8]
xor  rax	,QWORD   PTR[ r8]
movaps  xmm0,XMMWORDPTR[rsi]
movaps 	 xmm0,XMMWORDPTR[rsi]
cmovnge r8,r9
imul 	 rax ,   2
imul	rax,2
mov 	 eax,	0xffef
mov	eax,0xffef
i   :ret
i:ret
push 	 ax
mulss  xmm8,DWORDPTR	[	r12]
mulss 	 xmm8 ,DWORDPTR	[r12]
sub rax   , 7
pxor xmm0,   XMMWORD	PTR[rip+	data	+1]
xor 	 r8,   r9
xor  r8,r9
cmovo  r8,r9
cmovo	r8 ,r9
fild  rax
fistp  QWORDPTR[	rdi]
fistp QWORDPTR	[rdi   ]
shl  r8   ,	2
shl r8 ,2
fld	TBYTEPTR[rdx]
fld 	 TBYTE	PTR[rdx]
movsd  QWORDPTR[   r13   ] ,xmm8
movsd	QWORD PTR   [   r13],xmm8
cvttsd2si 	 ax,xmm0
cvttsd2si  ax, xmm0
pop 	 rbp
pop  rbp
je 	 ext
je  ext
sete  BYTEPTR[ r12]
sete	BYTEPTR[r12]
xor al,	BYTEPTR[r8]
and QWORDPTR	[r8   ],rax
mov 	 rax,QWORD	PTR   -16[ rbp]
idiv  rcx
call 	 "puts"
mov	r8b,127
add QWORD PTR [r8	] ,rax
add 	 QWORDPTR[r8],rax
cvtsi2sd 	 xmm8   , DWORD   PTR[r12]
cvtsi2sd	xmm8	,DWORDPTR[ r12]
mov  rax   ,QWORDPTR[rip]
mov  rax, QWORD	PTR[rip]
jmp	rax
mul  cx
call 	 QWORDPTR	[r12   ]
call QWORDPTR	[r12]
fxch 	 st(   0)
fxch	st(0)
and ax,WORD PTR[r8	]
and  ax	,   WORDPTR [   r8 ]
mov	rax,[rax* 2+rbx*	4]
mov	rax,[ rax*2+rbx*	4]
sub  rax,QWORDPTR   [r8]
sub  rax ,	QWORDPTR[   r8]
jp	.Lyes_jp
test 	 rax   ,	-2147483648
movsd xmm0,QWORD	PTR   [rbp- 8]
fild	QWORDPTR[r13   ]
fild 	 QWORDPTR[r13]
fstp DWORDPTR[rax]
fstp DWORD PTR[rax ]
sub 	 rax,rdx
fxch 	 st	(1)
xor	al,	cl
xor 	 al,cl
.Lbegin:	nop
.Lbegin :nop
push	rbp
addss xmm0	,	xmm1
fld  QWORDPTR   [   rax]
jmp  .L7
jmp 	 .L7
pop  QWORDPTR[ rsp]
pop  QWORD   PTR[ rsp]
movq xmm8 ,r9
movq xmm8,	r9
cmp 	 eax   , eax
cmp	eax	,eax
sub  rsp   ,8
sbb 	 al ,cl
fucomip  st   (   0 ), st(0)
fucomip  st(0   ) ,st	(0)
lea rax	,	[	rip+ext]
lea 	 rax,	[ rip+ ext]
cmovpe  r8,   r9
movaps 	 xmm8,XMMWORDPTR[ r12]
movaps 	 xmm8	, XMMWORDPTR[r12]
sqrtss xmm0,	xmm0
fld TBYTEPTR[rsi   ]
fld	TBYTEPTR[rsi]
adc	ax   ,WORD	PTR   [   r8]
adc 	 ax,WORDPTR[r8]
fdivp	st(7),st	(0)
fdivp  st(	7)   ,st(	0 )
fsubrp st	(6 ) ,	st( 0)
mov eax	,1
setbe 	 r8b
setbe  r8b
mov	eax,OFFSET	FLAT :ext+4
fstp	DWORD	PTR[rax]
sub 	 ax ,	7
add 	 rax	,	127
movzx 	 r8d   ,ah
or 	 WORD   PTR   [ r8]   ,ax
or WORD	PTR[ r8]	,ax
mov	cl,0x80
mov 	 cl,0x80
mov  rax	,QWORDPTR   [rbp-   8]
mov  rax,QWORD	PTR	[rbp-8]
target:	ret
target:ret
test rax,	rcx
seta  r8b
movzx  eax,cl
movzx eax   ,	cl
setz 	 r8b
setz r8b
fld 	 TBYTEPTR	[rsi]
fld TBYTE PTR[rsi]
mov 	 rax,42
adc	rax   ,7
adc	rax ,7
sub  al,BYTE PTR[ r8]
.Lend   :ret
movzx 	 eax, cl
test	rax,	2147483647
or 	 QWORDPTR[   r8],rax
or  QWORD   PTR [r8], rax
setl 	 r8b
setl  r8b
mov  rax,r8
mov  rax,QWORD   PTR[0x12345678 ]
cmp  dil,	sil
cmp dil   ,   sil
dec  al
dec 	 al
jng .Lend
jng  .Lend
mov  rax,QWORDPTR[rbx+.Lend-.Lbegin]
fsubp 	 st(7)	,st(0)
mov 	 eax   ,	017
sub 	 rsp,8
sub 	 rsp,	8
mov  rax, QWORD   PTR[rax+r12*8]
mov  rax   ,QWORDPTR[ rax	+r12*8   ]
and ax,WORD	PTR [r8]
fsubrp  QWORDPTR[rax]
fsubrp QWORD	PTR[   rax]
fld  TBYTE	PTR[   rdx]
fld	TBYTE	PTR   [rdx ]
fstp DWORDPTR [   rip+result	]
fstp  DWORD   PTR [rip+result]
sqrtsd  xmm0	,xmm1
ucomiss  xmm8	,	xmm9
jbe  .Lend
mul 	 cx
cmovs  r8,r9
cmovs  r8	,   r9
cvtsi2sd 	 xmm8,DWORD	PTR[	r12   ]
cvtsi2sd	xmm8,DWORDPTR   [   r12]
fxch 	 st (6)
fxch  st (6)
movsd	QWORDPTR[   rbp-8],	xmm0
movsd	QWORD   PTR [rbp   -8 ],xmm0
imul	rcx
mov  r8d,10
mov r8d   ,10
test	BYTE	PTR[ r8],al
sal  rax,2
sal  rax ,2
cmp QWORDPTR[r8],   rax
cmp  QWORDPTR[r8   ],rax
add	ax,   WORDPTR[r8	]
adc  eax ,   DWORD PTR[   r8]
adc 	 eax,DWORDPTR[r8	]
sbb 	 QWORDPTR [	r8],rax
sbb	QWORDPTR [r8],rax
div  cl
sub 	 QWORD   PTR[r8],rax
sub  QWORDPTR[r8 ],rax
mov  rax,-   16
mov 	 rax,-   16
test	r8,	1
mov  al   ,	42
lea  rax,[rcx+   rdx*	4+ 16 ]
lea	rax,[rcx+rdx   *4+   16 ]
sqrtss 	 xmm8,   xmm9
sqrtss xmm8,	xmm9
movaps 	 XMMWORD PTR[r13   ],xmm8
"name":ret
xor	DWORD PTR[r8], eax
or  ax,0x0c00
or 	 ax,0x0c00
mov 	 rax   ,QWORDPTR[   rsp	+   128 ]
mov  rax	,QWORDPTR[   rsp+128   ]
xor 	 edi, edi
adc	DWORDPTR[r8 ],eax
adc DWORDPTR[   r8],eax
shl rax,	0
shl 	 rax, 0
movsx  eax ,   cx
movsx  eax,cx
adc	al,cl
adc  al,	cl
setle 	 r8b
fsubp 	 st(1),st(0)
fsubp  st(1),	st (0)
shr 	 r8
shr  r8
add	eax	, 7
mov eax   , DWORD   PTR"z"[rip	]
mov rax, 1+x
mov rax, [rbx+1+x]
mov rax, 1+e
mov rax, [rbx+1+e]
mov rax, 1+E
mov rax, [rbx+1+E]
mov rax, 1+e1
mov rax, [rbx+1+e1]
mov rax, 1+E5
mov rax, [rbx+1+E5]
mov rax, 1+.L1
mov rax, [rbx+1+.L1]
mov rax, 1+.x
mov rax, [rbx+1+.x]
mov rax, 1+$x
mov rax, [rbx+1+$x]
mov rax, 1+_x
mov rax, [rbx+1+_x]
mov rax, 1+'A
mov rax, [rbx+1+'A]
mov rax, 1+"x"
mov rax, [rbx+1+"x"]
mov rax, 1+(2)
mov rax, [rbx+1+(2)]
mov rax, 1++4
mov rax, [rbx+1++4]
mov rax, 1+-4
mov rax, [rbx+1+-4]
mov rax, 1+4
mov rax, [rbx+1+4]
mov rax, 1+e+1
mov rax, [rbx+1+e+1]
mov rax, 1+b
mov rax, [rbx+1+b]
mov rax, 1+f
mov rax, [rbx+1+f]
mov rax, 1+0x2
mov rax, [rbx+1+0x2]
mov rax, 1+(e)
mov rax, [rbx+1+(e)]
mov rax, 1-x
mov rax, [rbx+1-x]
mov rax, 1-e
mov rax, [rbx+1-e]
mov rax, 1-E
mov rax, [rbx+1-E]
mov rax, 1-e1
mov rax, [rbx+1-e1]
mov rax, 1-E5
mov rax, [rbx+1-E5]
mov rax, 1-.L1
mov rax, [rbx+1-.L1]
mov rax, 1-.x
mov rax, [rbx+1-.x]
mov rax, 1-$x
mov rax, [rbx+1-$x]
mov rax, 1-_x
mov rax, [rbx+1-_x]
mov rax, 1-'A
mov rax, [rbx+1-'A]
mov rax, 1-"x"
mov rax, [rbx+1-"x"]
mov rax, 1-(2)
mov rax, [rbx+1-(2)]
mov rax, 1-+4
mov rax, [rbx+1-+4]
mov rax, 1--4
mov rax, [rbx+1--4]
mov rax, 1-4
mov rax, [rbx+1-4]
mov rax, 1-e+1
mov rax, [rbx+1-e+1]
mov rax, 1-b
mov rax, [rbx+1-b]
mov rax, 1-f
mov rax, [rbx+1-f]
mov rax, 1-0x2
mov rax, [rbx+1-0x2]
mov rax, 1-(e)
mov rax, [rbx+1-(e)]
mov rax, 0+x
mov rax, [rbx+0+x]
mov rax, 0+e
mov rax, [rbx+0+e]
mov rax, 0+E
mov rax, [rbx+0+E]
mov rax, 0+e1
mov rax, [rbx+0+e1]
mov rax, 0+E5
mov rax, [rbx+0+E5]
mov rax, 0+.L1
mov rax, [rbx+0+.L1]
mov rax, 0+.x
mov rax, [rbx+0+.x]
mov rax, 0+$x
mov rax, [rbx+0+$x]
mov rax, 0+_x
mov rax, [rbx+0+_x]
mov rax, 0+'A
mov rax, [rbx+0+'A]
mov rax, 0+"x"
mov rax, [rbx+0+"x"]
mov rax, 0+(2)
mov rax, [rbx+0+(2)]
mov rax, 0++4
mov rax, [rbx+0++4]
mov rax, 0+-4
mov rax, [rbx+0+-4]
mov rax, 0+4
mov rax, [rbx+0+4]
mov rax, 0+e+1
mov rax, [rbx+0+e+1]
mov rax, 0+b
mov rax, [rbx+0+b]
mov rax, 0+f
mov rax, [rbx+0+f]
mov rax, 0+0x2
mov rax, [rbx+0+0x2]
mov rax, 0+(e)
mov rax, [rbx+0+(e)]
mov rax, 0-x
mov rax, [rbx+0-x]
mov rax, 0-e
mov rax, [rbx+0-e]
mov rax, 0-E
mov rax, [rbx+0-E]
mov rax, 0-e1
mov rax, [rbx+0-e1]
mov rax, 0-E5
mov rax, [rbx+0-E5]
mov rax, 0-.L1
mov rax, [rbx+0-.L1]
mov rax, 0-.x
mov rax, [rbx+0-.x]
mov rax, 0-$x
mov rax, [rbx+0-$x]
mov rax, 0-_x
mov rax, [rbx+0-_x]
mov rax, 0-'A
mov rax, [rbx+0-'A]
mov rax, 0-"x"
mov rax, [rbx+0-"x"]
mov rax, 0-(2)
mov rax, [rbx+0-(2)]
mov rax, 0-+4
mov rax, [rbx+0-+4]
mov rax, 0--4
mov rax, [rbx+0--4]
mov rax, 0-4
mov rax, [rbx+0-4]
mov rax, 0-e+1
mov rax, [rbx+0-e+1]
mov rax, 0-b
mov rax, [rbx+0-b]
mov rax, 0-f
mov rax, [rbx+0-f]
mov rax, 0-0x2
mov rax, [rbx+0-0x2]
mov rax, 0-(e)
mov rax, [rbx+0-(e)]
mov rax, 017+x
mov rax, [rbx+017+x]
mov rax, 017+e
mov rax, [rbx+017+e]
mov rax, 017+E
mov rax, [rbx+017+E]
mov rax, 017+e1
mov rax, [rbx+017+e1]
mov rax, 017+E5
mov rax, [rbx+017+E5]
mov rax, 017+.L1
mov rax, [rbx+017+.L1]
mov rax, 017+.x
mov rax, [rbx+017+.x]
mov rax, 017+$x
mov rax, [rbx+017+$x]
mov rax, 017+_x
mov rax, [rbx+017+_x]
mov rax, 017+'A
mov rax, [rbx+017+'A]
mov rax, 017+"x"
mov rax, [rbx+017+"x"]
mov rax, 017+(2)
mov rax, [rbx+017+(2)]
mov rax, 017++4
mov rax, [rbx+017++4]
mov rax, 017+-4
mov rax, [rbx+017+-4]
mov rax, 017+4
mov rax, [rbx+017+4]
mov rax, 017+e+1
mov rax, [rbx+017+e+1]
mov rax, 017+b
mov rax, [rbx+017+b]
mov rax, 017+f
mov rax, [rbx+017+f]
mov rax, 017+0x2
mov rax, [rbx+017+0x2]
mov rax, 017+(e)
mov rax, [rbx+017+(e)]
mov rax, 017-x
mov rax, [rbx+017-x]
mov rax, 017-e
mov rax, [rbx+017-e]
mov rax, 017-E
mov rax, [rbx+017-E]
mov rax, 017-e1
mov rax, [rbx+017-e1]
mov rax, 017-E5
mov rax, [rbx+017-E5]
mov rax, 017-.L1
mov rax, [rbx+017-.L1]
mov rax, 017-.x
mov rax, [rbx+017-.x]
mov rax, 017-$x
mov rax, [rbx+017-$x]
mov rax, 017-_x
mov rax, [rbx+017-_x]
mov rax, 017-'A
mov rax, [rbx+017-'A]
mov rax, 017-"x"
mov rax, [rbx+017-"x"]
mov rax, 017-(2)
mov rax, [rbx+017-(2)]
mov rax, 017-+4
mov rax, [rbx+017-+4]
mov rax, 017--4
mov rax, [rbx+017--4]
mov rax, 017-4
mov rax, [rbx+017-4]
mov rax, 017-e+1
mov rax, [rbx+017-e+1]
mov rax, 017-b
mov rax, [rbx+017-b]
mov rax, 017-f
mov rax, [rbx+017-f]
mov rax, 017-0x2
mov rax, [rbx+017-0x2]
mov rax, 017-(e)
mov rax, [rbx+017-(e)]
mov rax, 0x1f+x
mov rax, [rbx+0x1f+x]
mov rax, 0x1f+e
mov rax, [rbx+0x1f+e]
mov rax, 0x1f+E
mov rax, [rbx+0x1f+E]
mov rax, 0x1f+e1
mov rax, [rbx+0x1f+e1]
mov rax, 0x1f+E5
mov rax, [rbx+0x1f+E5]
mov rax, 0x1f+.L1
mov rax, [rbx+0x1f+.L1]
mov rax, 0x1f+.x
mov rax, [rbx+0x1f+.x]
mov rax, 0x1f+$x
mov rax, [rbx+0x1f+$x]
mov rax, 0x1f+_x
mov rax, [rbx+0x1f+_x]
mov rax, 0x1f+'A
mov rax, [rbx+0x1f+'A]
mov rax, 0x1f+"x"
mov rax, [rbx+0x1f+"x"]
mov rax, 0x1f+(2)
mov rax, [rbx+0x1f+(2)]
mov rax, 0x1f++4
mov rax, [rbx+0x1f++4]
mov rax, 0x1f+-4
mov rax, [rbx+0x1f+-4]
mov rax, 0x1f+4
mov rax, [rbx+0x1f+4]
mov rax, 0x1f+e+1
mov rax, [rbx+0x1f+e+1]
mov rax, 0x1f+b
mov rax, [rbx+0x1f+b]
mov rax, 0x1f+f
mov rax, [rbx+0x1f+f]
mov rax, 0x1f+0x2
mov rax, [rbx+0x1f+0x2]
mov rax, 0x1f+(e)
mov rax, [rbx+0x1f+(e)]
mov rax, 0x1f-x
mov rax, [rbx+0x1f-x]
mov rax, 0x1f-e
mov rax, [rbx+0x1f-e]
mov rax, 0x1f-E
mov rax, [rbx+0x1f-E]
mov rax, 0x1f-e1
mov rax, [rbx+0x1f-e1]
mov rax, 0x1f-E5
mov rax, [rbx+0x1f-E5]
mov rax, 0x1f-.L1
mov rax, [rbx+0x1f-.L1]
mov rax, 0x1f-.x
mov rax, [rbx+0x1f-.x]
mov rax, 0x1f-$x
mov rax, [rbx+0x1f-$x]
mov rax, 0x1f-_x
mov rax, [rbx+0x1f-_x]
mov rax, 0x1f-'A
mov rax, [rbx+0x1f-'A]
mov rax, 0x1f-"x"
mov rax, [rbx+0x1f-"x"]
mov rax, 0x1f-(2)
mov rax, [rbx+0x1f-(2)]
mov rax, 0x1f-+4
mov rax, [rbx+0x1f-+4]
mov rax, 0x1f--4
mov rax, [rbx+0x1f--4]
mov rax, 0x1f-4
mov rax, [rbx+0x1f-4]
mov rax, 0x1f-e+1
mov rax, [rbx+0x1f-e+1]
mov rax, 0x1f-b
mov rax, [rbx+0x1f-b]
mov rax, 0x1f-f
mov rax, [rbx+0x1f-f]
mov rax, 0x1f-0x2
mov rax, [rbx+0x1f-0x2]
mov rax, 0x1f-(e)
mov rax, [rbx+0x1f-(e)]
mov rax, 0X1F+x
mov rax, [rbx+0X1F+x]
mov rax, 0X1F+e
mov rax, [rbx+0X1F+e]
mov rax, 0X1F+E
mov rax, [rbx+0X1F+E]
mov rax, 0X1F+e1
mov rax, [rbx+0X1F+e1]
mov rax, 0X1F+E5
mov rax, [rbx+0X1F+E5]
mov rax, 0X1F+.L1
mov rax, [rbx+0X1F+.L1]
mov rax, 0X1F+.x
mov rax, [rbx+0X1F+.x]
mov rax, 0X1F+$x
mov rax, [rbx+0X1F+$x]
mov rax, 0X1F+_x
mov rax, [rbx+0X1F+_x]
mov rax, 0X1F+'A
mov rax, [rbx+0X1F+'A]
mov rax, 0X1F+"x"
mov rax, [rbx+0X1F+"x"]
mov rax, 0X1F+(2)
mov rax, [rbx+0X1F+(2)]
mov rax, 0X1F++4
mov rax, [rbx+0X1F++4]
mov rax, 0X1F+-4
mov rax, [rbx+0X1F+-4]
mov rax, 0X1F+4
mov rax, [rbx+0X1F+4]
mov rax, 0X1F+e+1
mov rax, [rbx+0X1F+e+1]
mov rax, 0X1F+b
mov rax, [rbx+0X1F+b]
mov rax, 0X1F+f
mov rax, [rbx+0X1F+f]
mov rax, 0X1F+0x2
mov rax, [rbx+0X1F+0x2]
mov rax, 0X1F+(e)
mov rax, [rbx+0X1F+(e)]
mov rax, 0X1F-x
mov rax, [rbx+0X1F-x]
mov rax, 0X1F-e
mov rax, [rbx+0X1F-e]
mov rax, 0X1F-E
mov rax, [rbx+0X1F-E]
mov rax, 0X1F-e1
mov rax, [rbx+0X1F-e1]
mov rax, 0X1F-E5
mov rax, [rbx+0X1F-E5]
mov rax, 0X1F-.L1
mov rax, [rbx+0X1F-.L1]
mov rax, 0X1F-.x
mov rax, [rbx+0X1F-.x]
mov rax, 0X1F-$x
mov rax, [rbx+0X1F-$x]
mov rax, 0X1F-_x
mov rax, [rbx+0X1F-_x]
mov rax, 0X1F-'A
mov rax, [rbx+0X1F-'A]
mov rax, 0X1F-"x"
mov rax, [rbx+0X1F-"x"]
mov rax, 0X1F-(2)
mov rax, [rbx+0X1F-(2)]
mov rax, 0X1F-+4
mov rax, [rbx+0X1F-+4]
mov rax, 0X1F--4
mov rax, [rbx+0X1F--4]
mov rax, 0X1F-4
mov rax, [rbx+0X1F-4]
mov rax, 0X1F-e+1
mov rax, [rbx+0X1F-e+1]
mov rax, 0X1F-b
mov rax, [rbx+0X1F-b]
mov rax, 0X1F-f
mov rax, [rbx+0X1F-f]
mov rax, 0X1F-0x2
mov rax, [rbx+0X1F-0x2]
mov rax, 0X1F-(e)
mov rax, [rbx+0X1F-(e)]
mov rax, 0b1+x
mov rax, [rbx+0b1+x]
mov rax, 0b1+e
mov rax, [rbx+0b1+e]
mov rax, 0b1+E
mov rax, [rbx+0b1+E]
mov rax, 0b1+e1
mov rax, [rbx+0b1+e1]
mov rax, 0b1+E5
mov rax, [rbx+0b1+E5]
mov rax, 0b1+.L1
mov rax, [rbx+0b1+.L1]
mov rax, 0b1+.x
mov rax, [rbx+0b1+.x]
mov rax, 0b1+$x
mov rax, [rbx+0b1+$x]
mov rax, 0b1+_x
mov rax, [rbx+0b1+_x]
mov rax, 0b1+'A
mov rax, [rbx+0b1+'A]
mov rax, 0b1+"x"
mov rax, [rbx+0b1+"x"]
mov rax, 0b1+(2)
mov rax, [rbx+0b1+(2)]
mov rax, 0b1++4
mov rax, [rbx+0b1++4]
mov rax, 0b1+-4
mov rax, [rbx+0b1+-4]
mov rax, 0b1+4
mov rax, [rbx+0b1+4]
mov rax, 0b1+e+1
mov rax, [rbx+0b1+e+1]
mov rax, 0b1+b
mov rax, [rbx+0b1+b]
mov rax, 0b1+f
mov rax, [rbx+0b1+f]
mov rax, 0b1+0x2
mov rax, [rbx+0b1+0x2]
mov rax, 0b1+(e)
mov rax, [rbx+0b1+(e)]
mov rax, 0b1-x
mov rax, [rbx+0b1-x]
mov rax, 0b1-e
mov rax, [rbx+0b1-e]
mov rax, 0b1-E
mov rax, [rbx+0b1-E]
mov rax, 0b1-e1
mov rax, [rbx+0b1-e1]
mov rax, 0b1-E5
mov rax, [rbx+0b1-E5]
mov rax, 0b1-.L1
mov rax, [rbx+0b1-.L1]
mov rax, 0b1-.x
mov rax, [rbx+0b1-.x]
mov rax, 0b1-$x
mov rax, [rbx+0b1-$x]
mov rax, 0b1-_x
mov rax, [rbx+0b1-_x]
mov rax, 0b1-'A
mov rax, [rbx+0b1-'A]
mov rax, 0b1-"x"
mov rax, [rbx+0b1-"x"]
mov rax, 0b1-(2)
mov rax, [rbx+0b1-(2)]
mov rax, 0b1-+4
mov rax, [rbx+0b1-+4]
mov rax, 0b1--4
mov rax, [rbx+0b1--4]
mov rax, 0b1-4
mov rax, [rbx+0b1-4]
mov rax, 0b1-e+1
mov rax, [rbx+0b1-e+1]
mov rax, 0b1-b
mov rax, [rbx+0b1-b]
mov rax, 0b1-f
mov rax, [rbx+0b1-f]
mov rax, 0b1-0x2
mov rax, [rbx+0b1-0x2]
mov rax, 0b1-(e)
mov rax, [rbx+0b1-(e)]
mov rax, 8+x
mov rax, [rbx+8+x]
mov rax, 8+e
mov rax, [rbx+8+e]
mov rax, 8+E
mov rax, [rbx+8+E]
mov rax, 8+e1
mov rax, [rbx+8+e1]
mov rax, 8+E5
mov rax, [rbx+8+E5]
mov rax, 8+.L1
mov rax, [rbx+8+.L1]
mov rax, 8+.x
mov rax, [rbx+8+.x]
mov rax, 8+$x
mov rax, [rbx+8+$x]
mov rax, 8+_x
mov rax, [rbx+8+_x]
mov rax, 8+'A
mov rax, [rbx+8+'A]
mov rax, 8+"x"
mov rax, [rbx+8+"x"]
mov rax, 8+(2)
mov rax, [rbx+8+(2)]
mov rax, 8++4
mov rax, [rbx+8++4]
mov rax, 8+-4
mov rax, [rbx+8+-4]
mov rax, 8+4
mov rax, [rbx+8+4]
mov rax, 8+e+1
mov rax, [rbx+8+e+1]
mov rax, 8+b
mov rax, [rbx+8+b]
mov rax, 8+f
mov rax, [rbx+8+f]
mov rax, 8+0x2
mov rax, [rbx+8+0x2]
mov rax, 8+(e)
mov rax, [rbx+8+(e)]
mov rax, 8-x
mov rax, [rbx+8-x]
mov rax, 8-e
mov rax, [rbx+8-e]
mov rax, 8-E
mov rax, [rbx+8-E]
mov rax, 8-e1
mov rax, [rbx+8-e1]
mov rax, 8-E5
mov rax, [rbx+8-E5]
mov rax, 8-.L1
mov rax, [rbx+8-.L1]
mov rax, 8-.x
mov rax, [rbx+8-.x]
mov rax, 8-$x
mov rax, [rbx+8-$x]
mov rax, 8-_x
mov rax, [rbx+8-_x]
mov rax, 8-'A
mov rax, [rbx+8-'A]
mov rax, 8-"x"
mov rax, [rbx+8-"x"]
mov rax, 8-(2)
mov rax, [rbx+8-(2)]
mov rax, 8-+4
mov rax, [rbx+8-+4]
mov rax, 8--4
mov rax, [rbx+8--4]
mov rax, 8-4
mov rax, [rbx+8-4]
mov rax, 8-e+1
mov rax, [rbx+8-e+1]
mov rax, 8-b
mov rax, [rbx+8-b]
mov rax, 8-f
mov rax, [rbx+8-f]
mov rax, 8-0x2
mov rax, [rbx+8-0x2]
mov rax, 8-(e)
mov rax, [rbx+8-(e)]
mov rax, 255+x
mov rax, [rbx+255+x]
mov rax, 255+e
mov rax, [rbx+255+e]
mov rax, 255+E
mov rax, [rbx+255+E]
mov rax, 255+e1
mov rax, [rbx+255+e1]
mov rax, 255+E5
mov rax, [rbx+255+E5]
mov rax, 255+.L1
mov rax, [rbx+255+.L1]
mov rax, 255+.x
mov rax, [rbx+255+.x]
mov rax, 255+$x
mov rax, [rbx+255+$x]
mov rax, 255+_x
mov rax, [rbx+255+_x]
mov rax, 255+'A
mov rax, [rbx+255+'A]
mov rax, 255+"x"
mov rax, [rbx+255+"x"]
mov rax, 255+(2)
mov rax, [rbx+255+(2)]
mov rax, 255++4
mov rax, [rbx+255++4]
mov rax, 255+-4
mov rax, [rbx+255+-4]
mov rax, 255+4
mov rax, [rbx+255+4]
mov rax, 255+e+1
mov rax, [rbx+255+e+1]
mov rax, 255+b
mov rax, [rbx+255+b]
mov rax, 255+f
mov rax, [rbx+255+f]
mov rax, 255+0x2
mov rax, [rbx+255+0x2]
mov rax, 255+(e)
mov rax, [rbx+255+(e)]
mov rax, 255-x
mov rax, [rbx+255-x]
mov rax, 255-e
mov rax, [rbx+255-e]
mov rax, 255-E
mov rax, [rbx+255-E]
mov rax, 255-e1
mov rax, [rbx+255-e1]
mov rax, 255-E5
mov rax, [rbx+255-E5]
mov rax, 255-.L1
mov rax, [rbx+255-.L1]
mov rax, 255-.x
mov rax, [rbx+255-.x]
mov rax, 255-$x
mov rax, [rbx+255-$x]
mov rax, 255-_x
mov rax, [rbx+255-_x]
mov rax, 255-'A
mov rax, [rbx+255-'A]
mov rax, 255-"x"
mov rax, [rbx+255-"x"]
mov rax, 255-(2)
mov rax, [rbx+255-(2)]
mov rax, 255-+4
mov rax, [rbx+255-+4]
mov rax, 255--4
mov rax, [rbx+255--4]
mov rax, 255-4
mov rax, [rbx+255-4]
mov rax, 255-e+1
mov rax, [rbx+255-e+1]
mov rax, 255-b
mov rax, [rbx+255-b]
mov rax, 255-f
mov rax, [rbx+255-f]
mov rax, 255-0x2
mov rax, [rbx+255-0x2]
mov rax, 255-(e)
mov rax, [rbx+255-(e)]
mov rax, 8[rbx]
mov rax, -8[rbp+rcx*2]
mov rax, x@GOTPCREL[rip]
mov rax, fs:[rax]
mov rax, fs:x@tpoff[rax]
mov rax, (1+2)[rbx]
mov rax, 'A[rbx]
mov rax, [rbx+rax]
mov rax, [rip+rax*2]
mov rax, [rbx+-8]
mov rax, [-8+rbx]
mov rax, [rbx-(1+2)]
mov rax, [rbx+x@GOTPCREL+4]
mov rax, [rip-8]
mov rax, [rip+x+4]
mov rax, [rip+(x+4)]
mov rax, [8]
mov rax, [x]
mov rax, [rax*8]
mov rax, [rbp*1+rbx]
call 1@PLT
call (x)@PLT
mov rax, OFFSET FLAT:x@GOTPCREL+4
mov rax, OFFSET FLAT:-(1)
push +x
push -x
mov rax, (((1)))
mov rax, (1+(2+(3+(4))))
mov rax, -(-(-1))
mov al, '\x41
mov al, '\101
mov al, ' 
mov al, '#
mov rax, 0b101
mov rax, 0x7fffffffffffffff
mov rax, 0777
x: "q.n": y: mov rax, rbx
x:y:nop
x :nop
fxch st
faddp st(7), st
movss xmm15, xmm0
movsd xmm0, QWORD PTR [rip+.LC0]
jmp .L2
call [rax]
call QWORD PTR [rax+8]
mov BYTE PTR [rax], 1
mov XMMWORD PTR [rsp], xmm0
fld TBYTE PTR fs:[rax]
ret # c
nop#c
mov rax, QWORD PTR -8[rbp]
mov rax, QWORD PTR +8[rbp]
mov rax, QWORD PTR fs:-8[rbp]
mov rax, x+4
lea rax, [rip+x-4]
lea rax, x[rip]
mov rax, QWORD PTR [rbx+rcx*1+0]
mov rax, QWORD PTR [r15+r8*8-0x10]
  rep movsb
rep  movsb
rep movsb
rep 	 movsb
x: rep movsb # c
