//! Helpers shared by the puzzle binaries in `src/bin/`.

use std::error::Error;
use std::fmt::Display;
use std::io::{self, Read, Write};

/// Reads the puzzle input from stdin, then writes the answer of each part on a line of its own.
pub fn solve<A: Display, B: Display>(
    part_one: impl FnOnce(&str) -> A,
    part_two: impl FnOnce(&str) -> B,
) -> Result<(), Box<dyn Error>> {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input)?;
    let mut stdout = io::stdout().lock();
    writeln!(stdout, "{}", part_one(&input))?;
    writeln!(stdout, "{}", part_two(&input))?;
    Ok(())
}
