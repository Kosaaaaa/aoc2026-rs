//! Helpers shared by the puzzle binaries in `src/bin/`.

use std::collections::hash_map::Entry;
use std::collections::{HashMap, VecDeque};
use std::env;
use std::error::Error;
use std::fmt::{self, Display, Formatter};
use std::hash::Hash;
use std::io::{self, IsTerminal, Write};
use std::time::Instant;

use peak_alloc::PeakAlloc;

// shortcut: PeakAlloc reallocates by copying into a fresh block and zeroes memory by hand instead
// of through calloc, so growing collections and large zeroed buffers run a bit slower and briefly
// count both blocks. Write a counting allocator over `System` if that skews results.
#[global_allocator]
static ALLOCATOR: PeakAlloc = PeakAlloc;

/// Reads the puzzle input from stdin, then writes a block per part to stdout: its answer, its run
/// time, and its peak heap.
///
/// The peak heap counts the bytes that a part allocates on top of what was allocated before it
/// started. It leaves out the stack and the rest of the process memory. On a terminal, the block
/// is colored, unless the `NO_COLOR` environment variable is set to a non-empty value.
///
/// # Errors
///
/// Returns an error if reading stdin or writing to stdout fails.
///
/// # Panics
///
/// Panics if `part_one` or `part_two` panics.
pub fn solve<A: Display, B: Display>(
    part_one: impl FnOnce(&str) -> A,
    part_two: impl FnOnce(&str) -> B,
) -> Result<(), Box<dyn Error>> {
    let input = io::read_to_string(io::stdin())?;
    let mut stdout = io::stdout().lock();
    let style = style(&stdout);
    run_part(&mut stdout, style, 1, || part_one(&input))?;
    writeln!(stdout)?;
    run_part(&mut stdout, style, 2, || part_two(&input))?;
    Ok(())
}

/// Like [`solve`], for a puzzle that has only one part.
///
/// # Errors
///
/// Returns an error if reading stdin or writing to stdout fails.
///
/// # Panics
///
/// Panics if `part_one` panics.
pub fn solve_part_one<A: Display>(part_one: impl FnOnce(&str) -> A) -> Result<(), Box<dyn Error>> {
    let input = io::read_to_string(io::stdin())?;
    let mut stdout = io::stdout().lock();
    let style = style(&stdout);
    run_part(&mut stdout, style, 1, || part_one(&input))?;
    Ok(())
}

fn style(stdout: &impl IsTerminal) -> &'static Style {
    if stdout.is_terminal() && env::var_os("NO_COLOR").is_none_or(|value| value.is_empty()) {
        &COLOR
    } else {
        &PLAIN
    }
}

/// The fewest steps from `start` to every node that it reaches.
pub fn distances<Node: Copy + Eq + Hash, Neighbors: IntoIterator<Item = Node>>(
    start: Node,
    neighbors: impl Fn(Node) -> Neighbors,
) -> HashMap<Node, i64> {
    let mut distances = HashMap::from([(start, 0)]);
    let mut queue = VecDeque::from([(start, 0)]);
    while let Some((node, distance)) = queue.pop_front() {
        for neighbor in neighbors(node) {
            if let Entry::Vacant(entry) = distances.entry(neighbor) {
                entry.insert(distance + 1);
                queue.push_back((neighbor, distance + 1));
            }
        }
    }
    distances
}

fn run_part<T: Display>(
    output: &mut impl Write,
    style: &Style,
    number: u8,
    part: impl FnOnce() -> T,
) -> io::Result<()> {
    ALLOCATOR.reset_peak_usage();
    let baseline = ALLOCATOR.current_usage();
    let start = Instant::now();
    let answer = part();
    let elapsed = start.elapsed();
    let peak_heap = ALLOCATOR.peak_usage().saturating_sub(baseline);
    let Style {
        header,
        label,
        answer: answer_color,
        runtime,
        memory,
        reset,
    } = style;
    writeln!(output, "{header}── Part {number} ─────────────{reset}")?;
    writeln!(
        output,
        "{label}Answer{reset}   {answer_color}{answer}{reset}"
    )?;
    writeln!(
        output,
        "{label}Runtime{reset}  {runtime}{elapsed:.2?}{reset}"
    )?;
    writeln!(
        output,
        "{label}Memory{reset}   {memory}{}{reset}",
        Bytes(peak_heap)
    )
}

struct Style {
    header: &'static str,
    label: &'static str,
    answer: &'static str,
    runtime: &'static str,
    memory: &'static str,
    reset: &'static str,
}

const COLOR: Style = Style {
    header: "\x1b[1;36m",
    label: "\x1b[2m",
    answer: "\x1b[1;32m",
    runtime: "\x1b[33m",
    memory: "\x1b[35m",
    reset: "\x1b[0m",
};

const PLAIN: Style = Style {
    header: "",
    label: "",
    answer: "",
    runtime: "",
    memory: "",
    reset: "",
};

struct Bytes(usize);

impl Display for Bytes {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        let Self(bytes) = *self;
        let Some((unit, scale)) = [("GiB", 1 << 30), ("MiB", 1 << 20), ("KiB", 1 << 10)]
            .into_iter()
            .find(|&(_, scale)| bytes >= scale)
        else {
            return write!(formatter, "{bytes} B");
        };
        write!(
            formatter,
            "{}.{} {unit}",
            bytes / scale,
            bytes % scale * 10 / scale
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_bytes_display() {
        assert_eq!(Bytes(512).to_string(), "512 B");
        assert_eq!(Bytes(1536).to_string(), "1.5 KiB");
        assert_eq!(Bytes(3 << 20).to_string(), "3.0 MiB");
        assert_eq!(Bytes(5 << 30).to_string(), "5.0 GiB");
    }

    #[test]
    fn test_run_part_plain() -> Result<(), Box<dyn Error>> {
        let mut output = Vec::new();
        run_part(&mut output, &PLAIN, 1, || 42)?;
        let output = String::from_utf8(output)?;
        let mut lines = output.lines();
        assert_eq!(lines.next(), Some("── Part 1 ─────────────"));
        assert_eq!(lines.next(), Some("Answer   42"));
        assert!(
            lines
                .next()
                .is_some_and(|line| line.starts_with("Runtime  "))
        );
        assert!(
            lines
                .next()
                .is_some_and(|line| line.starts_with("Memory   "))
        );
        assert_eq!(lines.next(), None);
        assert!(!output.contains('\x1b'));
        Ok(())
    }
}
