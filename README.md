# aoc2026-rs

Solutions to [Advent of Code 2026](https://adventofcode.com/2026) in Rust.

🎄 The calendar is complete: all 12 days are solved. Day 12, the last puzzle, has only one part.

Each day is a binary, `src/bin/dayNN.rs`, that reads the puzzle input from stdin and prints the
answer, the run time, and the peak heap of each part. Puzzle inputs are not part of the repository,
as the [about page](https://adventofcode.com/2026/about) asks. With your session cookie in `.env`,
as [CONTRIBUTING.md](CONTRIBUTING.md#-adding-a-day) describes, start a day and run it:

```shell
make new DAY=01
make run DAY=01
```

`make new` downloads the input to `inputs/dayNN.txt`, which git ignores.

## License

[MIT](LICENSE)
