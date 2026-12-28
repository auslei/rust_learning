#!/usr/bin/env bash
# Checks reset.sh on a throwaway copy, so your own lessons are never touched.
set -u
root="$(cd "$(dirname "$0")/.." && pwd)"
box="$(mktemp -d)" && [ -n "$box" ] || { echo "No temp folder. Stopped." >&2; exit 1; }
trap 'rm -rf "$box"' EXIT
fails=0
check() { if eval "$2"; then echo "ok   $1"; else echo "FAIL $1"; fails=1; fi; }

cp "$root/reset.sh" "$box/" && cp -R "$root/templates" "$box/templates" &&
  cp -R "$box/templates/." "$box/" && cd "$box" || exit 1
t=01_foundations
echo "my work" > $t/mine.txt

for answer in no y YES ""; do
  echo "$answer" | ./reset.sh $t >/dev/null 2>&1
  check "answer '$answer' changes nothing" "[ -f $t/mine.txt ] && [ ! -d attempts ]"
done
./reset.sh $t </dev/null >/dev/null 2>&1
check "no input changes nothing" "[ -f $t/mine.txt ] && [ ! -d attempts ]"

for bad in nope ../templates . "" 01_foundations/src; do
  out="$(echo yes | ./reset.sh "$bad" 2>&1)"; code=$?
  check "bad topic '$bad' fails and lists topics" "[ $code -ne 0 ] && grep -q $t <<<\"\$out\" && [ ! -d attempts ]"
done

echo yes | ./reset.sh $t >/dev/null 2>&1
check "yes restores the clean lesson" "diff -r templates/$t $t"
check "yes keeps the old attempt" "[ \"\$(cat attempts/$t-*/mine.txt)\" = 'my work' ]"
check "other lesson untouched" "diff -r templates/02_mini_numpy 02_mini_numpy"

rm -rf $t
echo yes | ./reset.sh $t >/dev/null 2>&1
check "restores a missing lesson" "diff -r templates/$t $t"
exit $fails
