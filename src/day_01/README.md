# Day 1: Dusty Shed

[Puzzle](https://adventofcode.com/2026/day/1). Part 1 asks us to multiply the
three IDs that occur most often. Part 2 asks for the three that occur least
often. Both use the same input and the same counting algorithm.

## Decompose the problem

1. Parse the input into a list of integer IDs.
2. Count how often each distinct ID occurs.
3. Sort the `(ID, count)` pairs by count: largest first for part 1, smallest
   first for part 2.
4. Take the first three IDs and multiply them together.

The sample produces these counts:

| ID | Count |
| --- | --- |
| 57 | 6 |
| 43 | 5 |
| 76 | 4 |
| 78 | 3 |
| 45 | 2 |
| 55 | 1 |

The answer is `57 × 43 × 76 = 186276`. Notice that we multiply the IDs, not their
counts, and rank by frequency, not by the numeric size of an ID.

For part 2, select `55` (once), `45` (twice), and `78` (three times):
`55 × 45 × 78 = 193050`. Only observed IDs count; absent IDs are not candidates.

The prompt does not specify a tie-breaking rule. Our implementations put the
smaller ID first when counts tie, making their results deterministic. If a tie
crosses the third-place cutoff, that convention selects one possible set; it
is not a rule stated by the puzzle. The supplied sample and personal input do
not have a tie across that cutoff. Fewer than three distinct IDs is an error.

## Teaching themes

- **Represent the question with data.** A list preserves each observation;
  a map summarizes repeated observations as `ID → count`.
- **Accumulate state.** After processing each ID, the map describes the prefix
  of the input seen so far. Trace the first three sample entries by hand.
- **Separate counting from ranking.** Sorting a small list of distinct IDs is
  easy to inspect. We do not need a heap or a streaming top-three algorithm.
- **Separate the algorithm from I/O.** `parse` consumes text; `part1` consumes
  IDs, as does `part2`. None of these functions reads files or prints, which makes examples easy to test.
- **Make assumptions visible.** IDs are nonnegative and fit in a Rust `u32`.
  Python checks the same range. Rust multiplies three IDs as `u128`, which can
  hold the product of any three `u32` values. Python integers grow as needed.

| Step | Python | Rust |
| --- | --- | --- |
| Store IDs | `list[int]` | `Vec<u32>` |
| Borrow input for solving | Pass the list without modifying it | `&[u32]` slice |
| Count observations | `dict[int, int]` | `HashMap<u32, usize>` |
| Initialize a missing count | `counts.get(id, 0)` | `counts.entry(id).or_insert(0_usize)` |
| Most frequent first | Key `(-count, id)` | Key `(Reverse(count), id)` |
| Least frequent first | Key `(count, id)` | Key `(count, id)` |
| Take three | `ranked_ids[:3]` | `ranked_ids.iter().take(3)` |
| Report invalid input | `ValueError` | `Result` |

Rust's `entry(...).or_insert(...)` returns a mutable reference to a counter.
`*count += 1` changes that counter in the map. The `&id` loop pattern copies
one small integer from a borrowed slice, without copying the input vector.

Once counting is finished, `into_iter()` consumes the map and transfers its
pairs into a vector. We can then sort that vector. `Reverse` reverses just the
count ordering; the ID still sorts ascending. In Python, negating the count
achieves the same ordering. Tuple sort keys compare their first field, then
their second field if the first ties.

For n input IDs and k distinct IDs, counting takes expected O(n) time and
sorting takes O(k log k). Parsing stores O(n) values; the map and sorted pairs
use O(k) additional space. We could count while parsing, but keeping the steps
separate makes the first lesson easier to inspect. Each part counts and sorts
independently using shared helpers; the extra pass does not change the overall
complexity.

## Where abstractions should begin

Now that both parts exist, `count_ids` and `multiply_first_three` capture the
repeated steps. Each part still shows its own sort order explicitly. This is a
small, concrete example of extracting helpers once duplication appears, without
introducing a generic solver or a boolean that changes its behavior.

For now, share file loading through Rust's `read_input` helper and use the same
optional input-path convention in Python. Keep the output contract simple:
`Part 1: <answer>` followed by `Part 2: <answer>`. The benchmark recipe compares
that output between languages.
A printing helper would currently just wrap one line of code.

Keep parsing beside this day's algorithm until another day needs the same
format. Integer-per-line input, grids, and grouped records are different parsing
problems; one universal parser would hide those differences.

There is already a useful trait to discuss: Rust's `str::parse` calls the
`FromStr` trait implemented by integer types. The return type `Vec<u32>` tells
the compiler which type to parse. Later, a common `parse_lines<T: FromStr>`
helper could handle repeated one-value-per-line formats, with useful line-number
errors. We should extract it when a second real use demonstrates the need.

A custom `Puzzle` trait could eventually associate an input type with `parse`,
`part1`, and `part2`, letting a shared runner call every puzzle uniformly. That
would introduce associated types, trait implementations, and error design.
Our Cargo binaries already select the day, so there is no current need for
that interface. First establish the function convention; revisit a trait when
we want a generic runner, common timing, or shared checks across several days.

## Run and check

```sh
just run day01
just run day01 src/day_01/real_data.txt
just bench day01 src/day_01/real_data.txt
cargo test --bin day01
uv run python -m unittest discover -s src/day_01
```

Both `sample_data.txt` and `real_data.txt` are committed. The full input is for
**kafonek’s Advent of Code account**; other accounts may have different answers.
For this full input, part 1 is `64195560`. Part 2 selects `567` (once), `606`
(once), and `856` (twice), giving `294123312`. Tests cover the
supplied sample, frequency versus ID ordering, ties, insufficient distinct IDs,
and invalid input. Neither file handling nor printing is needed inside the
solver tests.
