# tokenizer-fail.s: 12-25 02:38 판 토크나이저가 책과 다르게 나누는 줄 (미쿠 검사, 7,736줄 중)
# 모든 줄이 책 EBNF를 통과해요. 2^64 이상 정수 2줄은 마스터가 정할 부분이라 뺐어요.

# ① 수 바로 뒤에 + 또는 - 가 오는 줄 (1299줄)
lea rax,[rcx+rdx*4+16]
mov QWORD PTR fs:[r13+r12*4+128],42
mov rax,QWORD PTR [rbx+rcx*1+16]
mov rax,QWORD PTR [rbx+rcx*2+16]
mov rax,QWORD PTR [rbx+rcx*4+16]
mov rax,QWORD PTR [rbx+rcx*8+16]
.byte 8-3-1,8-(3-1),-(3+1)
.long main+8-2
.quad -(1+2)
mov  rax, QWORD PTR [rbx+rcx*8-16]
mov rcx,QWORD PTR [rcx*4+2147483648]
mov rax, [rbx+rcx*8+16]
.set count,3+5
mov rax,QWORD PTR [rcx*4+16]
mov rax,[rax*2+rbx*4]
mov	rax,[rax* 2+rbx*	4]
mov	rax,[ rax*2+rbx*	4]
lea  rax,[rcx+   rdx*	4+ 16 ]
lea	rax,[rcx+rdx   *4+   16 ]
.long 1+x
mov rax, 1+x
mov rax, [rbx+1+x]
.quad 1+x, 1
.long 1+e
mov rax, 1+e
mov rax, [rbx+1+e]
.quad 1+e, 1
.long 1+E
mov rax, 1+E
mov rax, [rbx+1+E]
.quad 1+E, 1
.long 1+e1
mov rax, 1+e1
mov rax, [rbx+1+e1]
.quad 1+e1, 1
.long 1+E5
mov rax, 1+E5
mov rax, [rbx+1+E5]
.quad 1+E5, 1
.long 1+.L1
mov rax, 1+.L1
mov rax, [rbx+1+.L1]
.quad 1+.L1, 1
.long 1+.x
mov rax, 1+.x
mov rax, [rbx+1+.x]
.quad 1+.x, 1
.long 1+$x
mov rax, 1+$x
mov rax, [rbx+1+$x]
.quad 1+$x, 1
.long 1+_x
mov rax, 1+_x
mov rax, [rbx+1+_x]
.quad 1+_x, 1
.long 1+'A
mov rax, 1+'A
mov rax, [rbx+1+'A]
.quad 1+'A, 1
.long 1+"x"
mov rax, 1+"x"
mov rax, [rbx+1+"x"]
.quad 1+"x", 1
.long 1+(2)
mov rax, 1+(2)
mov rax, [rbx+1+(2)]
.quad 1+(2), 1
.long 1++4
mov rax, 1++4
mov rax, [rbx+1++4]
.quad 1++4, 1
.long 1+-4
mov rax, 1+-4
mov rax, [rbx+1+-4]
.quad 1+-4, 1
.long 1+4
mov rax, 1+4
mov rax, [rbx+1+4]
.quad 1+4, 1
.long 1+e+1
mov rax, 1+e+1
mov rax, [rbx+1+e+1]
.quad 1+e+1, 1
.long 1+b
mov rax, 1+b
mov rax, [rbx+1+b]
.quad 1+b, 1
.long 1+f
mov rax, 1+f
mov rax, [rbx+1+f]
.quad 1+f, 1
.long 1+0x2
mov rax, 1+0x2
mov rax, [rbx+1+0x2]
.quad 1+0x2, 1
.long 1+(e)
mov rax, 1+(e)
mov rax, [rbx+1+(e)]
.quad 1+(e), 1
.long 1-x
mov rax, 1-x
mov rax, [rbx+1-x]
.quad 1-x, 1
.long 1-e
mov rax, 1-e
mov rax, [rbx+1-e]
.quad 1-e, 1
.long 1-E
mov rax, 1-E
mov rax, [rbx+1-E]
.quad 1-E, 1
.long 1-e1
mov rax, 1-e1
mov rax, [rbx+1-e1]
.quad 1-e1, 1
.long 1-E5
mov rax, 1-E5
mov rax, [rbx+1-E5]
.quad 1-E5, 1
.long 1-.L1
mov rax, 1-.L1
mov rax, [rbx+1-.L1]
.quad 1-.L1, 1
.long 1-.x
mov rax, 1-.x
mov rax, [rbx+1-.x]
.quad 1-.x, 1
.long 1-$x
mov rax, 1-$x
mov rax, [rbx+1-$x]
.quad 1-$x, 1
.long 1-_x
mov rax, 1-_x
mov rax, [rbx+1-_x]
.quad 1-_x, 1
.long 1-'A
mov rax, 1-'A
mov rax, [rbx+1-'A]
.quad 1-'A, 1
.long 1-"x"
mov rax, 1-"x"
mov rax, [rbx+1-"x"]
.quad 1-"x", 1
.long 1-(2)
mov rax, 1-(2)
mov rax, [rbx+1-(2)]
.quad 1-(2), 1
.long 1-+4
mov rax, 1-+4
mov rax, [rbx+1-+4]
.quad 1-+4, 1
.long 1--4
mov rax, 1--4
mov rax, [rbx+1--4]
.quad 1--4, 1
.long 1-4
mov rax, 1-4
mov rax, [rbx+1-4]
.quad 1-4, 1
.long 1-e+1
mov rax, 1-e+1
mov rax, [rbx+1-e+1]
.quad 1-e+1, 1
.long 1-b
mov rax, 1-b
mov rax, [rbx+1-b]
.quad 1-b, 1
.long 1-f
mov rax, 1-f
mov rax, [rbx+1-f]
.quad 1-f, 1
.long 1-0x2
mov rax, 1-0x2
mov rax, [rbx+1-0x2]
.quad 1-0x2, 1
.long 1-(e)
mov rax, 1-(e)
mov rax, [rbx+1-(e)]
.quad 1-(e), 1
.long 0+x
mov rax, 0+x
mov rax, [rbx+0+x]
.quad 0+x, 1
.long 0+e
mov rax, 0+e
mov rax, [rbx+0+e]
.quad 0+e, 1
.long 0+E
mov rax, 0+E
mov rax, [rbx+0+E]
.quad 0+E, 1
.long 0+e1
mov rax, 0+e1
mov rax, [rbx+0+e1]
.quad 0+e1, 1
.long 0+E5
mov rax, 0+E5
mov rax, [rbx+0+E5]
.quad 0+E5, 1
.long 0+.L1
mov rax, 0+.L1
mov rax, [rbx+0+.L1]
.quad 0+.L1, 1
.long 0+.x
mov rax, 0+.x
mov rax, [rbx+0+.x]
.quad 0+.x, 1
.long 0+$x
mov rax, 0+$x
mov rax, [rbx+0+$x]
.quad 0+$x, 1
.long 0+_x
mov rax, 0+_x
mov rax, [rbx+0+_x]
.quad 0+_x, 1
.long 0+'A
mov rax, 0+'A
mov rax, [rbx+0+'A]
.quad 0+'A, 1
.long 0+"x"
mov rax, 0+"x"
mov rax, [rbx+0+"x"]
.quad 0+"x", 1
.long 0+(2)
mov rax, 0+(2)
mov rax, [rbx+0+(2)]
.quad 0+(2), 1
.long 0++4
mov rax, 0++4
mov rax, [rbx+0++4]
.quad 0++4, 1
.long 0+-4
mov rax, 0+-4
mov rax, [rbx+0+-4]
.quad 0+-4, 1
.long 0+4
mov rax, 0+4
mov rax, [rbx+0+4]
.quad 0+4, 1
.long 0+e+1
mov rax, 0+e+1
mov rax, [rbx+0+e+1]
.quad 0+e+1, 1
.long 0+b
mov rax, 0+b
mov rax, [rbx+0+b]
.quad 0+b, 1
.long 0+f
mov rax, 0+f
mov rax, [rbx+0+f]
.quad 0+f, 1
.long 0+0x2
mov rax, 0+0x2
mov rax, [rbx+0+0x2]
.quad 0+0x2, 1
.long 0+(e)
mov rax, 0+(e)
mov rax, [rbx+0+(e)]
.quad 0+(e), 1
.long 0-x
mov rax, 0-x
mov rax, [rbx+0-x]
.quad 0-x, 1
.long 0-e
mov rax, 0-e
mov rax, [rbx+0-e]
.quad 0-e, 1
.long 0-E
mov rax, 0-E
mov rax, [rbx+0-E]
.quad 0-E, 1
.long 0-e1
mov rax, 0-e1
mov rax, [rbx+0-e1]
.quad 0-e1, 1
.long 0-E5
mov rax, 0-E5
mov rax, [rbx+0-E5]
.quad 0-E5, 1
.long 0-.L1
mov rax, 0-.L1
mov rax, [rbx+0-.L1]
.quad 0-.L1, 1
.long 0-.x
mov rax, 0-.x
mov rax, [rbx+0-.x]
.quad 0-.x, 1
.long 0-$x
mov rax, 0-$x
mov rax, [rbx+0-$x]
.quad 0-$x, 1
.long 0-_x
mov rax, 0-_x
mov rax, [rbx+0-_x]
.quad 0-_x, 1
.long 0-'A
mov rax, 0-'A
mov rax, [rbx+0-'A]
.quad 0-'A, 1
.long 0-"x"
mov rax, 0-"x"
mov rax, [rbx+0-"x"]
.quad 0-"x", 1
.long 0-(2)
mov rax, 0-(2)
mov rax, [rbx+0-(2)]
.quad 0-(2), 1
.long 0-+4
mov rax, 0-+4
mov rax, [rbx+0-+4]
.quad 0-+4, 1
.long 0--4
mov rax, 0--4
mov rax, [rbx+0--4]
.quad 0--4, 1
.long 0-4
mov rax, 0-4
mov rax, [rbx+0-4]
.quad 0-4, 1
.long 0-e+1
mov rax, 0-e+1
mov rax, [rbx+0-e+1]
.quad 0-e+1, 1
.long 0-b
mov rax, 0-b
mov rax, [rbx+0-b]
.quad 0-b, 1
.long 0-f
mov rax, 0-f
mov rax, [rbx+0-f]
.quad 0-f, 1
.long 0-0x2
mov rax, 0-0x2
mov rax, [rbx+0-0x2]
.quad 0-0x2, 1
.long 0-(e)
mov rax, 0-(e)
mov rax, [rbx+0-(e)]
.quad 0-(e), 1
.long 017+x
mov rax, 017+x
mov rax, [rbx+017+x]
.quad 017+x, 1
.long 017+e
mov rax, 017+e
mov rax, [rbx+017+e]
.quad 017+e, 1
.long 017+E
mov rax, 017+E
mov rax, [rbx+017+E]
.quad 017+E, 1
.long 017+e1
mov rax, 017+e1
mov rax, [rbx+017+e1]
.quad 017+e1, 1
.long 017+E5
mov rax, 017+E5
mov rax, [rbx+017+E5]
.quad 017+E5, 1
.long 017+.L1
mov rax, 017+.L1
mov rax, [rbx+017+.L1]
.quad 017+.L1, 1
.long 017+.x
mov rax, 017+.x
mov rax, [rbx+017+.x]
.quad 017+.x, 1
.long 017+$x
mov rax, 017+$x
mov rax, [rbx+017+$x]
.quad 017+$x, 1
.long 017+_x
mov rax, 017+_x
mov rax, [rbx+017+_x]
.quad 017+_x, 1
.long 017+'A
mov rax, 017+'A
mov rax, [rbx+017+'A]
.quad 017+'A, 1
.long 017+"x"
mov rax, 017+"x"
mov rax, [rbx+017+"x"]
.quad 017+"x", 1
.long 017+(2)
mov rax, 017+(2)
mov rax, [rbx+017+(2)]
.quad 017+(2), 1
.long 017++4
mov rax, 017++4
mov rax, [rbx+017++4]
.quad 017++4, 1
.long 017+-4
mov rax, 017+-4
mov rax, [rbx+017+-4]
.quad 017+-4, 1
.long 017+4
mov rax, 017+4
mov rax, [rbx+017+4]
.quad 017+4, 1
.long 017+e+1
mov rax, 017+e+1
mov rax, [rbx+017+e+1]
.quad 017+e+1, 1
.long 017+b
mov rax, 017+b
mov rax, [rbx+017+b]
.quad 017+b, 1
.long 017+f
mov rax, 017+f
mov rax, [rbx+017+f]
.quad 017+f, 1
.long 017+0x2
mov rax, 017+0x2
mov rax, [rbx+017+0x2]
.quad 017+0x2, 1
.long 017+(e)
mov rax, 017+(e)
mov rax, [rbx+017+(e)]
.quad 017+(e), 1
.long 017-x
mov rax, 017-x
mov rax, [rbx+017-x]
.quad 017-x, 1
.long 017-e
mov rax, 017-e
mov rax, [rbx+017-e]
.quad 017-e, 1
.long 017-E
mov rax, 017-E
mov rax, [rbx+017-E]
.quad 017-E, 1
.long 017-e1
mov rax, 017-e1
mov rax, [rbx+017-e1]
.quad 017-e1, 1
.long 017-E5
mov rax, 017-E5
mov rax, [rbx+017-E5]
.quad 017-E5, 1
.long 017-.L1
mov rax, 017-.L1
mov rax, [rbx+017-.L1]
.quad 017-.L1, 1
.long 017-.x
mov rax, 017-.x
mov rax, [rbx+017-.x]
.quad 017-.x, 1
.long 017-$x
mov rax, 017-$x
mov rax, [rbx+017-$x]
.quad 017-$x, 1
.long 017-_x
mov rax, 017-_x
mov rax, [rbx+017-_x]
.quad 017-_x, 1
.long 017-'A
mov rax, 017-'A
mov rax, [rbx+017-'A]
.quad 017-'A, 1
.long 017-"x"
mov rax, 017-"x"
mov rax, [rbx+017-"x"]
.quad 017-"x", 1
.long 017-(2)
mov rax, 017-(2)
mov rax, [rbx+017-(2)]
.quad 017-(2), 1
.long 017-+4
mov rax, 017-+4
mov rax, [rbx+017-+4]
.quad 017-+4, 1
.long 017--4
mov rax, 017--4
mov rax, [rbx+017--4]
.quad 017--4, 1
.long 017-4
mov rax, 017-4
mov rax, [rbx+017-4]
.quad 017-4, 1
.long 017-e+1
mov rax, 017-e+1
mov rax, [rbx+017-e+1]
.quad 017-e+1, 1
.long 017-b
mov rax, 017-b
mov rax, [rbx+017-b]
.quad 017-b, 1
.long 017-f
mov rax, 017-f
mov rax, [rbx+017-f]
.quad 017-f, 1
.long 017-0x2
mov rax, 017-0x2
mov rax, [rbx+017-0x2]
.quad 017-0x2, 1
.long 017-(e)
mov rax, 017-(e)
mov rax, [rbx+017-(e)]
.quad 017-(e), 1
.long 0x1f+x
mov rax, 0x1f+x
mov rax, [rbx+0x1f+x]
.quad 0x1f+x, 1
.long 0x1f+e
mov rax, 0x1f+e
mov rax, [rbx+0x1f+e]
.quad 0x1f+e, 1
.long 0x1f+E
mov rax, 0x1f+E
mov rax, [rbx+0x1f+E]
.quad 0x1f+E, 1
.long 0x1f+e1
mov rax, 0x1f+e1
mov rax, [rbx+0x1f+e1]
.quad 0x1f+e1, 1
.long 0x1f+E5
mov rax, 0x1f+E5
mov rax, [rbx+0x1f+E5]
.quad 0x1f+E5, 1
.long 0x1f+.L1
mov rax, 0x1f+.L1
mov rax, [rbx+0x1f+.L1]
.quad 0x1f+.L1, 1
.long 0x1f+.x
mov rax, 0x1f+.x
mov rax, [rbx+0x1f+.x]
.quad 0x1f+.x, 1
.long 0x1f+$x
mov rax, 0x1f+$x
mov rax, [rbx+0x1f+$x]
.quad 0x1f+$x, 1
.long 0x1f+_x
mov rax, 0x1f+_x
mov rax, [rbx+0x1f+_x]
.quad 0x1f+_x, 1
.long 0x1f+'A
mov rax, 0x1f+'A
mov rax, [rbx+0x1f+'A]
.quad 0x1f+'A, 1
.long 0x1f+"x"
mov rax, 0x1f+"x"
mov rax, [rbx+0x1f+"x"]
.quad 0x1f+"x", 1
.long 0x1f+(2)
mov rax, 0x1f+(2)
mov rax, [rbx+0x1f+(2)]
.quad 0x1f+(2), 1
.long 0x1f++4
mov rax, 0x1f++4
mov rax, [rbx+0x1f++4]
.quad 0x1f++4, 1
.long 0x1f+-4
mov rax, 0x1f+-4
mov rax, [rbx+0x1f+-4]
.quad 0x1f+-4, 1
.long 0x1f+4
mov rax, 0x1f+4
mov rax, [rbx+0x1f+4]
.quad 0x1f+4, 1
.long 0x1f+e+1
mov rax, 0x1f+e+1
mov rax, [rbx+0x1f+e+1]
.quad 0x1f+e+1, 1
.long 0x1f+b
mov rax, 0x1f+b
mov rax, [rbx+0x1f+b]
.quad 0x1f+b, 1
.long 0x1f+f
mov rax, 0x1f+f
mov rax, [rbx+0x1f+f]
.quad 0x1f+f, 1
.long 0x1f+0x2
mov rax, 0x1f+0x2
mov rax, [rbx+0x1f+0x2]
.quad 0x1f+0x2, 1
.long 0x1f+(e)
mov rax, 0x1f+(e)
mov rax, [rbx+0x1f+(e)]
.quad 0x1f+(e), 1
.long 0x1f-x
mov rax, 0x1f-x
mov rax, [rbx+0x1f-x]
.quad 0x1f-x, 1
.long 0x1f-e
mov rax, 0x1f-e
mov rax, [rbx+0x1f-e]
.quad 0x1f-e, 1
.long 0x1f-E
mov rax, 0x1f-E
mov rax, [rbx+0x1f-E]
.quad 0x1f-E, 1
.long 0x1f-e1
mov rax, 0x1f-e1
mov rax, [rbx+0x1f-e1]
.quad 0x1f-e1, 1
.long 0x1f-E5
mov rax, 0x1f-E5
mov rax, [rbx+0x1f-E5]
.quad 0x1f-E5, 1
.long 0x1f-.L1
mov rax, 0x1f-.L1
mov rax, [rbx+0x1f-.L1]
.quad 0x1f-.L1, 1
.long 0x1f-.x
mov rax, 0x1f-.x
mov rax, [rbx+0x1f-.x]
.quad 0x1f-.x, 1
.long 0x1f-$x
mov rax, 0x1f-$x
mov rax, [rbx+0x1f-$x]
.quad 0x1f-$x, 1
.long 0x1f-_x
mov rax, 0x1f-_x
mov rax, [rbx+0x1f-_x]
.quad 0x1f-_x, 1
.long 0x1f-'A
mov rax, 0x1f-'A
mov rax, [rbx+0x1f-'A]
.quad 0x1f-'A, 1
.long 0x1f-"x"
mov rax, 0x1f-"x"
mov rax, [rbx+0x1f-"x"]
.quad 0x1f-"x", 1
.long 0x1f-(2)
mov rax, 0x1f-(2)
mov rax, [rbx+0x1f-(2)]
.quad 0x1f-(2), 1
.long 0x1f-+4
mov rax, 0x1f-+4
mov rax, [rbx+0x1f-+4]
.quad 0x1f-+4, 1
.long 0x1f--4
mov rax, 0x1f--4
mov rax, [rbx+0x1f--4]
.quad 0x1f--4, 1
.long 0x1f-4
mov rax, 0x1f-4
mov rax, [rbx+0x1f-4]
.quad 0x1f-4, 1
.long 0x1f-e+1
mov rax, 0x1f-e+1
mov rax, [rbx+0x1f-e+1]
.quad 0x1f-e+1, 1
.long 0x1f-b
mov rax, 0x1f-b
mov rax, [rbx+0x1f-b]
.quad 0x1f-b, 1
.long 0x1f-f
mov rax, 0x1f-f
mov rax, [rbx+0x1f-f]
.quad 0x1f-f, 1
.long 0x1f-0x2
mov rax, 0x1f-0x2
mov rax, [rbx+0x1f-0x2]
.quad 0x1f-0x2, 1
.long 0x1f-(e)
mov rax, 0x1f-(e)
mov rax, [rbx+0x1f-(e)]
.quad 0x1f-(e), 1
.long 0X1F+x
mov rax, 0X1F+x
mov rax, [rbx+0X1F+x]
.quad 0X1F+x, 1
.long 0X1F+e
mov rax, 0X1F+e
mov rax, [rbx+0X1F+e]
.quad 0X1F+e, 1
.long 0X1F+E
mov rax, 0X1F+E
mov rax, [rbx+0X1F+E]
.quad 0X1F+E, 1
.long 0X1F+e1
mov rax, 0X1F+e1
mov rax, [rbx+0X1F+e1]
.quad 0X1F+e1, 1
.long 0X1F+E5
mov rax, 0X1F+E5
mov rax, [rbx+0X1F+E5]
.quad 0X1F+E5, 1
.long 0X1F+.L1
mov rax, 0X1F+.L1
mov rax, [rbx+0X1F+.L1]
.quad 0X1F+.L1, 1
.long 0X1F+.x
mov rax, 0X1F+.x
mov rax, [rbx+0X1F+.x]
.quad 0X1F+.x, 1
.long 0X1F+$x
mov rax, 0X1F+$x
mov rax, [rbx+0X1F+$x]
.quad 0X1F+$x, 1
.long 0X1F+_x
mov rax, 0X1F+_x
mov rax, [rbx+0X1F+_x]
.quad 0X1F+_x, 1
.long 0X1F+'A
mov rax, 0X1F+'A
mov rax, [rbx+0X1F+'A]
.quad 0X1F+'A, 1
.long 0X1F+"x"
mov rax, 0X1F+"x"
mov rax, [rbx+0X1F+"x"]
.quad 0X1F+"x", 1
.long 0X1F+(2)
mov rax, 0X1F+(2)
mov rax, [rbx+0X1F+(2)]
.quad 0X1F+(2), 1
.long 0X1F++4
mov rax, 0X1F++4
mov rax, [rbx+0X1F++4]
.quad 0X1F++4, 1
.long 0X1F+-4
mov rax, 0X1F+-4
mov rax, [rbx+0X1F+-4]
.quad 0X1F+-4, 1
.long 0X1F+4
mov rax, 0X1F+4
mov rax, [rbx+0X1F+4]
.quad 0X1F+4, 1
.long 0X1F+e+1
mov rax, 0X1F+e+1
mov rax, [rbx+0X1F+e+1]
.quad 0X1F+e+1, 1
.long 0X1F+b
mov rax, 0X1F+b
mov rax, [rbx+0X1F+b]
.quad 0X1F+b, 1
.long 0X1F+f
mov rax, 0X1F+f
mov rax, [rbx+0X1F+f]
.quad 0X1F+f, 1
.long 0X1F+0x2
mov rax, 0X1F+0x2
mov rax, [rbx+0X1F+0x2]
.quad 0X1F+0x2, 1
.long 0X1F+(e)
mov rax, 0X1F+(e)
mov rax, [rbx+0X1F+(e)]
.quad 0X1F+(e), 1
.long 0X1F-x
mov rax, 0X1F-x
mov rax, [rbx+0X1F-x]
.quad 0X1F-x, 1
.long 0X1F-e
mov rax, 0X1F-e
mov rax, [rbx+0X1F-e]
.quad 0X1F-e, 1
.long 0X1F-E
mov rax, 0X1F-E
mov rax, [rbx+0X1F-E]
.quad 0X1F-E, 1
.long 0X1F-e1
mov rax, 0X1F-e1
mov rax, [rbx+0X1F-e1]
.quad 0X1F-e1, 1
.long 0X1F-E5
mov rax, 0X1F-E5
mov rax, [rbx+0X1F-E5]
.quad 0X1F-E5, 1
.long 0X1F-.L1
mov rax, 0X1F-.L1
mov rax, [rbx+0X1F-.L1]
.quad 0X1F-.L1, 1
.long 0X1F-.x
mov rax, 0X1F-.x
mov rax, [rbx+0X1F-.x]
.quad 0X1F-.x, 1
.long 0X1F-$x
mov rax, 0X1F-$x
mov rax, [rbx+0X1F-$x]
.quad 0X1F-$x, 1
.long 0X1F-_x
mov rax, 0X1F-_x
mov rax, [rbx+0X1F-_x]
.quad 0X1F-_x, 1
.long 0X1F-'A
mov rax, 0X1F-'A
mov rax, [rbx+0X1F-'A]
.quad 0X1F-'A, 1
.long 0X1F-"x"
mov rax, 0X1F-"x"
mov rax, [rbx+0X1F-"x"]
.quad 0X1F-"x", 1
.long 0X1F-(2)
mov rax, 0X1F-(2)
mov rax, [rbx+0X1F-(2)]
.quad 0X1F-(2), 1
.long 0X1F-+4
mov rax, 0X1F-+4
mov rax, [rbx+0X1F-+4]
.quad 0X1F-+4, 1
.long 0X1F--4
mov rax, 0X1F--4
mov rax, [rbx+0X1F--4]
.quad 0X1F--4, 1
.long 0X1F-4
mov rax, 0X1F-4
mov rax, [rbx+0X1F-4]
.quad 0X1F-4, 1
.long 0X1F-e+1
mov rax, 0X1F-e+1
mov rax, [rbx+0X1F-e+1]
.quad 0X1F-e+1, 1
.long 0X1F-b
mov rax, 0X1F-b
mov rax, [rbx+0X1F-b]
.quad 0X1F-b, 1
.long 0X1F-f
mov rax, 0X1F-f
mov rax, [rbx+0X1F-f]
.quad 0X1F-f, 1
.long 0X1F-0x2
mov rax, 0X1F-0x2
mov rax, [rbx+0X1F-0x2]
.quad 0X1F-0x2, 1
.long 0X1F-(e)
mov rax, 0X1F-(e)
mov rax, [rbx+0X1F-(e)]
.quad 0X1F-(e), 1
.long 0b1+x
mov rax, 0b1+x
mov rax, [rbx+0b1+x]
.quad 0b1+x, 1
.long 0b1+e
mov rax, 0b1+e
mov rax, [rbx+0b1+e]
.quad 0b1+e, 1
.long 0b1+E
mov rax, 0b1+E
mov rax, [rbx+0b1+E]
.quad 0b1+E, 1
.long 0b1+e1
mov rax, 0b1+e1
mov rax, [rbx+0b1+e1]
.quad 0b1+e1, 1
.long 0b1+E5
mov rax, 0b1+E5
mov rax, [rbx+0b1+E5]
.quad 0b1+E5, 1
.long 0b1+.L1
mov rax, 0b1+.L1
mov rax, [rbx+0b1+.L1]
.quad 0b1+.L1, 1
.long 0b1+.x
mov rax, 0b1+.x
mov rax, [rbx+0b1+.x]
.quad 0b1+.x, 1
.long 0b1+$x
mov rax, 0b1+$x
mov rax, [rbx+0b1+$x]
.quad 0b1+$x, 1
.long 0b1+_x
mov rax, 0b1+_x
mov rax, [rbx+0b1+_x]
.quad 0b1+_x, 1
.long 0b1+'A
mov rax, 0b1+'A
mov rax, [rbx+0b1+'A]
.quad 0b1+'A, 1
.long 0b1+"x"
mov rax, 0b1+"x"
mov rax, [rbx+0b1+"x"]
.quad 0b1+"x", 1
.long 0b1+(2)
mov rax, 0b1+(2)
mov rax, [rbx+0b1+(2)]
.quad 0b1+(2), 1
.long 0b1++4
mov rax, 0b1++4
mov rax, [rbx+0b1++4]
.quad 0b1++4, 1
.long 0b1+-4
mov rax, 0b1+-4
mov rax, [rbx+0b1+-4]
.quad 0b1+-4, 1
.long 0b1+4
mov rax, 0b1+4
mov rax, [rbx+0b1+4]
.quad 0b1+4, 1
.long 0b1+e+1
mov rax, 0b1+e+1
mov rax, [rbx+0b1+e+1]
.quad 0b1+e+1, 1
.long 0b1+b
mov rax, 0b1+b
mov rax, [rbx+0b1+b]
.quad 0b1+b, 1
.long 0b1+f
mov rax, 0b1+f
mov rax, [rbx+0b1+f]
.quad 0b1+f, 1
.long 0b1+0x2
mov rax, 0b1+0x2
mov rax, [rbx+0b1+0x2]
.quad 0b1+0x2, 1
.long 0b1+(e)
mov rax, 0b1+(e)
mov rax, [rbx+0b1+(e)]
.quad 0b1+(e), 1
.long 0b1-x
mov rax, 0b1-x
mov rax, [rbx+0b1-x]
.quad 0b1-x, 1
.long 0b1-e
mov rax, 0b1-e
mov rax, [rbx+0b1-e]
.quad 0b1-e, 1
.long 0b1-E
mov rax, 0b1-E
mov rax, [rbx+0b1-E]
.quad 0b1-E, 1
.long 0b1-e1
mov rax, 0b1-e1
mov rax, [rbx+0b1-e1]
.quad 0b1-e1, 1
.long 0b1-E5
mov rax, 0b1-E5
mov rax, [rbx+0b1-E5]
.quad 0b1-E5, 1
.long 0b1-.L1
mov rax, 0b1-.L1
mov rax, [rbx+0b1-.L1]
.quad 0b1-.L1, 1
.long 0b1-.x
mov rax, 0b1-.x
mov rax, [rbx+0b1-.x]
.quad 0b1-.x, 1
.long 0b1-$x
mov rax, 0b1-$x
mov rax, [rbx+0b1-$x]
.quad 0b1-$x, 1
.long 0b1-_x
mov rax, 0b1-_x
mov rax, [rbx+0b1-_x]
.quad 0b1-_x, 1
.long 0b1-'A
mov rax, 0b1-'A
mov rax, [rbx+0b1-'A]
.quad 0b1-'A, 1
.long 0b1-"x"
mov rax, 0b1-"x"
mov rax, [rbx+0b1-"x"]
.quad 0b1-"x", 1
.long 0b1-(2)
mov rax, 0b1-(2)
mov rax, [rbx+0b1-(2)]
.quad 0b1-(2), 1
.long 0b1-+4
mov rax, 0b1-+4
mov rax, [rbx+0b1-+4]
.quad 0b1-+4, 1
.long 0b1--4
mov rax, 0b1--4
mov rax, [rbx+0b1--4]
.quad 0b1--4, 1
.long 0b1-4
mov rax, 0b1-4
mov rax, [rbx+0b1-4]
.quad 0b1-4, 1
.long 0b1-e+1
mov rax, 0b1-e+1
mov rax, [rbx+0b1-e+1]
.quad 0b1-e+1, 1
.long 0b1-b
mov rax, 0b1-b
mov rax, [rbx+0b1-b]
.quad 0b1-b, 1
.long 0b1-f
mov rax, 0b1-f
mov rax, [rbx+0b1-f]
.quad 0b1-f, 1
.long 0b1-0x2
mov rax, 0b1-0x2
mov rax, [rbx+0b1-0x2]
.quad 0b1-0x2, 1
.long 0b1-(e)
mov rax, 0b1-(e)
mov rax, [rbx+0b1-(e)]
.quad 0b1-(e), 1
.long 8+x
mov rax, 8+x
mov rax, [rbx+8+x]
.quad 8+x, 1
.long 8+e
mov rax, 8+e
mov rax, [rbx+8+e]
.quad 8+e, 1
.long 8+E
mov rax, 8+E
mov rax, [rbx+8+E]
.quad 8+E, 1
.long 8+e1
mov rax, 8+e1
mov rax, [rbx+8+e1]
.quad 8+e1, 1
.long 8+E5
mov rax, 8+E5
mov rax, [rbx+8+E5]
.quad 8+E5, 1
.long 8+.L1
mov rax, 8+.L1
mov rax, [rbx+8+.L1]
.quad 8+.L1, 1
.long 8+.x
mov rax, 8+.x
mov rax, [rbx+8+.x]
.quad 8+.x, 1
.long 8+$x
mov rax, 8+$x
mov rax, [rbx+8+$x]
.quad 8+$x, 1
.long 8+_x
mov rax, 8+_x
mov rax, [rbx+8+_x]
.quad 8+_x, 1
.long 8+'A
mov rax, 8+'A
mov rax, [rbx+8+'A]
.quad 8+'A, 1
.long 8+"x"
mov rax, 8+"x"
mov rax, [rbx+8+"x"]
.quad 8+"x", 1
.long 8+(2)
mov rax, 8+(2)
mov rax, [rbx+8+(2)]
.quad 8+(2), 1
.long 8++4
mov rax, 8++4
mov rax, [rbx+8++4]
.quad 8++4, 1
.long 8+-4
mov rax, 8+-4
mov rax, [rbx+8+-4]
.quad 8+-4, 1
.long 8+4
mov rax, 8+4
mov rax, [rbx+8+4]
.quad 8+4, 1
.long 8+e+1
mov rax, 8+e+1
mov rax, [rbx+8+e+1]
.quad 8+e+1, 1
.long 8+b
mov rax, 8+b
mov rax, [rbx+8+b]
.quad 8+b, 1
.long 8+f
mov rax, 8+f
mov rax, [rbx+8+f]
.quad 8+f, 1
.long 8+0x2
mov rax, 8+0x2
mov rax, [rbx+8+0x2]
.quad 8+0x2, 1
.long 8+(e)
mov rax, 8+(e)
mov rax, [rbx+8+(e)]
.quad 8+(e), 1
.long 8-x
mov rax, 8-x
mov rax, [rbx+8-x]
.quad 8-x, 1
.long 8-e
mov rax, 8-e
mov rax, [rbx+8-e]
.quad 8-e, 1
.long 8-E
mov rax, 8-E
mov rax, [rbx+8-E]
.quad 8-E, 1
.long 8-e1
mov rax, 8-e1
mov rax, [rbx+8-e1]
.quad 8-e1, 1
.long 8-E5
mov rax, 8-E5
mov rax, [rbx+8-E5]
.quad 8-E5, 1
.long 8-.L1
mov rax, 8-.L1
mov rax, [rbx+8-.L1]
.quad 8-.L1, 1
.long 8-.x
mov rax, 8-.x
mov rax, [rbx+8-.x]
.quad 8-.x, 1
.long 8-$x
mov rax, 8-$x
mov rax, [rbx+8-$x]
.quad 8-$x, 1
.long 8-_x
mov rax, 8-_x
mov rax, [rbx+8-_x]
.quad 8-_x, 1
.long 8-'A
mov rax, 8-'A
mov rax, [rbx+8-'A]
.quad 8-'A, 1
.long 8-"x"
mov rax, 8-"x"
mov rax, [rbx+8-"x"]
.quad 8-"x", 1
.long 8-(2)
mov rax, 8-(2)
mov rax, [rbx+8-(2)]
.quad 8-(2), 1
.long 8-+4
mov rax, 8-+4
mov rax, [rbx+8-+4]
.quad 8-+4, 1
.long 8--4
mov rax, 8--4
mov rax, [rbx+8--4]
.quad 8--4, 1
.long 8-4
mov rax, 8-4
mov rax, [rbx+8-4]
.quad 8-4, 1
.long 8-e+1
mov rax, 8-e+1
mov rax, [rbx+8-e+1]
.quad 8-e+1, 1
.long 8-b
mov rax, 8-b
mov rax, [rbx+8-b]
.quad 8-b, 1
.long 8-f
mov rax, 8-f
mov rax, [rbx+8-f]
.quad 8-f, 1
.long 8-0x2
mov rax, 8-0x2
mov rax, [rbx+8-0x2]
.quad 8-0x2, 1
.long 8-(e)
mov rax, 8-(e)
mov rax, [rbx+8-(e)]
.quad 8-(e), 1
.long 255+x
mov rax, 255+x
mov rax, [rbx+255+x]
.quad 255+x, 1
.long 255+e
mov rax, 255+e
mov rax, [rbx+255+e]
.quad 255+e, 1
.long 255+E
mov rax, 255+E
mov rax, [rbx+255+E]
.quad 255+E, 1
.long 255+e1
mov rax, 255+e1
mov rax, [rbx+255+e1]
.quad 255+e1, 1
.long 255+E5
mov rax, 255+E5
mov rax, [rbx+255+E5]
.quad 255+E5, 1
.long 255+.L1
mov rax, 255+.L1
mov rax, [rbx+255+.L1]
.quad 255+.L1, 1
.long 255+.x
mov rax, 255+.x
mov rax, [rbx+255+.x]
.quad 255+.x, 1
.long 255+$x
mov rax, 255+$x
mov rax, [rbx+255+$x]
.quad 255+$x, 1
.long 255+_x
mov rax, 255+_x
mov rax, [rbx+255+_x]
.quad 255+_x, 1
.long 255+'A
mov rax, 255+'A
mov rax, [rbx+255+'A]
.quad 255+'A, 1
.long 255+"x"
mov rax, 255+"x"
mov rax, [rbx+255+"x"]
.quad 255+"x", 1
.long 255+(2)
mov rax, 255+(2)
mov rax, [rbx+255+(2)]
.quad 255+(2), 1
.long 255++4
mov rax, 255++4
mov rax, [rbx+255++4]
.quad 255++4, 1
.long 255+-4
mov rax, 255+-4
mov rax, [rbx+255+-4]
.quad 255+-4, 1
.long 255+4
mov rax, 255+4
mov rax, [rbx+255+4]
.quad 255+4, 1
.long 255+e+1
mov rax, 255+e+1
mov rax, [rbx+255+e+1]
.quad 255+e+1, 1
.long 255+b
mov rax, 255+b
mov rax, [rbx+255+b]
.quad 255+b, 1
.long 255+f
mov rax, 255+f
mov rax, [rbx+255+f]
.quad 255+f, 1
.long 255+0x2
mov rax, 255+0x2
mov rax, [rbx+255+0x2]
.quad 255+0x2, 1
.long 255+(e)
mov rax, 255+(e)
mov rax, [rbx+255+(e)]
.quad 255+(e), 1
.long 255-x
mov rax, 255-x
mov rax, [rbx+255-x]
.quad 255-x, 1
.long 255-e
mov rax, 255-e
mov rax, [rbx+255-e]
.quad 255-e, 1
.long 255-E
mov rax, 255-E
mov rax, [rbx+255-E]
.quad 255-E, 1
.long 255-e1
mov rax, 255-e1
mov rax, [rbx+255-e1]
.quad 255-e1, 1
.long 255-E5
mov rax, 255-E5
mov rax, [rbx+255-E5]
.quad 255-E5, 1
.long 255-.L1
mov rax, 255-.L1
mov rax, [rbx+255-.L1]
.quad 255-.L1, 1
.long 255-.x
mov rax, 255-.x
mov rax, [rbx+255-.x]
.quad 255-.x, 1
.long 255-$x
mov rax, 255-$x
mov rax, [rbx+255-$x]
.quad 255-$x, 1
.long 255-_x
mov rax, 255-_x
mov rax, [rbx+255-_x]
.quad 255-_x, 1
.long 255-'A
mov rax, 255-'A
mov rax, [rbx+255-'A]
.quad 255-'A, 1
.long 255-"x"
mov rax, 255-"x"
mov rax, [rbx+255-"x"]
.quad 255-"x", 1
.long 255-(2)
mov rax, 255-(2)
mov rax, [rbx+255-(2)]
.quad 255-(2), 1
.long 255-+4
mov rax, 255-+4
mov rax, [rbx+255-+4]
.quad 255-+4, 1
.long 255--4
mov rax, 255--4
mov rax, [rbx+255--4]
.quad 255--4, 1
.long 255-4
mov rax, 255-4
mov rax, [rbx+255-4]
.quad 255-4, 1
.long 255-e+1
mov rax, 255-e+1
mov rax, [rbx+255-e+1]
.quad 255-e+1, 1
.long 255-b
mov rax, 255-b
mov rax, [rbx+255-b]
.quad 255-b, 1
.long 255-f
mov rax, 255-f
mov rax, [rbx+255-f]
.quad 255-f, 1
.long 255-0x2
mov rax, 255-0x2
mov rax, [rbx+255-0x2]
.quad 255-0x2, 1
.long 255-(e)
mov rax, 255-(e)
mov rax, [rbx+255-(e)]
.quad 255-(e), 1

# ② . 이 있고 지수가 없는 실수 (137줄)
.float 1.0,0.1,-0.0
.float 1.5,-2.0,0.0
.float 1.000000059604644775390625
.float 1.000000059604644775390626
.float -0.0
.double 1.0,0.1
.double 1.5,-2.0,0.0
.double 1.00000000000000011102230246251565404236316680908203125
.double 1.5, -2., 3.25e-3, 1E10, +7
.float  0.5, 6
.double 1.0000000000000002
.double -0.0
.double -1.5
.double - 1.5
.double 700111.562
.double 700111.
.double 532379.680
.double 532379.
.double 71724.569
.double 71724.
.double 767081.807
.double 767081.
.double 108273.103
.double 108273.
.double 123337.171
.double 123337.
.double 579875.666
.double 579875.
.double 287210.525
.double 287210.
.double 28890.724
.double 28890.
.double 357321.46
.double 357321.
.double 677526.306
.double 677526.
.double 532570.40
.double 532570.
.double 79750.865
.double 79750.
.double 516062.969
.double 516062.
.double 973083.531
.double 973083.
.double 905542.527
.double 905542.
.double 559685.32
.double 559685.
.double 663900.297
.double 663900.
.double 359400.769
.double 359400.
.double 77979.731
.double 77979.
.double 768574.182
.double 768574.
.double 264655.699
.double 264655.
.double 443429.315
.double 443429.
.double 540510.22
.double 540510.
.double 101592.660
.double 101592.
.double 781870.892
.double 781870.
.double 516179.77
.double 516179.
.double 656299.479
.double 656299.
.double 2878.31
.double 2878.
.double 481273.993
.double 481273.
.double 222815.589
.double 222815.
.double 376469.661
.double 376469.
.double 440464.818
.double 440464.
.double 309581.765
.double 309581.
.double 657245.261
.double 657245.
.double 109342.754
.double 109342.
.double 65274.21
.double 65274.
.double 928534.605
.double 928534.
.double 769786.309
.double 769786.
.double 91363.893
.double 91363.
.double 551225.782
.double 551225.
.double 600889.122
.double 600889.
.double 991706.585
.double 991706.
.double 636431.129
.double 636431.
.double 719456.451
.double 719456.
.double 415951.486
.double 415951.
.double 834968.571
.double 834968.
.double 246831.397
.double 246831.
.double 814641.397
.double 814641.
.double 424041.175
.double 424041.
.double 296723.257
.double 296723.
.double 641947.812
.double 641947.
.double 506176.659
.double 506176.
.double 173398.835
.double 173398.
.double 451353.332
.double 451353.
.double 580280.10
.double 580280.
.double 706133.258
.double 706133.
.double 452826.884
.double 452826.
.double 244419.53
.double 244419.
.double 466623.157
.double 466623.
.float  1.0,   0.1,   -0.0
.double	1.0, 0.1
.double 0.5

# ③ 실수 값이 구분되지 않거나 이름이 되는 줄 (5줄)
.double 1.05e1
.double 1.5e1
.double 1.50e1
.double 0.001e3
.double 99999999999999999999e1
