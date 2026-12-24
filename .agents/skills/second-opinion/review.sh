#!/bin/sh
# The commands of the second opinion. SKILL.md says when to run each. Run them in a checkout of the pull request's branch.
#   review.sh round PR [agy|codex]   start a round: the reviewer reads the PR's whole diff
#   review.sh settle PR ID SEVERITY fix|fixed|noted|dismissed|asked NOTE   record a verdict, or change it
#   review.sh discuss PR      send the round's verdicts to the reviewer, and print each disagreement
#   review.sh settled PR      every verdict
# Exit 3: the reviewer disagrees with a verdict. Exit 4: the pull request got a newer commit during the round.
set -eu

# The reviewer of a round that names none: agy runs Gemini 4 Neon, and codex runs GPT-6.3 Astra, both at high.
default_reviewer=agy

usage() {
	sed -n '2,7s/^# \{0,1\}//p' "$0" >&2
	exit 2
}
die() {
	code=$1
	shift
	printf '%s\n' "$*" >&2
	exit "$code"
}

[ $# -ge 2 ] || usage
command=$1 pr=$2
shift 2
case "$pr" in '' | *[!0-9]*) usage ;; esac

skill=$(CDPATH= cd -- "$(dirname "$0")" && pwd)
root=$(git rev-parse --show-toplevel)
cd "$root"
dir=$root/var/second-opinion/$pr
settled=$dir/settled.tsv
mkdir -p "$dir"
touch "$settled"

pr_head() { gh pr view "$pr" --json headRefOid --jq .headRefOid; }
at_pr_head() { [ "$(git rev-parse HEAD)" = "$(pr_head)" ]; }
clean() { [ -z "$(git status --porcelain)" ]; }

# The number of the latest folder $1-<n>, or 0.
latest() {
	n=0
	while [ -e "$1-$((n + 1))" ]; do n=$((n + 1)); done
	printf '%s' "$n"
}

## The reviewer

# The reviewer reads this checkout, so it must hold the pull request's last commit and nothing else.
ready() {
	case "$reviewer" in agy | codex) ;; *) die 1 "reviewer is $reviewer, which is not agy or codex." ;; esac
	command -v "$reviewer" >/dev/null || die 1 "$reviewer is not installed, so the reviewer cannot run."
	at_pr_head || die 1 "This checkout is not at the pull request's last commit."
	clean || die 1 "This checkout has uncommitted changes."
}

# The count on the last line of the report $1 that is not empty, "FINDINGS: <count>", or nothing if that line is another.
finding_count() {
	awk '/[^[:space:]]/ { last = $0 } END { print last }' "$1" 2>/dev/null |
		sed -n 's/^[[:space:]*_`#>-]*FINDINGS:[[:space:]*_`]*\([0-9][0-9]*\)[[:space:]*_`]*$/\1/p'
}

# One run of the reviewer. Both print the answer on stdout and everything else on stderr.
# Neither may write: Codex runs in its read-only sandbox, and agy is denied the tools that write files or run commands.
# agy ignores a rule it does not know, without a word, so ask also checks that the checkout did not change.
run_reviewer() {
	case "$reviewer" in
	agy) agy --model gemini-4-neon-high --settings '{"permissions":{"deny":["write_file(*)","command(*)"]}}' -p "$(cat "$out/prompt.md")" </dev/null ;;
	codex) codex exec --model gpt-6.3-astra -c 'model_reasoning_effort="high"' --sandbox read-only --ephemeral - <"$out/prompt.md" ;;
	esac >"$out/$reviewer.md" 2>"$out/$reviewer.log" &&
		[ -s "$out/$reviewer.md" ] && { [ "$command" = discuss ] || [ -n "$(finding_count "$out/$reviewer.md")" ]; }
}

newer="The pull request got a newer commit than the one the reviewer read. Pull, and start a new round."

# The reviewer on the prompt $1, with its files in $out. It gets two tries.
ask() {
	{
		cat "$skill/$1"
		printf '\nThe folder of this round is `%s`. The severity scale is in `%s/review.md`.\n' "${round#"$root"/}" "$skill"
	} >"$out/prompt.md"
	dropped=0
	if run_reviewer || run_reviewer; then
		printf 'ok      %s: %s\n' "$reviewer" "${out#"$root"/}/$reviewer.md"
	else
		dropped=1
		printf 'DROPPED %s: no usable report. The end of %s:\n' "$reviewer" "${out#"$root"/}/$reviewer.log"
		tail -n 5 "$out/$reviewer.log"
	fi
	clean || die 1 "The checkout changed while the reviewer ran. Look at git status before you go on."
	at_pr_head || die 4 "$newer"
	return "$dropped"
}

start_round() {
	[ $# -le 1 ] || usage
	reviewer=${1:-$default_reviewer}
	ready
	base=$(gh pr view "$pr" --json baseRefName --jq .baseRefName)
	git fetch -q origin "+refs/heads/$base:refs/remotes/origin/$base"

	# The reviewer skips what is settled. Of the last round, that is what was fixed, what the user decides,
	# and what the reviewer agreed to leave. The rest is dropped, so that it can come back.
	n=$(latest "$dir/round")
	if [ "$n" -gt 0 ]; then
		new=$(mktemp)
		touch "$dir/round-$n/agreed"
		awk -F '\t' -v round="-$n-" '
			FILENAME == ARGV[1] { agreed[$0]; next }
			!index($1, round) || $3 == "fixed" || $3 == "asked" || ($3 != "fix" && $0 in agreed)' \
			"$dir/round-$n/agreed" "$settled" >"$new"
		mv "$new" "$settled"
	fi

	round=$dir/round-$((n + 1))
	out=$round
	mkdir "$out"
	git rev-parse HEAD >"$out/commit"
	echo "$reviewer" >"$out/reviewer"
	git diff "origin/$base...HEAD" >"$out/diff.patch"
	[ -s "$out/diff.patch" ] || die 1 "The pull request has no diff to review."
	gh pr view "$pr" --json title,body --jq '"# " + .title + "\n\n" + .body' >"$out/pull-request.md"
	cp "$settled" "$out/settled.tsv"
	ask review.md
}

# The ids of round $n's findings, from the count that ends the report. Fails when the report does not end with one.
finding_ids() {
	count=$(finding_count "$round/$reviewer.md")
	[ -n "$count" ] || return 1
	i=0
	while [ "$i" -lt "$count" ]; do
		i=$((i + 1))
		echo "$reviewer-$n-$i"
	done
}

discuss() {
	n=$(latest "$dir/round")
	[ "$n" -gt 0 ] || die 1 "There is no round to discuss. Start one."
	round=$dir/round-$n
	reviewer=$(cat "$round/reviewer")
	[ "$(cat "$round/commit")" = "$(pr_head)" ] || die 4 "$newer"
	ready
	ids=$(finding_ids) || die 1 "The $reviewer report of round $n does not end with its count of findings. Start a new round."
	for id in $ids; do
		cut -f1 "$settled" | grep -qx "$id" || die 1 "$id has no verdict. Settle every finding of round $n first."
	done
	if [ -z "$ids" ]; then
		echo "aligned: round $n has no findings"
		return
	fi
	out=$round/exchange-$(($(latest "$round/exchange") + 1))
	verdicts=$(grep "^$reviewer-$n-" "$settled")
	mkdir "$out"
	printf '%s\n' "$verdicts" >"$out/verdicts.tsv"
	ask discuss.md || die 1 "The reviewer did not answer."

	open=0
	for id in $(printf '%s\n' "$verdicts" | cut -f1); do
		answer=$(tr -d '*`' <"$out/$reviewer.md" | sed -n "s/^[-# ]*\($id: .*[^[:space:]]\)[[:space:]]*$/\1/p" | head -n 1)
		if [ "$answer" = "$id: AGREE" ]; then
			grep "^$id	" "$out/verdicts.tsv" >>"$round/agreed"
			continue
		fi
		open=$((open + 1))
		printf '%s\n' "${answer:-$id: no answer}"
	done
	[ "$open" -eq 0 ] || die 3 "$open not agreed."
	echo "aligned"
}

## Verdicts

settle() {
	[ $# -eq 4 ] || usage
	case "$3" in
	fixed) at_pr_head && clean || die 1 "Push the fix before you record it as fixed." ;;
	fix | noted | dismissed | asked) ;;
	*) usage ;;
	esac
	new=$(mktemp)
	awk -F '\t' -v id="$1" '$1 != id' "$settled" >"$new"
	printf '%s\t%s\t%s\t%s\n' "$1" "$2" "$3" "$(printf '%s' "$4" | tr '\t\n' '  ')" >>"$new"
	mv "$new" "$settled"
}

case "$command" in
round) start_round "$@" ;;
discuss) discuss ;;
settle) settle "$@" ;;
settled) cat "$settled" ;;
*) usage ;;
esac
