# Advent of Code 2026

Run these commands from this directory.

```sh
cargo add-day 1
cargo start 1A
cargo start 1B
cargo start
```

`cargo add-day` creates the two Rust solution files under `src/solutions/`.
`cargo start` defaults to the highest day with a solution file, choosing B
when both parts exist. Part letters are case insensitive.

## Puzzle inputs

While logged in to Advent of Code, open your browser's developer tools and
find the `session` cookie for `adventofcode.com`. With curl installed, run
`cargo add-day 1` and paste the cookie value at the hidden prompt. Press
Enter without pasting to scaffold the day and skip the download.

If `AOC_SESSION` is already set, the script tries it first and prompts for
a fresh cookie if it is rejected. A cookie entered at the prompt is used
for that invocation only. For non-interactive runs, set `AOC_SESSION`
before running the command.

Advent of Code provides one account-specific input per day after that day
unlocks. Both parts read `src/inputs/day01.txt` for day 1. Git ignores the
inputs directory. You can also save your input there manually.

You can scaffold a day before its input is available. Run `cargo add-day`
again after it unlocks or after updating an expired cookie. Existing solution
files and cached inputs are preserved.
