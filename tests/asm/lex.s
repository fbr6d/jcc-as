#test
.intel_syntax noprefix

# 토크나이저 시험(lex.s): 모든 줄이 책 EBNF를 통과하고 GNU as 2.47도 같은 값으로 받아요.
# 마지막 줄은 줄끝 없이 끝나요(end_of_file). GNU as는 이 줄에서 경고만 내요.

# 1. 공백과 줄
.text
mov  rax, rbx
mov  rax, rbx
push -1
push [rbx]
ret# 공백 없이 붙은 주석

# 들여 쓴 주석만 있는 줄

# 2. 라벨과 이름
main :

first:
second:
	mov edi, 42

.L.str:
	nop
	$tmp_9: nop

sq.isra.0:
	ret

"count.0":
	nop
	call "count.0"
	jmp  .L.str

# 3. 정수와 실수
mov     eax, 0
mov     eax, 1234567
mov     eax, 017
mov     eax, 0xFF
mov     eax, 0Xab
mov     eax, 0b1010
mov     eax, 0B1
.double 1.5, -2., 3.25e-3, 1E10, +7
.float  0.5, 6
.byte   0xe3

# 4. 식과 현재 위치
.long .-main
.long main+8-2
.quad -(1+2)
mov   eax, +(4)
.size main, .-main

# 5. 주소와 대상
mov  rax, QWORD PTR [rbx+rcx*8-16]
mov  rax, QWORD PTR[rbx]
lea  rax, [rip+msg@GOTPCREL]
mov  rax, OFFSET FLAT:msg
call puts@PLT
mov  rax, QWORD PTR fs:0
rep  movsb

# 6. 지시자
.section .rodata.str1.1, "aMS", @progbits, 1
.globl   main, msg
.type    main, @function
.p2align 4

# 7. 문자열
.ascii  "plain", ""
.ascii  "a#b"  # 따옴표 안의 #은 주석이 아니에요
.string "tab\there", "line\n", "cr\r"
.asciz  "say \"hi\"", "back\\slash", "a\\"
.ascii  "\101\0\12\377", "\7x"
.ascii  "\x41\x0a\xF", "\x0A"

# 8. 문자
.byte 'A, 'n, '#, ', '"
.byte '\n, '\t, '\r, '\\, '\"

msg:
	.byte 'A+1, -'0
	.byte 0

