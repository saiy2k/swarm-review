#!/bin/sh
# Ask models about a pull request, all at once and read-only, and print the paths of their answers. Run it in a checkout of the branch.
#   review.sh find PR [REVIEWER...]   look for defects in the whole diff
#   review.sh discuss PR              answer the open verdicts
set -eu
defaults="gemini fable"

# One line for each reviewer, which gets $prompt and prints its answer. Its own settings must make it read-only.
ask() {
	case "$1" in
	gemini) agy --model gemini-4-neon-high --settings '{"permissions":{"deny":["write_file(*)","command(*)"]}}' -p "$prompt" </dev/null ;;
	fable) from_claude fable-reviewer ;;
	gpt) printf '%s\n' "$prompt" | codex exec --model gpt-6.3-astra -c 'model_reasoning_effort="high"' --sandbox read-only --ephemeral - ;;
	esac
}

# A script can't start a subagent, so say what to start, and wait for Claude to send the answer through a pipe.
# Claude picks WORD once it has the answer, so that no answer can end the command early and have the shell run the rest.
from_claude() {
	[ -p "$held/$1" ] || mkfifo "$held/$1"
	echo "Start the $1 subagent on $skill/$mode.md, in the checkout $PWD, with the folder $dir. Then send its answer with: cat >'$held/$1' <<'WORD', where WORD is one that is not in the answer." >&3
	cat "$held/$1"
}

# Ask at most twice, and keep only a whole answer.
ask_twice() {
	for try in 1 2; do
		if answer=$(ask "$1") && [ "$(printf '%s\n' "$answer" | tail -n 1)" = DONE ]; then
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
case "$# ${1:-} ${2:-}" in [2-9]" find "[0-9]* | "2 discuss "[0-9]*) ;; *) die "$(sed -n '2,4s/^# *//p' "$0")" ;; esac
skill=$(CDPATH= cd -- "$(dirname "$0")" && pwd)
cd "$(git rev-parse --show-toplevel)"
mode=$1
pr=$2
shift 2
reviewers=${*:-$defaults}
for name in $reviewers; do
	grep -q "^	$name) " "$skill/review.sh" || die "There is no reviewer called $name."
done
dir=var/second-opinion/$pr
mkdir -p "$dir"
touch "$dir/verdicts.md" "$dir/private.md"

# What must not change while the reviewers run: the pull request's last commit, the checkout, and the verdicts.
state() {
	gh pr view "$pr" --json headRefOid --jq .headRefOid || die "gh failed."
	git rev-parse HEAD
	git status --porcelain
	cksum "$dir/verdicts.md" "$dir/private.md"
}
before=$(state)
[ "$(git rev-parse HEAD)" = "$(echo "$before" | head -n 1)" ] && [ -z "$(git status --porcelain)" ] ||
	die "This is not a clean checkout of the pull request's last commit."

base=$(gh pr view "$pr" --json baseRefName --jq .baseRefName)
git fetch -q origin "+refs/heads/$base:refs/remotes/origin/$base"
git diff "origin/$base...HEAD" >"$dir/diff.patch"
# One round if only these documents change, by 100 lines or fewer, added and removed. Or else up to three.
# Other .md files, like SKILL.md, tell an agent what to do, so they count as code.
rounds=$(git diff --numstat --no-renames "origin/$base...HEAD" | awk -F '\t' '
	$3 !~ /^((README|PLAN|ROADMAP|FLOW|ISSUE)\.md|LICENSE)$/ { code = 1 }
	{ lines += $1 + $2 }
	END { print (code || lines > 100) ? 3 : 1 }')
gh pr view "$pr" --json title,body --jq '"# " + .title + "\n\n" + .body' >"$dir/pull-request.md"
prompt="$(cat "$skill/$mode.md")

The folder is \`$dir\`."

# A read-only reviewer can still read any file, so until all have ended, nobody may read an answer, or a log that could hold one.
held=$(mktemp -d)
trap 'rm -rf "$held"' EXIT
exec 3>&2
for name in $reviewers; do
	touch "$held/$name.md" "$held/$name.log"
	chmod 200 "$held/$name.md" "$held/$name.log"
	ask_twice "$name" 2>"$held/$name.log" &
done
wait
chmod 644 "$held"/*.md "$held"/*.log

after=$(state)
[ "$after" = "$before" ] || die "The pull request, the checkout, or the verdicts changed during the run, so no answer was saved."

n=1
while ls "$dir/$mode-$n-"* >/dev/null 2>&1; do n=$((n + 1)); done
failed=0
for name in $reviewers; do
	if [ -s "$held/$name.md" ]; then
		mv "$held/$name.md" "$dir/$mode-$n-$name.md"
		echo "$dir/$mode-$n-$name.md"
	else
		echo "$name failed twice. $(tail -n 5 "$held/$name.log")" >&2
		failed=1
	fi
done
[ "$mode" = discuss ] || echo "Rounds for this pull request: at most $rounds."
exit $failed
