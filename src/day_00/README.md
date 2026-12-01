# Day 00: from a problem to two programs

Our invented practice input is a whitespace-separated list of signed integers.
Part 1 asks for their sum; part 2 asks how many are strictly positive. Zero is
not positive. For this exercise, assume the numbers and their sum fit in Rust's
`i64` type. Python's integers can grow beyond that range.

## Decompose first

1. Read the input file as text.
2. Split the text into tokens and convert each token into an integer.
3. Walk through the numbers, adding each to a running total.
4. Walk through the numbers, incrementing a counter whenever a number is positive.
5. Print the two answers.

For `3, -2, 0, 5`, the running totals are `3, 1, 1, 6`. Only `3` and `5` are
positive, so the second answer is `2`. Empty input produces two zero answers;
an invalid token is an error rather than a silently discarded value.

## Connect the steps to code

| Idea | Python | Rust |
| --- | --- | --- |
| Parsed numbers | `list[int]` | `Vec<i64>` |
| Read-only access in solving functions | Pass the list without modifying it | Borrow a slice: `&[i64]` |
| Running total | `total = 0` | `let mut total = 0;` |
| Loop over numbers | `for number in numbers:` | `for &number in numbers { ... }` |
| Parsing failure | `ValueError` exception | `Result` with a parsing error |
| Program entry point | `if __name__ == "__main__":` | `fn main()` |

The `&number` pattern copies each small integer out of the borrowed slice;
the vector remains owned by `main`. Both solving functions can reuse it without
copying the whole collection. Rust's `mut` makes changing the accumulator explicit.

Python's list comprehension and Rust's `map(...).collect()` express the same
parse step. Rust collects into a `Result<Vec<i64>, ...>`: if any conversion
fails, parsing returns that error. The shared `read_input` helper reads an optional command-line path or defaults
to this day's example file. The `?` in `main` propagates errors to the
caller. `Box<dyn Error>` lets this small entry point return different error
types, including file-reading and parsing errors, without a custom error enum.

The explicit loops make the running state visible. Later, compare Python's
`sum(numbers)` and Rust's `numbers.iter().sum()` once the algorithm is clear.

Parsing stores n numbers, so it uses O(n) memory. Each part visits n numbers
once: O(n) time and O(1) extra memory. Two separate passes remain O(n) overall
and keep the two questions easy to teach independently.

The tests use the same fixture and check empty input and invalid tokens in both
languages. See the root README for commands to run the programs and tests.

Run this day with `just run day00` or compare whole-program timings with
`just bench day00`. Both implementations and their shared `example.txt` live
next to this walkthrough.
