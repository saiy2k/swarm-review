#!/bin/sh
# Tests of review.sh, in throwaway clones, with stand-ins for gh, agy, and codex. Run: sh test.sh
set -u
skill=$(CDPATH= cd -- "$(dirname "$0")" && pwd)
failed=0

# A clone with an open pull request, 2. The stand-in reviewer answers with $T/reply.
setup() {
	T=$(mktemp -d)
	export T
	mkdir -p "$T/bin" "$T/w/skill"
	cp "$skill"/*.sh "$skill"/*.md "$T/w/skill"
	cat >"$T/bin/gh" <<'E'
#!/bin/sh
case "$*" in
*headRefOid*) cat "$T/head" ;;
*baseRefName*) echo main ;;
*) echo '# Title' ;;
esac
E
	cat >"$T/bin/agy" <<'E'
#!/bin/sh
printf '%s ' "${0##*/}" "$@" | tr '\n' ' ' >>"$T/calls"
echo >>"$T/calls"
[ ! -e "$T/act" ] || . "$T/act"
cat "$T/reply"
E
	chmod +x "$T/bin/gh" "$T/bin/agy"
	cp "$T/bin/agy" "$T/bin/codex"
	cd "$T/w" || exit 1
	{
		git init -q --bare "$T/origin" && git init -q . && git checkout -qb main && git remote add origin "$T/origin"
		git config user.email test@example.invalid && git config user.name test
		echo /var/ >.gitignore && git add -A && git commit -qm base && git push -q origin main
		git checkout -qb feature && echo change >file && git add -A && git commit -qm change && git push -q origin feature
	} >/dev/null 2>&1
	git rev-parse HEAD >"$T/head"
	record=var/second-opinion/2/settled.tsv
}
teardown() {
	cd / && rm -rf "$T"
}

# Run review.sh with the command $1 on pull request 2, and leave its output in $output and its exit code in $code.
r() {
	name=$1
	shift
	output=$(PATH="$T/bin:$PATH" sh skill/review.sh "$name" 2 "$@" 2>&1)
	code=$?
}
reply() { printf '%b' "$1" >"$T/reply"; }
round() { # the reply, and the reviewer
	reply "$1"
	shift
	r round "$@"
}
discuss() {
	reply "$1"
	r discuss
}
calls() { wc -l <"$T/calls" | tr -d ' '; }
ids() { cut -f1 "$1" 2>/dev/null | sort | tr '\n' ' '; }
sent() { cat "$(ls -d var/second-opinion/2/round-"$1"/exchange-* | tail -n 1)/verdicts.tsv"; }

is() { # what, expected, actual
	if [ "$2" = "$3" ]; then
		printf 'ok      %s\n' "$1"
	else
		printf 'FAILED  %s\n        expected: %s\n        got:      %s\n' "$1" "$2" "$3"
		failed=1
	fi
}
has() { # what, text, in
	case "$3" in *"$2"*) is "$1" yes yes ;; *) is "$1" "$2" "$3" ;; esac
}
lacks() {
	case "$3" in *"$2"*) is "$1" "no $2" "$3" ;; *) is "$1" yes yes ;; esac
}

one='### 1. major: one\nFINDINGS: 1\n'
two='### 1. major: one\n### 2. minor: two\nFINDINGS: 2\n'
none='FINDINGS: 0\n'

echo "# The record keeps every row"
setup
round "$one"
r settle agy-1-1 major fix "reproduced"
round 'junk\n'
is "an undiscussed fix, after a round that fails" "agy-1-1 " "$(ids $record)"
teardown

setup
round "$one"
r settle agy-1-1 major fix "reproduced"
discuss 'agy-1-1: AGREE\n'
is "an agreed fix is aligned" 0 "$code"
round "$none"
is "an agreed fix that was never fixed" "agy-1-1 " "$(ids $record)"
has "a new round prints the open fix" "agy-1-1" "$output"
teardown

setup
round "$one"
r settle agy-1-1 major fix "reproduced"
echo 'echo 0000 >"$T/head"' >"$T/act"
discuss 'agy-1-1: AGREE\n'
is "a push during discuss exits 4" 4 "$code"
rm "$T/act"
git rev-parse HEAD >"$T/head"
round "$none"
is "a verdict from a round cut short" "agy-1-1 " "$(ids $record)"
teardown

echo "# The reviewer's copy holds only what was fixed or answered"
setup
round '### 1. major: a\n### 2. minor: b\n### 3. minor: c\n### 4. major: d\n### 5. major: e\n### 6. minor: f\n### 7. major: g\nFINDINGS: 7\n'
r settle agy-1-1 major fix "agreed, then fixed"
r settle agy-1-2 minor noted "agreed"
r settle agy-1-3 minor dismissed "agreed, then changed"
r settle agy-1-4 major asked "disputed"
r settle agy-1-5 major fix "agreed, still open"
r settle agy-1-6 minor noted "disputed"
r settle agy-1-7 major asked "no answer"
discuss 'agy-1-1: AGREE\nagy-1-2: AGREE\nagy-1-3: AGREE\nagy-1-4: DISAGREE fix, line 3\nagy-1-5: AGREE\nagy-1-6: DISAGREE fix, line 4\n'
is "a disagreement exits 3" 3 "$code"
has "a missing answer is printed" "agy-1-7: no answer" "$output"
r settle agy-1-1 major fixed "abc"
r settle agy-1-3 minor dismissed "another reason"
round "$none"
is "fixed, agreed, and disputed asked rows only" "agy-1-1 agy-1-2 agy-1-4 " "$(ids var/second-opinion/2/round-2/settled.tsv)"
has "a row says what the finding was" "minor: b" "$(cat var/second-opinion/2/round-2/settled.tsv)"

echo "# A row without an answer goes into the next discuss"
discuss 'agy-1-3: AGREE\nagy-1-6: AGREE\nagy-1-7: AGREE\n'
is "old rows are sent, though the round found nothing" "agy-1-3 agy-1-6 agy-1-7 " "$(sent 2 | cut -f1 | sort | tr '\n' ' ')"
is "their answers count" 0 "$code"
round "$none"
is "then they reach the copy" "agy-1-1 agy-1-2 agy-1-3 agy-1-4 agy-1-6 agy-1-7 " "$(ids var/second-opinion/2/round-3/settled.tsv)"
teardown

echo "# Finish stops while something is open"
setup
round "$two"
r settle agy-1-1 major fix "reproduced"
r finish
is "a finding without a verdict" 5 "$code"
has "it is named" "agy-1-2" "$output"
r settle agy-1-2 minor noted "small"
r finish
is "an open fix" 5 "$code"
has "it is named" "agy-1-1" "$output"
r settle agy-1-1 major fixed "abc"
r finish
is "nothing open" 0 "$code"
has "a row the reviewer never answered says so" "not discussed" "$output"
teardown

setup
round "$one"
r settle agy-1-1 major fix "reproduced"
: >"$T/calls"
discuss 'Sorry, something went wrong.\n'
is "a useless answer gets a second try" 2 "$(calls)"
has "and then drops the reviewer" DROPPED "$output"
r settle agy-1-1 major fixed "abc"
r finish
is "the fix still lands" 0 "$code"
has "and is marked" "not discussed" "$output"
teardown

echo "# A private finding stays out of everything public"
setup
round '### 1. critical: key leak\n### 2. minor: live bug elsewhere\n### 3. minor: typo\nFINDINGS: 3\n'
r settle agy-1-1 critical asked "the user decides"
r settle agy-1-2 minor noted "in another project" private
r settle agy-1-2 minor noted "in another project, reworded"
r settle agy-1-3 minor noted "small"
r finish
public=${output%%"For the user only"*}
private=${output#*"For the user only"}
lacks "a critical one is private by default" "key leak" "$public"
lacks "no id shows a gap" "agy-1" "$public"
lacks "and no number does" "3. minor" "$public"
lacks "a private one stays private when its verdict changes" "live bug" "$public"
has "the public one is there" "typo" "$public"
has "the user sees the critical one" "key leak" "$private"
has "the user sees the private one" "live bug" "$private"
r settle agy-1-2 minor noted "in another project" public
r finish
has "public has to be said" "live bug" "${output%%"For the user only"*}"
teardown

echo "# Findings are read from the headings"
setup
round '### 1. major: a\n### 2. major: b\n### **3. Minor:** c\n### minor: d\nFINDINGS: 3\n'
is "a wrong count is not a failed run" "0 1" "$code $(calls)"
has "the last finding has an id" "agy-1-4" "$output"
has "the wrong count is printed" "says 3" "$output"
r settle agy-1-9 minor noted "typo"
is "a verdict needs a finding" 1 "$code"
r discuss
is "every finding needs a verdict" 5 "$code"
round '### major: a\n'
has "a report without its end is not used" DROPPED "$output"
teardown

echo "# Stops"
setup
round "$one"
r settle agy-1-1 major fix "reproduced"
rm "$T/head"
discuss 'agy-1-1: AGREE\n'
is "gh failing is not a newer commit" 1 "$code"
git rev-parse HEAD >"$T/head"
echo 'printf "agy-1-1\tminor\tdismissed\tforged\tpublic\n" >var/second-opinion/2/settled.tsv' >"$T/act"
discuss 'agy-1-1: AGREE\n'
is "a reviewer that changes the record" 1 "$code"
has "says so" "changed" "$output"
teardown

setup
echo 'echo edit >file' >"$T/act"
round "$none"
is "a reviewer that changes the checkout" 1 "$code"
teardown

echo "# One reviewer"
setup
round "$none"
has "agy by default, denied writes and commands" 'agy --model gemini-4-neon-high --settings {"permissions":{"deny":["write_file(*)","command(*)"]}}' "$(cat "$T/calls")"
round "$none" codex
has "codex when named, read-only" "--sandbox read-only" "$(tail -n 1 "$T/calls")"
round "$none"
has "then codex without a name" "codex exec" "$(tail -n 1 "$T/calls")"
round "$none" agy
has "agy when named again" "agy --model" "$(tail -n 1 "$T/calls")"
round "$none" claude
is "no other" 1 "$code"
teardown

[ "$failed" -eq 0 ] && echo "all passed"
exit "$failed"
