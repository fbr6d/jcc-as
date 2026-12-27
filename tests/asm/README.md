# jcc-as 전체 시험 파일

1부 「jcc-as 어셈블러」의 실측 입력(`~/Documents/jcc/book2/facts/m1~m9`)에서 모았어요.

## 파일
- `all.s` — 받아야 하는 입력 전체(915문장)
  - 명령 180개 전부, 자료·문자열·실수·정렬·이름 지시자, 메모리 주소 형식, 식, `@PLT`·`@GOTPCREL`·`@tpoff`·`@gottpoff`, `OFFSET FLAT:`, `fs:` 포함
  - 모든 줄이 1부 EBNF를 통과하고 GNU as 2.47이 경고 없이 조립해요.
  - 재배치 9종이 나와요: R_X86_64_64·32·32S·PC32·PLT32·PC64·GOTPCREL·TPOFF32·GOTTPOFF
  - 라벨 정의는 섹션 앞과 맨 끝 "손으로 쓴 부분"에만 있어요. 나머지 이름 참조는 정의 없는 바깥 이름이라 재배치로 남아요.
- `all.lst` — 줄마다 GNU as가 만든 바이트(`as -aln` 목록). 한 줄씩 대조할 때 써요.
- `all.gnu.o` · `all.gnu.objdump.txt` · `all.gnu.readelf.txt` — GNU as 2.47(`--64 -mx86-used-note=no -mrelax-relocations=no`) 기대 결과
- `errors/` — 거부해야 하는 입력 161개(책의 ❌ 예, 중복 제거). 옆의 `.gnu.stderr`는 GNU as 오류 원문이에요.
  - `gnu-accepts.txt`의 10개는 GNU as는 받지만 jcc-as는 거부해야 하는 것들이에요(책 "GNU as와 다른 점").
- `check.sh` — 비교 스크립트

## 쓰는 법
```fish
cd tests/asm   # jcc-as 프로젝트 폴더에서
./check.sh path/to/jcc-as
```
- 1단계: `all.s`를 조립해서 objdump의 명령 바이트·재배치, `.data`·`.rodata`·`.tdata` 내용을 GNU 결과와 비교해요. 섹션 배치·파일 크기는 도구마다 달라도 되니 비교하지 않아요. 다른 곳은 `out/diff.txt`에 남아요.
- 2단계: `errors/*.s`가 모두 0이 아닌 종료 값으로 거부되는지 봐요.
- GNU as로 시험하면 1단계는 모두 일치하고, 2단계는 `gnu-accepts.txt`의 10개만 "받아 버림"으로 나와요(정상).
