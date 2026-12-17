#!/usr/bin/env bash
# 사용법: ./check.sh <내 jcc-as 실행 파일>
#   1) all.s를 조립해서 GNU as 결과와 명령 바이트·재배치를 비교해요.
#   2) errors/*.s는 모두 거부(0이 아닌 종료 값)해야 해요.
AS=${1:?"사용법: ./check.sh <jcc-as 경로>"}
cd "$(dirname "$0")" || exit 2
mkdir -p out

echo "== 1. all.s 조립"
"$AS" -o out/all.mine.o all.s || { echo "조립 실패"; exit 1; }
# 섹션 배치·파일 크기는 도구마다 달라도 돼요. 명령 바이트와 재배치만 비교해요.
norm() { objdump -dr -Mintel "$1" | sed -n '/^Disassembly/,$p' | grep -vE '^$|file format'; }
norm all.gnu.o > out/gnu.txt
norm out/all.mine.o > out/mine.txt
if diff -u out/gnu.txt out/mine.txt > out/diff.txt; then
  echo "명령 바이트·재배치 일치"
else
  echo "다른 곳 $(grep -c '^[-+][^-+]' out/diff.txt)줄 → out/diff.txt"
fi
for s in .data .rodata .tdata; do
  objdump -s -j $s all.gnu.o > out/gnu$s.txt 2>/dev/null
  objdump -s -j $s out/all.mine.o > out/mine$s.txt 2>/dev/null
  diff -q <(tail -n +4 out/gnu$s.txt) <(tail -n +4 out/mine$s.txt) > /dev/null && echo "$s 내용 일치" || echo "$s 내용 다름"
done

echo "== 2. errors/ 거부 확인"
ok=0; bad=0
for f in errors/*.s; do
  if "$AS" -o out/err.o "$f" 2> /dev/null; then echo "받아 버림: $f"; bad=$((bad+1)); else ok=$((ok+1)); fi
done
echo "거부 $ok개 · 잘못 받음 $bad개"
