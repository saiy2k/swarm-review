#!/bin/bash
# Try check.sh on the five findings in findings/, before and after each fix, and on findings it must refuse.
# The first run takes about 15 minutes, most of it building rust-payjoin twice.
set -euo pipefail
cd "$(dirname "$0")/.."

work=$(mktemp -d)
trap 'rm -r "$work"' EXIT

wrong=0
# try NAME ANSWER COMMAND...
try() {
	got=$("${@:3}" 2>&1 | tee "$work/log" | tail -n 1) || true
	if [ "$got" = "$2" ]; then echo "ok     $1: $got"; else
		echo "WRONG  $1: $got, not $2"
		cat "$work/log"
		wrong=1
	fi
}
get() { jq -r "$1" "findings/$name/finding.json"; }
build() { docker build -q -t "$1" --build-arg "COMMIT=$2" - <"projects/$project.Dockerfile" >/dev/null; }

while read -r project name fix; do
	build "$name:before" "$(get .commit)"
	build "$name:after" "$fix"
	try "$name, before the fix" "fails as claimed" ./check.sh "$name:before" "findings/$name"
	try "$name, after the fix" "doesn't fail" \
		./reproduce.sh "$name:after" "findings/$name/test.patch" "$(get .command)" "$(get .failure)"
done <<'END'
cryobrick cryobrick-psbt-import da66b5e171f407ac63c0989a259eb3e603ffb847
embit embit-cut-off-number ff98e0f34661773c37bdf4bdbbaa282992627b27
embit embit-extra-space 9c305f1bb77491bd91f66f89cabe64f720b7ef45
embit embit-version-order 04ef596288eec7ec1be408db3522b8bd358d5955
rust-payjoin rust-payjoin-fee-overflow cb915d083bdb7e07f1add8f3d9b917d7bffd371e
END

name=embit-extra-space
printf 'FROM %s:before\nLABEL test=false\n' $name | docker build -q -t own-tests-fail - >/dev/null
try "the project's own tests fail" "couldn't run" ./check.sh own-tests-fail findings/$name

# bad ANSWER CHANGE: the same finding with one thing changed
bad() {
	rm -rf "$work/bad"
	cp -r findings/$name "$work/bad"
	jq "$2" "findings/$name/finding.json" >"$work/bad/finding.json"
	try "$2" "refused: $1" ./check.sh $name:before "$work/bad"
}
bad "there is no file src/embit/bip93.py" '.file = "src/embit/bip93.py"'
bad "there is no file src/embit" '.file = "src/embit"'
bad "line 14 of src/embit/bip39.py doesn't say: words = mnemonic.strip().split()" '.line = 14.0'
bad "line 9999 of src/embit/bip39.py doesn't say: words = mnemonic.strip().split()" '.line = 9999'
bad "line 13 of src/embit/bip39.py doesn't say: x fails as claimed" '.code = "x\nfails as claimed"'
bad "line is missing, or isn't a line number" '.line = "13"'
bad "failure is missing, or isn't text" 'del(.failure)'
bad "failure is missing, or isn't text" '.failure = "\u0000 "'
bad "commit isn't the one in the image" '.commit = "9c305f1bb77491bd91f66f89cabe64f720b7ef45"'
bad "finding.json is missing, or isn't one JSON object" '"no finding"'
bad "finding.json is missing, or isn't one JSON object" '{}, .'
mkdir "$work/no-test"
cp findings/$name/finding.json "$work/no-test"
try "no test.patch" "refused: test.patch isn't a file, or is empty" ./check.sh $name:before "$work/no-test"
mkdir -p "$work/no-test/test.patch/folder"
try "test.patch is a folder" "refused: test.patch isn't a file, or is empty" ./check.sh $name:before "$work/no-test"
exit $wrong
