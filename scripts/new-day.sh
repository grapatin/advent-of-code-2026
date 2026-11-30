#!/usr/bin/env bash
# Scaffold a new day: creates src/bin/dayNN.rs from the template and
# downloads the puzzle input if a session cookie is available.
#
#   scripts/new-day.sh        # today's puzzle (AoC unlocks at midnight US Eastern)
#   scripts/new-day.sh 3      # a specific day
set -euo pipefail
cd "$(dirname "$0")/.."

YEAR=2026

day="${1:-$(TZ=America/New_York date +%-d)}"
if ! [[ $day =~ ^[0-9]{1,2}$ ]] || ((10#$day < 1 || 10#$day > 25)); then
    echo "usage: $0 [day 1-25]" >&2
    exit 1
fi
day=$((10#$day))
dd=$(printf '%02d' "$day")

src="src/bin/day$dd.rs"
input="inputs/day$dd.txt"

if [[ -e $src ]]; then
    echo "$src already exists, leaving it alone"
else
    sed "s/DAY_NUMBER/$day/" template/day.rs > "$src"
    echo "created $src"
fi

if [[ -s $input ]]; then
    echo "$input already exists, leaving it alone"
else
    session="${AOC_SESSION:-}"
    if [[ -z $session && -f .aoc-session ]]; then
        session=$(tr -d '[:space:]' < .aoc-session)
    fi

    if [[ -z $session ]]; then
        echo "no session cookie (.aoc-session or \$AOC_SESSION): paste your input into $input by hand"
    elif curl -fsS --cookie "session=$session" \
        -A "personal new-day.sh script (curl)" \
        "https://adventofcode.com/$YEAR/day/$day/input" -o "$input.tmp"; then
        mv "$input.tmp" "$input"
        echo "downloaded $input"
    else
        rm -f "$input.tmp"
        echo "download failed (puzzle not unlocked yet, or the cookie expired): paste your input into $input by hand"
    fi
fi

echo
echo "puzzle: https://adventofcode.com/$YEAR/day/$day"
echo "test:   cargo test --bin day$dd"
echo "run:    cargo run --bin day$dd"
