#!/bin/bash
# Try reproduce.sh on cryobrick's extra comma, before and after the fix, and on tests that can't give an answer.
set -euo pipefail
cd "$(dirname "$0")"

docker build -q -t comma-before --build-arg COMMIT=33410260e6949ef86e388f428bcf63e6200dcc51 - <../projects/cryobrick.Dockerfile
docker build -q -t comma-after --build-arg COMMIT=089235ee1642487b5d4f24394997f7ff99985a49 - <../projects/cryobrick.Dockerfile
# The fix added the check. Remove it, so the test's patch applies before and after the fix.
printf 'FROM comma-after\nRUN rm check-es2015.js\n' | docker build -q -t comma-after -

work=$(mktemp -d)
trap 'rm -r "$work"' EXIT
docker run --rm comma-after git show --format= HEAD -- check-es2015.js >"$work/check.patch"
echo "not a patch" >"$work/broken.patch"
# Git warns about the space at the end of the line.
printf '%s\n' "--- /dev/null" "+++ b/note.js" "@@ -0,0 +1 @@" "+// NOT ES2015: js/screens/home.js:113 " >"$work/quote.patch"

wrong=0
# try NAME ANSWER IMAGE PATCH COMMAND [FAILURE]
try() {
	got=$(../reproduce.sh "$3" "$work/$4" "$5" "${6:-NOT ES2015: js/screens/home.js:113}" 2>&1 | tee "$work/log" | tail -n 1) || true
	if [ "$got" = "$2" ]; then echo "ok     $1: $got"; else
		echo "WRONG  $1: $got, not $2"
		cat "$work/log"
		wrong=1
	fi
}
try "before the fix" "fails as claimed" comma-before check.patch "node check-es2015.js"
try "after the fix" "doesn't fail" comma-after check.patch "node check-es2015.js"
try "broken patch" "couldn't run" comma-before broken.patch "node check-es2015.js"
try "broken test" "couldn't run" comma-before check.patch "echo '}' >>check-es2015.js; node check-es2015.js"
try "failure text in the patch" "refused: the patch contains the failure text" comma-before quote.patch "node missing.js"
try "failure text in Git's warning" "couldn't run" comma-before quote.patch "node missing.js" "adds whitespace errors"
try "acorn missing" "couldn't run" comma-before check.patch "rm -r ../node_modules; node check-es2015.js"
# With internet access, this one would pass.
try "uses the internet" "couldn't run" comma-before check.patch "git ls-remote https://github.com/cryobrick/compass"
try "stopped from outside" "couldn't run" comma-before check.patch "node check-es2015.js; kill 1; sleep 9"
TIMEOUT=5 try "freezes the timer and never ends" "couldn't run" comma-before check.patch 'kill -STOP $PPID; while :; do :; done'
try "fails after 1 MB of output" "fails as claimed" comma-before check.patch "yes | head -c 1100000; node check-es2015.js"
try "leaves 400 dead processes" "fails as claimed" comma-before check.patch 'for i in $(seq 400); do (true &); done; node check-es2015.js'
try "failure text ends in a line break" "fails as claimed" comma-before check.patch "echo it broke; exit 1" $'it broke\n'
# The second line alone is in the patch. That is fine, because the text is compared as a whole.
try "claims two lines, one from each stream" "fails as claimed" comma-before check.patch \
	"echo checking home.js; echo 'NOT ES2015: ' >&2; echo; echo >&2; exit 1" $'checking home.js\nNOT ES2015: '
exit $wrong
