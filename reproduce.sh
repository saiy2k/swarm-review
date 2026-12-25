#!/bin/bash
# Run one finding's test in a container with no internet, and say whether it fails as claimed.
#   reproduce.sh IMAGE PATCH COMMAND FAILURE
# IMAGE has the project, its dependencies, git and GNU timeout, and starts in the project's folder.
# If IMAGE has a label called test, that command runs the project's own tests. They go first, and must pass.
# A label called memory sets the container's memory limit, which is 1g otherwise.
# PATCH adds the test, COMMAND runs it, and FAILURE is text its output must show, but PATCH must not.
# The last line is the answer: "fails as claimed", "doesn't fail" or "couldn't run".
# TIMEOUT is the limit in seconds, 300 unless set. 0 means no limit.
set -euo pipefail

# $(...) drops line breaks at the end, here and for the patch and the output below, so all three match.
failure=$(printf '%s' "${4:-}")
if [ $# -ne 4 ] || [ ! -f "$2" ] || [ -z "$3" ] || [ -z "$failure" ]; then
	sed -n '2,9s/^# *//p' "$0" >&2
	exit 2
fi

# A test that crashes often prints its own source, so text from the patch would match without the test running.
if [[ $(<"$2") == *"$failure"* ]]; then
	echo "refused: the patch contains the failure text" >&2
	exit 2
fi

# Run a shell script in a new container, with the patch as its input.
# timeout is the container's first process, so the test can't freeze it, and everything stops when it ends.
# That is why there is no --init. Only the last 1 MB of output is kept.
run() {
	docker run --rm -i --pull never --network none --log-driver none \
		--cap-drop ALL --security-opt no-new-privileges --pids-limit 1024 --memory "$memory" \
		--entrypoint timeout "$image" -s KILL "${TIMEOUT:-300}" sh -c "$@" <"$patch" 2>&1 |
		tail -c 1000000
}
image=$1 patch=$2
memory=$(docker image inspect --format '{{or (index .Config.Labels "memory") "1g"}}' "$image") || exit 2

own=$(docker image inspect --format '{{index .Config.Labels "test"}}' "$image") || exit 2
if [ -n "$own" ] && ! run 'exec sh -c "$1" </dev/null 2>&1' sh "$own"; then
	echo "The project's own tests fail, so a new failure proves nothing."
	echo "couldn't run"
	exit
fi

# Git's warnings are left out.
status=0
output=$(run 'log=$(git apply - 2>&1) || { echo "$log"; exit 125; }; exec sh -c "$1" </dev/null 2>&1' sh "$3") || status=$?
printf '%s\n' "$output" "Exit code: $status"

# 125: the patch didn't apply, or Docker failed. 126 and 127: no such command.
# 137: killed, by the time limit or for memory. 143: stopped from outside.
case $status in
0) echo "doesn't fail" ;;
125 | 126 | 127 | 137 | 143) echo "couldn't run" ;;
*) if [[ $output == *"$failure"* ]]; then echo "fails as claimed"; else echo "couldn't run"; fi ;;
esac
