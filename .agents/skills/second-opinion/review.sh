#!/bin/sh
# The commands of the second opinion. SKILL.md says when to run each. Run them in a checkout of the pull request's branch.
#   review.sh round PR [agy|codex]   start a round: the reviewer reads the PR's whole diff
#   review.sh settle PR ID critical|major|minor fix|fixed|noted|dismissed|asked REASON [private|public]   record a verdict, or change it
#   review.sh discuss PR   send every verdict without an answer to the reviewer, and print each disagreement
#   review.sh finish PR    print what goes in the comment, what goes in ISSUE.md, and what only the user may see
#   review.sh settled PR   every verdict
# Exit 3: the reviewer disagrees with a verdict. Exit 4: the pull request got a newer commit during the round.
# Exit 5: a finding has no verdict, or a fix is still open.
set -eu

# The reviewer of a first round that names none: agy runs Gemini 4 Neon, and codex runs GPT-6.3 Astra, both at high.
default_reviewer=agy

usage() {
	sed -n '2,9s/^# \{0,1\}//p' "$0" >&2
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
settled=$dir/settled.tsv   # the record, which loses no row: id, severity, verdict, reason, and private or public
answers=$dir/answers.tsv   # each answer of a reviewer: the first four columns of the row it answered, the round, and AGREE or DISAGREE
findings=$dir/findings.tsv # every finding of every round: id, and heading
mkdir -p "$dir"
touch "$settled" "$answers"

read_head() { head=$(gh pr view "$pr" --json headRefOid --jq .headRefOid) && [ -n "$head" ] || die 1 "gh could not read pull request $pr."; }
at_pr_head() {
	read_head
	[ "$(git rev-parse HEAD)" = "$head" ]
}
clean() { [ -z "$(git status --porcelain)" ]; }

# The number of the latest folder $1-<n>, or 0.
latest() {
	n=0
	while [ -e "$1-$((n + 1))" ]; do n=$((n + 1)); done
	printf '%s' "$n"
}

## The reports

# The count on the last line of the report $1 that is not empty, "FINDINGS: <count>". It marks the end of a whole report.
finding_count() {
	awk '/[^[:space:]]/ { last = $0 } END { print last }' "$1" 2>/dev/null |
		sed -n 's/^[[:space:]*_`#>-]*FINDINGS:[[:space:]*_`]*\([0-9][0-9]*\)[[:space:]*_`]*$/\1/p'
}

# The headings of the report $1 that name a finding, such as "### 2. minor: <the defect>".
headings() {
	tr '\t' ' ' <"$1" | awk 'tolower($0) ~ /^#+[ *_`]*([0-9]+[.):]?[ *_`]*)?(critical|major|minor)[ *_`]*:/ { sub(/^#+ */, ""); print }'
}

# Whether the report $1 is whole, and its findings can be read.
usable() {
	count=$(finding_count "$1")
	[ -n "$count" ] && { [ "$count" -eq 0 ] || [ -n "$(headings "$1")" ]; }
}

# Write $findings. An id is the reviewer, the round, and the place of the heading in the report, whatever the count says.
read_findings() {
	i=1
	while [ -e "$dir/round-$i" ]; do
		who=$(cat "$dir/round-$i/reviewer")
		if usable "$dir/round-$i/$who.md"; then
			headings "$dir/round-$i/$who.md" | awk -v id="$who-$i-" '{ print id NR "\t" $0 }'
		fi
		i=$((i + 1))
	done >"$findings"
}

need_verdicts() {
	read_findings
	missing=$(awk -F '\t' 'FILENAME == ARGV[1] { has[$1]; next } !($1 in has)' "$settled" "$findings")
	[ -z "$missing" ] || die 5 "No verdict yet:
$missing"
}

## The record

# The record, with four more columns: its state, the round of the reviewer's last answer, and the finding.
# The state is agreed or disputed, or "not discussed" when the reviewer has not answered the row as it stands.
# A fixed row keeps the answer to its fix. An asked row is the user's to decide, so a disagreement stays with it.
table() {
	read_findings
	awk -F '\t' -v OFS='\t' '
		FILENAME == ARGV[1] { finding[$1] = $2; next }
		FILENAME == ARGV[2] { row[$1] = $2 FS $3 FS $4; verdict[$1] = $3; round[$1] = $5; said[$1] = $6; next }
		{
			same = row[$1] == $2 FS $3 FS $4 || ($3 == "fixed" && verdict[$1] == "fix")
			state = "not discussed"
			if (said[$1] == "AGREE" && same) state = "agreed"
			if (said[$1] == "DISAGREE" && (same || $3 == "asked")) state = "disputed"
			print $1, $2, $3, $4, $5, state, round[$1] + 0, finding[$1]
		}' "$findings" "$answers" "$settled"
}

# The rows of the table that match the awk condition $1, as the reviewer sees them: id, severity, verdict, reason, finding.
rows() { table | awk -F '\t' -v OFS='\t' -v n="${n:-0}" "$1"' { print $1, $2, $3, $4, $8 }'; }

settle() {
	[ $# -eq 4 ] || [ $# -eq 5 ] || usage
	case "$2" in critical | major | minor) ;; *) usage ;; esac
	case "$3" in
	fixed) at_pr_head && clean || die 1 "Push the fix before you record it as fixed." ;;
	fix | noted | dismissed | asked) ;;
	*) usage ;;
	esac
	read_findings
	cut -f1 "$findings" | grep -qx -- "$1" || die 1 "There is no finding $1."

	# A critical finding is private, and a private one stays private, until the caller says public.
	seen=public
	if [ "$2" = critical ] || [ "$(awk -F '\t' -v id="$1" '$1 == id { print $5 }' "$settled")" = private ]; then seen=private; fi
	case "${5:-$seen}" in private | public) seen=${5:-$seen} ;; *) usage ;; esac

	new=$(mktemp)
	awk -F '\t' -v id="$1" '$1 != id' "$settled" >"$new"
	printf '%s\t%s\t%s\t%s\t%s\n' "$1" "$2" "$3" "$(printf '%s' "$4" | tr '\t\n' '  ')" "$seen" >>"$new"
	mv "$new" "$settled"
}

## The reviewer

# The reviewer reads this checkout, so it must hold the pull request's last commit and nothing else.
ready() {
	case "$reviewer" in agy | codex) ;; *) die 1 "reviewer is $reviewer, which is not agy or codex." ;; esac
	command -v "$reviewer" >/dev/null || die 1 "$reviewer is not installed, so the reviewer cannot run."
	at_pr_head || die 1 "This checkout is not at the pull request's last commit."
	clean || die 1 "This checkout has uncommitted changes."
}

# One run of the reviewer. Both print the answer on stdout and everything else on stderr.
# Neither may write: Codex runs in its read-only sandbox, and agy is denied the tools that write files or run commands.
# agy ignores a rule it does not know, without a word, so ask also checks that nothing changed.
run_reviewer() {
	case "$reviewer" in
	agy) agy --model gemini-4-neon-high --settings '{"permissions":{"deny":["write_file(*)","command(*)"]}}' -p "$(cat "$out/prompt.md")" </dev/null ;;
	codex) codex exec --model gpt-6.3-astra -c 'model_reasoning_effort="high"' --sandbox read-only --ephemeral - <"$out/prompt.md" ;;
	esac >"$out/$reviewer.md" 2>"$out/$reviewer.log" || return 1
	if [ "$command" = discuss ]; then
		tr -d '*`' <"$out/$reviewer.md" | grep -Eq '^[-# ]*[a-z]+-[0-9]+-[0-9]+: (DIS)?AGREE'
	else
		usable "$out/$reviewer.md"
	fi
}

# A checksum of every file of this pull request's folder but the two that the run writes. Git ignores that folder.
sums() { find "$dir" -type f ! -path "$out/$reviewer.*" -exec cksum {} + | sort; }

newer="The pull request got a newer commit than the one the reviewer read. Pull, and start a new round."

# The reviewer on the prompt $1, with its files in $out, and $2 as the last line. It gets two tries.
ask() {
	{
		cat "$skill/$1"
		printf '\nThe folder of this round is `%s`. The severity scale is in `%s/review.md`.\n%s\n' "${round#"$root"/}" "$skill" "$2"
	} >"$out/prompt.md"
	before=$(sums)
	dropped=0
	if run_reviewer || run_reviewer; then
		printf 'ok      %s: %s\n' "$reviewer" "${out#"$root"/}/$reviewer.md"
	else
		dropped=1
		printf 'DROPPED %s: no usable report. The end of %s:\n' "$reviewer" "${out#"$root"/}/$reviewer.log"
		tail -n 5 "$out/$reviewer.log"
	fi
	[ "$(sums)" = "$before" ] || die 1 "A file in ${dir#"$root"/} changed while the reviewer ran, so do not trust the verdicts there."
	clean || die 1 "The checkout changed while the reviewer ran. Look at git status before you go on."
	at_pr_head || die 4 "$newer"
	return "$dropped"
}

start_round() {
	[ $# -le 1 ] || usage
	n=$(latest "$dir/round")
	[ "$n" -eq 0 ] || default_reviewer=$(cat "$dir/round-$n/reviewer")
	reviewer=${1:-$default_reviewer}
	ready
	base=$(gh pr view "$pr" --json baseRefName --jq .baseRefName)
	git fetch -q origin "+refs/heads/$base:refs/remotes/origin/$base"

	round=$dir/round-$((n + 1))
	out=$round
	mkdir "$out"
	git rev-parse HEAD >"$out/commit"
	echo "$reviewer" >"$out/reviewer"
	git diff "origin/$base...HEAD" >"$out/diff.patch"
	[ -s "$out/diff.patch" ] || die 1 "The pull request has no diff to review."
	gh pr view "$pr" --json title,body --jq '"# " + .title + "\n\n" + .body' >"$out/pull-request.md"
	# The reviewer skips what is in its copy, so the copy holds only what was fixed, or answered and not still to fix.
	rows '$3 == "fixed" || ($6 == "agreed" && $3 != "fix") || ($6 == "disputed" && $3 == "asked")' >"$out/settled.tsv"
	open=$(rows '$3 == "fix"' | cut -f1,5)
	[ -z "$open" ] || printf 'Still to fix from an earlier round:\n%s\n' "$open"

	ask review.md "" || exit 1
	headings "$out/$reviewer.md" | awk -v id="$reviewer-$((n + 1))-" '{ print id NR "\t" $0 }'
	count=$(finding_count "$out/$reviewer.md")
	found=$(headings "$out/$reviewer.md" | wc -l | tr -d ' ')
	[ "$count" -eq "$found" ] || echo "The report says $count findings, and $found have a heading. Look in it for one without."
}

discuss() {
	n=$(latest "$dir/round")
	[ "$n" -gt 0 ] || die 1 "There is no round to discuss. Start one."
	round=$dir/round-$n
	reviewer=$(cat "$round/reviewer")
	read_head
	[ "$(cat "$round/commit")" = "$head" ] || die 4 "$newer"
	ready
	usable "$round/$reviewer.md" || die 1 "Round $n has no usable report. Start a new round."
	need_verdicts
	# Every row without an agreement, of any round. An asked row that was disputed in an earlier round is the user's now.
	verdicts=$(rows '$3 != "fixed" && $6 != "agreed" && !($3 == "asked" && $6 == "disputed" && $7 < n)')
	if [ -z "$verdicts" ]; then
		echo "aligned: nothing to discuss"
		return
	fi
	out=$round/exchange-$(($(latest "$round/exchange") + 1))
	mkdir "$out"
	printf '%s\n' "$verdicts" >"$out/verdicts.tsv"
	ask discuss.md "The verdicts to answer are in \`${out#"$root"/}/verdicts.tsv\`." || die 1 "The reviewer did not answer."

	open=0
	for id in $(printf '%s\n' "$verdicts" | cut -f1); do
		answer=$(tr -d '*`' <"$out/$reviewer.md" | sed -n "s/^[-# ]*\($id: .*[^[:space:]]\)[[:space:]]*$/\1/p" | head -n 1)
		case "$answer" in
		"$id: AGREE" | "$id: AGREE.") said=AGREE ;;
		"$id: DISAGREE"*) said=DISAGREE ;;
		*) said= ;;
		esac
		if [ -n "$said" ]; then
			printf '%s\n' "$verdicts" | awk -F '\t' -v OFS='\t' -v id="$id" -v n="$n" -v said="$said" '$1 == id { print $1, $2, $3, $4, n, said }' >>"$answers"
		fi
		[ "$said" != AGREE ] || continue
		open=$((open + 1))
		printf '%s\n' "${answer:-$id: no answer}"
	done
	[ "$open" -eq 0 ] || die 3 "$open not agreed."
	echo "aligned"
}

# What goes where, one row each: severity, verdict, state, finding, and reason. Only the user's rows have ids and
# numbers, because a gap in them would show that something was left out.
finish() {
	need_verdicts
	open=$(rows '$3 == "fix"' | cut -f1,5)
	[ -z "$open" ] || die 5 "Still to fix:
$open"
	show() {
		printf '%s\n' "$1"
		table | awk -F '\t' -v OFS='\t' "$2"' {
			if ($5 == "public") sub(/^[ *_`]*[0-9]+[.):]?[ *_`]*/, "", $8)
			print "  " ($5 == "public" ? "" : $1 OFS) $2, $3, $6, $8, $4
			any = 1
		} END { if (!any) print "  none" }'
	}
	show "For the comment on the pull request:" '$5 == "public"'
	show "For ISSUE.md:" '$5 == "public" && $3 == "noted"'
	show "For the user only, and nowhere public, not even that there is one:" '$5 == "private"'
}

case "$command" in
round) start_round "$@" ;;
settle) settle "$@" ;;
discuss) discuss ;;
finish) finish ;;
settled) cat "$settled" ;;
*) usage ;;
esac
