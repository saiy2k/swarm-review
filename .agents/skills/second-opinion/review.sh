#!/bin/sh
# Ask one model about a pull request, read-only, and print the path of its answer. Run it in a checkout of the branch.
#   review.sh find PR [agy|codex]      look for defects in the whole diff
#   review.sh discuss PR [agy|codex]   answer the open verdicts
set -eu

die() {
	echo "$*" >&2
	exit 1
}
case "${1:-} ${2:-}" in "find "[0-9]* | "discuss "[0-9]*) ;; *) die "$(sed -n '2,4s/^# *//p' "$0")" ;; esac
skill=$(CDPATH= cd -- "$(dirname "$0")" && pwd)
cd "$(git rev-parse --show-toplevel)"
pr=$2
dir=var/second-opinion/$pr
mkdir -p "$dir"
touch "$dir/verdicts.md" "$dir/private.md"

# Without a name, the reviewer of the last run.
reviewer=${3:-$(cat "$dir/reviewer" 2>/dev/null || echo agy)}
case "$reviewer" in agy | codex) ;; *) die "The reviewer is agy or codex, not $reviewer." ;; esac

# What must not change while the reviewer runs: the pull request's last commit, the checkout, and the verdicts.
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
gh pr view "$pr" --json title,body --jq '"# " + .title + "\n\n" + .body' >"$dir/pull-request.md"

n=1
while [ -e "$dir/$1-$n.md" ]; do n=$((n + 1)); done
answer=$dir/$1-$n.md
prompt="$(cat "$skill/$1.md")

The folder is \`$dir\`."
case "$reviewer" in
agy) agy --model gemini-4-neon-high --settings '{"permissions":{"deny":["write_file(*)","command(*)"]}}' -p "$prompt" </dev/null ;;
codex) echo "$prompt" | codex exec --model gpt-6.3-astra -c 'model_reasoning_effort="high"' --sandbox read-only --ephemeral - ;;
esac >"$answer" || die "$reviewer failed."
echo "$reviewer" >"$dir/reviewer"

after=$(state)
[ "$after" = "$before" ] || die "The pull request, the checkout, or the verdicts changed while $reviewer ran."
tail -n 3 "$answer" | grep -q DONE || die "$answer is not a whole answer."
echo "$answer"
