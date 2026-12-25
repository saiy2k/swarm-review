#!/bin/bash
# Check that a finding has the right form, then reproduce it.
#   check.sh IMAGE FINDING
# IMAGE is the project, as reproduce.sh wants it. FINDING is a folder with test.patch, which adds the test, and finding.json:
#   commit   the full hash of the commit it is about, which IMAGE must have checked out
#   file     where the bug is, from the project's top folder
#   line     the line number in that file
#   code     text from that line, to show that the number is right
#   problem  what goes wrong, for a person to read
#   command  runs the test
#   failure  text that the test prints when it fails because of the bug
# The last line is the answer: "refused: " and the reason, or what reproduce.sh says.
set -euo pipefail

if [ $# -ne 2 ]; then
	sed -n '2,12s/^# *//p' "$0" >&2
	exit 2
fi
image=$1 finding=$2

refuse() {
	printf 'refused: %s\n' "${*//[[:cntrl:]]/ }" >&2
	exit 2
}
git_in_image() { docker run --rm --pull never --network none --entrypoint git "$image" "$@"; }

jq -es 'length == 1 and (.[0] | type == "object")' "$finding/finding.json" >/dev/null 2>&1 || refuse "finding.json is missing, or isn't one JSON object"
for field in commit file code problem command failure; do
	value=$(jq -er ".$field | strings | select(test(\"[^\\\\s\\\\x00]\"))" "$finding/finding.json") || refuse "$field is missing, or isn't text"
	declare "$field=$value"
done
line=$(jq -er '.line | numbers | select(. >= 1 and . == floor and . < 1e9) | floor' "$finding/finding.json") || refuse "line is missing, or isn't a line number"
[ -f "$finding/test.patch" ] && [ -s "$finding/test.patch" ] || refuse "test.patch isn't a file, or is empty"

head=$(git_in_image rev-parse HEAD) || exit 2
[ "$head" = "$commit" ] || refuse "commit isn't the one in the image"
source=$(git_in_image cat-file blob "HEAD:$file" 2>/dev/null) || refuse "there is no file $file"
[[ $(sed -n "${line}p" <<<"$source") == *"$code"* ]] || refuse "line $line of $file doesn't say: $code"

exec "$(dirname "$0")/reproduce.sh" "$image" "$finding/test.patch" "$command" "$failure"
