#!/bin/sh
# The commands of the second opinion. SKILL.md says when to run each. Run them in a checkout of the pull request's branch.
#   review.sh round PR        start a round: the reviewer reads the PR's whole diff
#   review.sh settle PR ID SEVERITY fix|fixed|noted|dismissed|asked NOTE   record a verdict, or change it
#   review.sh discuss PR      send the round's verdicts to the reviewer, and print each disagreement
#   review.sh coderabbit PR   wait for CodeRabbit's review of the last commit, and ask for it if CodeRabbit skipped it
#   review.sh findings PR     CodeRabbit's findings with no final verdict
#   review.sh settled PR      every verdict
# Exit 3: CodeRabbit's format changed. Exit 4: it did not review the commit. Exit 5: the wait ran out.
# Exit 6: the reviewer disagrees with a verdict. Exit 7: the pull request got a newer commit during the round.
set -eu

usage() {
	sed -n '2,11s/^# \{0,1\}//p' "$0" >&2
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

# The latest numbered folder $1-<n>, or the next one.
latest() {
	n=0
	while [ -e "$1-$((n + 1))" ]; do n=$((n + 1)); done
	printf '%s' "$n"
}

## The reviewer

# The one reviewer: gemini is Gemini 4 Neon, and codex is GPT-6.3 Astra, both at high. To change it, change this line.
reviewer=gemini

# The runner of the installed Open Pstack, which starts another vendor's CLI read-only and writes a receipt.
# Cursor's pstack has the same plugin name and no runner, so the marketplace is part of the key.
pstack_skills() {
	list=${CLAUDE_CONFIG_DIR:-$HOME/.claude}/plugins/installed_plugins.json
	path=$(jq -r '[.plugins["pstack@open-pstack"][]?.installPath] | last // empty' "$list" 2>/dev/null) || path=
	[ -x "$path/skills/poteto-mode/scripts/runner/pstack-runner" ] || die 1 "Open Pstack (pstack@open-pstack) is not installed, so the reviewer cannot run."
	printf '%s/skills/poteto-mode' "$path"
}

# The reviewer reads this checkout, so it must hold the pull request's last commit and nothing else.
ready() {
	poteto=$(pstack_skills)
	at_pr_head || die 1 "This checkout is not at the pull request's last commit."
	clean || die 1 "This checkout has uncommitted changes."
}

# The count on the last line of the report $1 that is not empty, "FINDINGS: <count>", or nothing if that line is another.
finding_count() {
	awk '/[^[:space:]]/ { last = $0 } END { print last }' "$1" 2>/dev/null |
		sed -n 's/^[[:space:]*_`#>-]*FINDINGS:[[:space:]*_`]*\([0-9][0-9]*\)[[:space:]*_`]*$/\1/p'
}

# One read-only run of the reviewer. The runner writes over no file.
run_reviewer() {
	case "$reviewer" in
	gemini) set -- agy gemini-4-neon ;;
	codex) set -- codex gpt-6.3-astra ;;
	*) die 1 "reviewer is $reviewer, which is not gemini or codex." ;;
	esac
	rm -rf "$out/$reviewer".*
	"$poteto/scripts/runner/pstack-runner" --parent claude --provider "$1" --model "$2" --effort high --mode read-only \
		--prompt "$out/prompt.md" --cwd "$root" --output "$out/$reviewer.md" --receipt "$out/$reviewer.json" >"$out/$reviewer.log" 2>&1 &&
		[ "$(jq -r .status "$out/$reviewer.json")" = complete ] && [ -s "$out/$reviewer.md" ] &&
		{ [ "$command" = discuss ] || [ -n "$(finding_count "$out/$reviewer.md")" ]; }
}

newer="The pull request got a newer commit than the one the reviewer read. Pull, and start a new round."

# The reviewer on the prompt $1, with its files in $out. It gets two tries.
ask() {
	{
		printf 'Read %s/worker.md before anything else.\n\n' "$poteto"
		cat "$skill/$1"
		printf '\nThe folder of this round is `%s`. The severity scale is in `%s/review.md`.\n' "${round#"$root"/}" "$skill"
	} >"$out/prompt.md"
	dropped=0
	if run_reviewer || run_reviewer; then
		printf 'ok      %s: %s\n' "$reviewer" "${out#"$root"/}/$reviewer.md"
	else
		dropped=1
		printf 'DROPPED %s: %s\n' "$reviewer" "$(jq -r '"\(.status) \(.error.message // "with no usable report")"' "$out/$reviewer.json" 2>/dev/null || head -n 1 "$out/$reviewer.log")"
	fi
	at_pr_head || die 7 "$newer"
	return "$dropped"
}

start_round() {
	ready
	base=$(gh pr view "$pr" --json baseRefName --jq .baseRefName)
	git fetch -q origin "+refs/heads/$base:refs/remotes/origin/$base"

	round=$dir/round-$(($(latest "$dir/round") + 1))
	out=$round
	mkdir "$out"
	git rev-parse HEAD >"$out/commit"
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
	ready
	n=$(latest "$dir/round")
	round=$dir/round-$n
	[ "$(cat "$round/commit" 2>/dev/null)" = "$(git rev-parse HEAD)" ] || die 7 "$newer"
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
		[ "$answer" != "$id: AGREE" ] || continue
		open=$((open + 1))
		printf '%s\n' "${answer:-$id: no answer}"
	done
	[ "$open" -eq 0 ] || die 6 "$open not agreed."
	echo "aligned"
}

## CodeRabbit

# CodeRabbit's latest check run on commit $1: id, status, conclusion, and result, with tabs between.
check_run() {
	gh api "repos/{owner}/{repo}/commits/$1/check-runs?check_name=CodeRabbit" --jq '
		.check_runs | max_by(.id) // empty
		| [.id, .status, .conclusion // "none", (.output.summary // .output.title // "" | split("\n")[0])] | @tsv'
}

# Wait for a finished run other than $1, and leave it in $run. A push during the wait moves it to the new commit.
wait_for_run() {
	end=$(($(date +%s) + ${WAIT_MINUTES:-40} * 60))
	while [ "$(date +%s)" -lt "$end" ]; do
		if sha=$(pr_head) && run=$(check_run "$sha") && [ "$(printf '%s' "$run" | cut -f2)" = completed ] &&
			[ "$(printf '%s' "$run" | cut -f1)" != "$1" ]; then
			return
		fi
		sleep 30
	done
	die 5 "CodeRabbit did not finish in ${WAIT_MINUTES:-40} minutes. Read its last comment on the pull request."
}
# A review that failed passes its check too, unless CodeRabbit is set to fail it, so the result decides.
reviewed() { case "$(printf '%s' "$run" | cut -f4)" in 'Result: Success'*) ;; *) return 1 ;; esac; }

coderabbit() {
	wait_for_run none
	if [ "$(printf '%s' "$run" | cut -f3)" = skipped ]; then
		# The commit asked for, and the run that skipped it. Written first, so a stopped wait never asks twice.
		if [ "$(cut -f1 "$dir/requested" 2>/dev/null)" != "$sha" ]; then
			printf '%s\t%s\n' "$sha" "$(printf '%s' "$run" | cut -f1)" >"$dir/requested"
			gh pr comment "$pr" --body '@coderabbitai review' || { rm "$dir/requested" && die 1 "GitHub did not take the request."; }
		fi
		wait_for_run "$(cut -f2 "$dir/requested")"
	fi
	result="$(printf '%s' "$sha" | cut -c1-7) $(printf '%s' "$run" | cut -f4)"
	reviewed || die 4 "not reviewed: $result"
	printf 'reviewed: %s\n' "$result"
}

findings() {
	run=$(check_run "$(pr_head)")
	reviewed || die 4 "CodeRabbit has not reviewed the last commit. Run: review.sh coderabbit $pr"
	tmp=$(mktemp -d)
	trap 'rm -rf "$tmp"' EXIT
	gh api "repos/{owner}/{repo}/pulls/$pr/reviews" --paginate >"$tmp/reviews"
	# shellcheck disable=SC2016
	gh api graphql --paginate -F owner='{owner}' -F repo='{repo}' -F pr="$pr" -f query='
		query($owner: String!, $repo: String!, $pr: Int!, $endCursor: String) {
			repository(owner: $owner, name: $repo) { pullRequest(number: $pr) {
				reviewThreads(first: 100, after: $endCursor) {
					pageInfo { hasNextPage endCursor }
					nodes { isResolved path line originalLine
						comments(first: 1) { nodes { databaseId body author { login } originalCommit { oid } } } } } } } }' >"$tmp/threads"
	awk -F '\t' '$3 != "fix" { print $1 }' "$settled" >"$tmp/done"
	jq -nr --slurpfile reviews "$tmp/reviews" --slurpfile threads "$tmp/threads" --rawfile done "$tmp/done" \
		-f "$skill/findings.jq" >"$tmp/out" || die 3 "CodeRabbit's format changed. Read its reviews on the pull request by hand, and fix findings.jq."
	cat "$tmp/out"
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
round) start_round ;;
discuss) discuss ;;
coderabbit) coderabbit ;;
findings) findings ;;
settle) settle "$@" ;;
settled) cat "$settled" ;;
*) usage ;;
esac
