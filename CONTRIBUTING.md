# Contributing to aoc2026-rs

## 🛠️ Setup

[Rust](https://rustup.rs/) is required. The toolchain version is pinned in `rust-toolchain.toml`,
and rustup installs it on first use.

Run `make help` to list the shortcuts for the commands in this guide. `make check` runs every check,
fixing TOML, Markdown, YAML, and JSON formatting in place, then the tests. The repository has no CI,
so run it before every push.

## 🧩 Adding a day

Copy `.env.example` to `.env` and replace `<token>` with the value of the session cookie that your
browser holds for adventofcode.com. Git ignores `.env`. Keep the file to that one line: each line is
sent as a cookie. Then run:

```shell
make new DAY=01
```

The day may also be written without the leading zero, as in `make new DAY=1`. This copies the
template, `src/bin/day00.rs`, to `src/bin/day01.rs`, which Cargo finds on its own. It then downloads
the puzzle input to `inputs/day01.txt` and prints its first lines. If the puzzle is not unlocked
yet, the download retries a few times, then fails and keeps the new file: run `make input DAY=01` to
try again. An input that is already saved is never downloaded again.

Fill in the two parts and their tests, then run `make run DAY=01`. Never commit the puzzle text or a
puzzle input. A test may use the puzzle's example input and its expected answer.

Code shared by several days goes in `src/lib.rs`.

## 🧪 Testing

For running tests, we recommend [nextest](https://nexte.st/).

To run all tests:

```shell
cargo nextest run
```

To run a specific test by name:

```shell
cargo nextest run -E 'test(test_name)'
```

## 🎨 Formatting

```shell
cargo fmt --all
taplo fmt
npx prettier@3.9.0 --write .
```

TOML files are formatted with [taplo](https://taplo.tamasfe.dev/).

## 🔍 Linting

```shell
cargo clippy --workspace --all-targets --all-features --locked -- -D warnings
```

### Spell checking

```shell
typos
```

### Unused Rust dependencies

```shell
cargo shear --deny-warnings
```

### Licenses and sources of dependencies

```shell
cargo deny --all-features check licenses sources bans
```

## 🪝 Git hooks

Install the hooks: nothing else runs these checks. [prek](https://prek.j178.dev/) formats files and
fixes unambiguous typos in place before a commit, and runs clippy before a push. A hook that changes
a file fails the commit, so review and stage the changes, then commit again. The hooks call the
tools above, so install those first. `make tools` installs the pinned versions:

```shell
make tools
prek install
```

To run every hook on all files:

```shell
prek run --all-files
prek run --all-files --hook-stage pre-push
```

## 🔀 Pull requests

Every pull request is squash-merged. The title becomes the commit subject and the description
becomes the commit body, so write both for someone reading `git log`:

- Write the title as an imperative sentence in sentence case, with no trailing period and no type
  prefix such as `feat:`. For example: `Solve day 1`.
- Fill in the Summary and the Test Plan sections of the template, and delete its HTML comments.
