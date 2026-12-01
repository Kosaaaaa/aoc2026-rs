# Contributing to aoc2026-rs

## 🛠️ Setup

[Rust](https://rustup.rs/) is required. The toolchain version is pinned in `rust-toolchain.toml`,
and rustup installs it on first use.

Run `make help` to list the shortcuts for the commands in this guide. `make check` runs the CI
checks except zizmor, fixing TOML, Markdown, YAML, and JSON formatting in place, then the tests the
way CI does.

## 🧩 Adding a day

Create `src/bin/dayNN.rs`, with the day zero-padded to two digits. Cargo finds the binary on its
own:

```rust
fn main() -> Result<(), Box<dyn std::error::Error>> {
    aoc2026::solve(part_one, part_two)
}

fn part_one(input: &str) -> usize {
    input.lines().count()
}

fn part_two(input: &str) -> usize {
    input.len()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part_one_counts_lines() {
        assert_eq!(part_one("a\nb\n"), 2);
    }
}
```

Save the puzzle input to `inputs/dayNN.txt` and run `make run DAY=NN`. Never commit the puzzle text,
its examples, or a puzzle input: write test inputs of your own.

Code shared by several days goes in `src/lib.rs`.

## 🧪 Testing

For running tests, we recommend [nextest](https://nexte.st/).

To run all tests:

```shell
cargo nextest run --no-tests=pass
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

Hooks are optional locally, but CI runs them on all files. [prek](https://prek.j178.dev/) formats
files and fixes unambiguous typos in place before a commit, and runs clippy before a push. A hook
that changes a file fails the commit, so review and stage the changes, then commit again. The hooks
call the tools above, so install those first. `make tools` installs the versions that CI uses:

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

The `all required jobs passed` check must succeed before a pull request can be merged.
