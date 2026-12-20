.intel_syntax noprefix

"quoted.name":
	ret # 따옴표 이름 라벨

mov rax, rbx

call "quoted.name"

.ascii "A#B", "tab\there"  # 따옴표 안의 #은 주석이 아님

.asciz "say \"hi\"\n", "back\\slash", "\101\0"

rep movsb
