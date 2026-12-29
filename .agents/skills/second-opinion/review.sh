#!/bin/sh
# Ask models about a pull request, all at once and read-only, and print the paths of their answers. Run it in a checkout of the branch.
#   review.sh find PR [REVIEWER...]   look for defects in the whole diff
#   review.sh discuss PR              answer the open verdicts, each by the reviewer that made the finding
#   review.sh check PR                say whether the last commit was reviewed
set -eu
defaults="gemini fable gpt"

# One line for each reviewer, which gets $prompt and prints its answer. Its own settings must make it read-only.
# Codex's sandbox covers only the shell, and a rule that the user saved can let a command out of it. So gpt runs without those rules, and without the user's own MCP servers, connected apps and web search.
ask() {
	case "$1" in
	gemini) agy --model gemini-4-neon-high --settings '{"permissions":{"deny":["write_file(*)","command(*)"]}}' -p "$prompt" </dev/null ;;
	fable) from_claude fable-reviewer ;;
	gpt) printf '%s\n' "$prompt" | codex exec --model gpt-6.3-astra --effort high --sandbox read-only --ignore-user-config --ignore-rules --disable apps --web-search disabled --ephemeral - ;;
	esac
}

# A script can't start a subagent, so say what to start, and wait for Claude to send the answer through a pipe.
# Claude picks WORD once it has the answer, so that no answer can end the command early and have the shell run the rest.
from_claude() {
	[ -p "$held/$1" ] || mkfifo "$held/$1"
	printf '%s\n' "Start the $1 subagent on $skill/$mode.md, in the checkout $PWD, with the folder $dir, and give it these rows, its own earlier findings, word for word:
${rows:-(none)}
Then send its answer with: cat >'$held/$1' <<'WORD', where WORD is one that is not in the answer." >&3
	cat "$held/$1"
}

# Ask at most twice, and keep only a whole answer.
ask_twice() {
	rows=$(printf '%s\n' "$verdicts" | grep "^| [0-9]*-$1\\.") || true
	prompt="$(cat "$skill/$mode.md")

The folder is \`$dir\`. Your own earlier findings:

${rows:-(none)}"
	for try in 1 2; do
		if answer=$(ask "$1") && [ "$(printf '%s\n' "$answer" | tail -n 1)" = END-OF-REVIEW ]; then
			printf '%s\n' "$answer" >"$held/$1.md"
			return
		fi
		echo "$1 failed, try $try of 2." >&3
	done
}

die() {
	echo "$*" >&2
	exit 1
}
case "$# ${1:-} ${2:-}" in [2-9]" find "[0-9]* | "2 discuss "[0-9]* | "2 check "[0-9]*) ;; *) die "$(sed -n '2,5s/^# *//p' "$0")" ;; esac
skill=$(CDPATH= cd -- "$(dirname "$0")" && pwd)
cd "$(git rev-parse --show-toplevel)"
mode=$1
pr=$2
shift 2

# The reviewers get $dir. Only Claude reads $answers and $private, which are locked while they run.
dir=var/second-opinion/$pr
answers=$dir/answers
private=$dir/private.md
mkdir -p "$answers"
touch "$private"
chmod u+rwX "$answers" "$private"
touch "$answers/verdicts.md"

if [ "$mode" = check ]; then
	last=$(gh pr view "$pr" --json headRefOid --jq .headRefOid)
	newest=$(ls -t "$answers"/find-* 2>/dev/null | head -n 1)
	[ -n "$newest" ] || die "No commit was reviewed. The last one is $last."
	reviewed=$(sed -n '1s/^Reviewed commit //p' "$newest")
	[ "$reviewed" = "$last" ] || die "The last commit, $last, was not reviewed. The last reviewed one is $reviewed."
	echo "The last commit, $last, was reviewed."
	exit
fi

verdicts=$(cat "$answers/verdicts.md" "$private")
if [ "$mode" = discuss ]; then
	reviewers=$(printf '%s\n' "$verdicts" | awk -F ' *[|] *' '$5 == "open" { split($2, id, /[-.]/); print id[2] }' | sort -u)
	[ -n "$reviewers" ] || die "No verdict is open."
else
	reviewers=${*:-$defaults}
fi
for name in $reviewers; do
	grep -q "^	$name) " "$skill/review.sh" || die "There is no reviewer called $name."
done

# What must not change while the reviewers run: the pull request's last commit, the checkout, and the verdicts.
state() {
	gh pr view "$pr" --json headRefOid --jq .headRefOid || die "gh failed."
	git rev-parse HEAD
	git status --porcelain
	cksum "$answers/verdicts.md" "$private"
}
before=$(state)
[ "$(git rev-parse HEAD)" = "$(echo "$before" | head -n 1)" ] && [ -z "$(git status --porcelain)" ] ||
	die "This is not a clean checkout of the pull request's last commit."

base=$(gh pr view "$pr" --json baseRefName --jq .baseRefName)
git fetch -q origin "+refs/heads/$base:refs/remotes/origin/$base"
from=$(git merge-base "origin/$base" HEAD)
git diff "$from" HEAD >"$dir/diff.patch"
# One round if only the README, the license and docs/ change, by 100 lines or fewer, added and removed. Or else up to three.
# Other .md files, like SKILL.md, tell an agent what to do, so they count as code.
rounds=$(git diff --numstat --no-renames "$from" HEAD | awk -F '\t' '
	$3 !~ /^"?(README\.md|LICENSE|docs\/[^\/]*\.md)"?$/ || /\/(AGENTS|CLAUDE)\.md/ { code = 1 }
	{ lines += $1 + $2 }
	END { print (code || lines > 100) ? 3 : 1 }')
{
	printf 'Last commit: %s\nBase commit: %s\n\n' "$(git rev-parse HEAD)" "$from"
	gh pr view "$pr" --json title,body --jq '"# " + .title + "\n\n" + .body'
} >"$dir/pull-request.md"

# A read-only reviewer can still read any file, so until all have ended, nobody may read an answer, or a log that could hold one.
held=$(mktemp -d)
trap 'rm -rf "$held"; chmod u+rwX "$answers" "$private"' EXIT
chmod 0 "$answers" "$private"
exec 3>&2
for name in $reviewers; do
	touch "$held/$name.md" "$held/$name.log"
	chmod 200 "$held/$name.md" "$held/$name.log"
	ask_twice "$name" 2>"$held/$name.log" &
done
wait
chmod 644 "$held"/*.md "$held"/*.log
chmod u+rwX "$answers" "$private"

after=$(state)
[ "$after" = "$before" ] || die "The pull request, the checkout, or the verdicts changed during the run, so no answer was saved."

n=1
while ls "$answers/$mode-$n-"* >/dev/null 2>&1; do n=$((n + 1)); done
failed=0
for name in $reviewers; do
	if [ -s "$held/$name.md" ]; then
		{ echo "Reviewed commit $(git rev-parse HEAD)" && cat "$held/$name.md"; } >"$answers/$mode-$n-$name.md"
		echo "$answers/$mode-$n-$name.md"
	else
		echo "$name failed twice. $(tail -n 5 "$held/$name.log")" >&2
		failed=1
	fi
done
[ "$mode" = discuss ] || echo "Rounds for this pull request: at most $rounds."
exit $failed
