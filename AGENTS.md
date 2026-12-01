- Read CONTRIBUTING.md for guidelines on how to run tools
- aoc2026-rs holds solutions to [Advent of Code 2026](https://adventofcode.com/2026). The puzzles
  are for the author to solve: NEVER write or suggest a puzzle solution unless asked to
- NEVER commit puzzle text or puzzle inputs, see <https://adventofcode.com/2026/about>. Inputs live
  in the ignored `inputs/` directory. A puzzle's example input and its expected answer may be
  committed, but only as a test
- `make new` and `make input` download puzzle inputs for the author only: agents NEVER run them
  against adventofcode.com
- ALWAYS ensure that new tests use the same style as existing tests for all parts of the test
- ALWAYS check whether the behavior of a new test is already covered by an existing test
- PREFER running specific tests over running the entire test suite
- AVOID using `panic!`, `unreachable!`, `.unwrap()`, unsafe code, and clippy rule ignores
- PREFER patterns like `if let` to handle fallibility
- PREFER exhaustive `match` expressions without wildcard (`_`) arms over `matches!`, so new enum
  variants require explicit handling
- ALWAYS write `SAFETY` comments when writing `unsafe` code
- PREFER `#[expect()]` over `[allow()]` if clippy must be disabled
- PREFER let chains (`if let` combined with `&&`) over nested `if let` statements
- Add a dependency only together with the code that uses it. A dependency with a build script also
  needs an entry in `.cargo/deny.toml`
- NEVER update all dependencies in the lockfile and ALWAYS use `cargo update --precise` to make
  lockfile changes
- NEVER assume clippy warnings or test failures are pre-existing, it is very rare that `master` has
  warnings
- PREFER top-level imports over local imports or fully qualified names
- AVOID shortening variable names, e.g., use `directory` instead of `dir`, and `block_count` instead
  of `bc`
- PREFER [`TypeName`] references when writing Rust doc comments
- DO NOT leak our conversation, prompt, or iteration history into code comments, pull request
  descriptions, or other maintainer-facing prose. Write for readers who have not seen our
  conversation.
- PREFER comments that explain the current behavior and rationale
- NEVER use em-dashes in prose, comments, or commit messages. Use a comma, a colon, parentheses, or
  a new sentence
