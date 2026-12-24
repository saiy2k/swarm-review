#!/bin/bash
# Try reproduce.sh on cryobrick's extra comma, before and after the fix, and on tests that can't give an answer.
set -euo pipefail
cd "$(dirname "$0")"

docker build -q -t comma-before --build-arg COMMIT=33410260e6949ef86e388f428bcf63e6200dcc51 - <Dockerfile
docker build -q -t comma-after --build-arg COMMIT=089235ee1642487b5d4f24394997f7ff99985a49 - <Dockerfile

work=$(mktemp -d)
trap 'rm -r "$work"' EXIT
docker run --rm comma-after git show --format= HEAD -- check-es2015.js >"$work/check.patch"
echo "not a patch" >"$work/broken.patch"
# Git warns about the space at the end of the line, and quotes the line.
printf '%s\n' "--- /dev/null" "+++ b/note.js" "@@ -0,0 +1 @@" "+// NOT ES2015: js/screens/home.js:113 " >"$work/quote.patch"

wrong=0
# try NAME ANSWER IMAGE PATCH COMMAND
try() {
	got=$(../../reproduce.sh "$3" "$work/$4" "$5" "NOT ES2015: js/screens/home.js:113" | tee "$work/log" | tail -n 1)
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
try "patch quotes the failure" "couldn't run" comma-before quote.patch "node missing.js"
try "acorn missing" "couldn't run" comma-before check.patch "rm -r ../node_modules; node check-es2015.js"
# With internet access, this one would pass.
try "uses the internet" "couldn't run" comma-before check.patch "git ls-remote https://github.com/cryobrick/compass"
TIMEOUT=5 try "never ends" "couldn't run" comma-before check.patch "while :; do :; done"
exit $wrong
