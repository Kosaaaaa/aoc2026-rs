#!/bin/sh
# Downloads the puzzle input of a day to inputs/dayNN.txt. With --new, first creates
# src/bin/dayNN.rs from the src/bin/day00.rs template.
#
# Usage: scripts/aoc-input.sh [--new] DAY
#
# The session cookie is read from .env, which holds one line: session=<token>. The token is passed
# to curl on stdin, so it never shows up in the process list or the output.
set -eu

year=2026
user_agent='github.com/Kosaaaaa/aoc2026-rs'
attempts=5

fail() {
  echo "error: $*" >&2
  exit 1
}

new=false
if [ "${1-}" = --new ]; then
  new=true
  shift
fi
[ $# -eq 1 ] || fail "usage: $0 [--new] DAY"

case $1 in
  [1-9] | 0[1-9] | 1[0-9] | 2[0-5]) ;;
  *) fail "DAY must be a number from 1 to 25, got '$1'" ;;
esac
day=${1#0}
padded=$(printf '%02d' "$day")

cd "$(dirname "$0")/.."

if $new; then
  source=src/bin/day$padded.rs
  [ ! -e "$source" ] || fail "$source already exists"
  cp src/bin/day00.rs "$source"
  echo "created $source"
fi

input=inputs/day$padded.txt
if [ -e "$input" ]; then
  echo "$input is cached, not downloading it again"
  exit 0
fi

[ -f .env ] || fail ".env is missing. Create it with one line, session=<token>, where <token> is \
the value of the session cookie that your browser holds for adventofcode.com"

mkdir -p inputs
temporary=$(mktemp "inputs/.day$padded.XXXXXX")
trap 'rm -f "$temporary"' EXIT

url="https://adventofcode.com/$year/day/$day/input"
attempt=1
while :; do
  # --fail keeps an error page out of the temporary file, and the exit status tells it apart.
  if status=$(sed 's/^/Cookie: /' .env | curl --fail --silent --show-error --header @- \
    --user-agent "$user_agent" --output "$temporary" --write-out '%{http_code}' "$url"); then
    break
  fi
  [ "$status" = 404 ] || fail "could not download $url (HTTP $status)"
  [ "$attempt" -lt "$attempts" ] || fail "day $day is still locked after $attempts attempts"
  echo "day $day is not unlocked yet, retrying in 1 second"
  sleep 1
  attempt=$((attempt + 1))
done

mv "$temporary" "$input"
chmod 0400 "$input"
echo "saved $input"

# Preview the input: the first 10 lines, or the first 80 characters of a single line.
if [ "$(awk 'END { print NR }' "$input")" -le 1 ]; then
  awk 'NR == 1 { print substr($0, 1, 80); if (length($0) > 80) print "..." }' "$input"
else
  awk 'NR <= 10 { print } NR == 11 { print "..."; exit }' "$input"
fi
