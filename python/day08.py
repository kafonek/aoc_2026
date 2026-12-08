"""Day 8: grow a seed into a long string and read the password out of it."""
# https://adventofcode.com/2026/day/8
#
# The trick here is that the string is defined in terms of itself: every
# letter past the seed is a copy of one earlier letter. Part 1 is small enough
# to simply build the string. Part 2 asks for letters 100 trillion places in,
# far too many to build, so we work backwards instead: find which step wrote
# a letter, jump to the letter it was copied from, and repeat until we land
# in the seed. Finding the step is quick because the steps add 1, 2, 3, ...
# letters, and the running totals of that are the triangular numbers.
# https://en.wikipedia.org/wiki/Recursive_definition
# https://en.wikipedia.org/wiki/Triangular_number
#
# Cost: part 1 touches every letter up to the end of the password. In part 2
# each jump back lands near the square root of where it started, so even from
# 100 trillion a letter reaches the seed in about half a dozen jumps.

from dataclasses import dataclass
from math import isqrt
from typing import TypeAlias

from lib import run


@dataclass(frozen=True)
class Parameters:
    seed: str
    # Where the password begins, counting the first letter as 1.
    # Python integers grow as needed, so part 2's huge start needs no care.
    password_start: int
    password_length: int


# Each day's problem has three general steps:
# read(path) -> text
# parse(text) -> Data type
# solve(Data type) -> Answer type
Data: TypeAlias = Parameters
# The answer is the password itself, so it is text.
Answer: TypeAlias = str

# Part 2: the amount the Elves forgot to add to the password start.
FORGOTTEN_OFFSET = 100_000_000_000_000


def extend_once(letters: list[str], step: int) -> None:
    """Run one step of the extension algorithm.

    Copy the `step` letters that start at letter number `step` onto the end
    of the string, in reverse order.
    """
    # The puzzle counts letters from 1 and Python counts from 0, so letter
    # number `step` sits at index `step - 1`.
    first = step - 1
    for index in reversed(range(first, first + step)):
        letters.append(letters[index])


def extend_to_length(seed: str, length: int) -> list[str]:
    """Run whole steps on the seed until the string has at least `length` letters."""
    # A list of letters, because Python strings cannot be appended to in place.
    letters = list(seed)
    step = 1
    while len(letters) < length:
        extend_once(letters, step)
        step += 1
    return letters


def letter_at(seed: str, index: int) -> str:
    """The letter at `index` (counting from 0) of the endlessly extended string.

    Worked out without building the string.
    """
    # Every letter past the seed is a copy of an earlier letter. Follow the
    # copies backwards until we land inside the seed.
    while index >= len(seed):
        # How many letters were added before this one.
        added_before = index - len(seed)
        # Steps 1, 2, 3, ... add 1, 2, 3, ... letters, so after n steps the
        # string has gained 1 + 2 + ... + n = n * (n + 1) / 2 letters. Turn
        # that around to count the steps that finished before our letter.
        # isqrt is an exact whole-number square root; float sqrt could round.
        finished_steps = (isqrt(8 * added_before + 1) - 1) // 2
        added_by_finished_steps = finished_steps * (finished_steps + 1) // 2
        # Our letter was written by the next step, this far into its copy.
        step = finished_steps + 1
        place_in_copy = added_before - added_by_finished_steps
        # That step copied indexes step - 1 up to 2 * step - 2, last one first.
        index = 2 * step - 2 - place_in_copy
    return seed[index]


# Read the value after the label on one line, such as "abcde" from "Seed: abcde".
def value_after(line: str, label: str) -> str:
    if not line.startswith(label):
        raise ValueError(f"Expected a line starting with {label}: {line}")
    return line.removeprefix(label).strip()


# Turn the three labelled lines into the seed and the two numbers.
def parse(text: str) -> Data:
    lines = text.splitlines()
    if len(lines) < 3:
        raise ValueError("Expected a seed, a password start and a password length")
    return Parameters(
        seed=value_after(lines[0], "Seed:"),
        password_start=int(value_after(lines[1], "Password start:")),
        password_length=int(value_after(lines[2], "Password length:")),
    )


# Extend the seed until it contains the password, then read the password.
def part1(parameters: Data) -> Answer:
    # Index of the password's first letter, and the index just past its last.
    first = parameters.password_start - 1
    end = first + parameters.password_length

    letters = extend_to_length(parameters.seed, end)
    return "".join(letters[first:end])


# Read the password that starts 100 trillion letters further along.
def part2(parameters: Data) -> Answer:
    first = parameters.password_start - 1 + FORGOTTEN_OFFSET
    end = first + parameters.password_length
    return "".join(letter_at(parameters.seed, index) for index in range(first, end))


def main() -> None:
    run("data/day08.txt", parse, part1, part2)


if __name__ == "__main__":
    main()
else:
    import unittest

    SAMPLE = """\
Seed: abcde
Password start: 60
Password length: 8
"""

    # The string after step 11 of the puzzle's walkthrough.
    AFTER_STEP_11 = (
        "abcdeacbedccaedebcaecdebcaaccdebcdeaccdebbedeaccdeacbedeaccdceacbedeacc"
    )

    class Day08Samples(unittest.TestCase):
        def test_parse_sample(self) -> None:
            expected = Parameters(seed="abcde", password_start=60, password_length=8)
            self.assertEqual(parse(SAMPLE), expected)

        def test_extend_step_by_step(self) -> None:
            # The string after steps 1 to 6 and step 11 of the puzzle's walkthrough.
            examples = [
                "abcdea",
                "abcdeacb",
                "abcdeacbedc",
                "abcdeacbedccaed",
                "abcdeacbedccaedebcae",
                "abcdeacbedccaedebcaecdebca",
                AFTER_STEP_11,
            ]
            for expected in examples:
                with self.subTest(expected=expected):
                    letters = extend_to_length("abcde", len(expected))
                    self.assertEqual("".join(letters), expected)

        def test_letter_at_matches_walkthrough(self) -> None:
            # Looking each letter up directly must agree with the built string.
            for index, expected in enumerate(AFTER_STEP_11):
                with self.subTest(index=index):
                    self.assertEqual(letter_at("abcde", index), expected)

        def test_part1_sample(self) -> None:
            data = parse(SAMPLE)
            answer = part1(data)
            self.assertEqual(answer, "dceacbed")

        def test_part2_sample(self) -> None:
            data = parse(SAMPLE)
            answer = part2(data)
            self.assertEqual(answer, "edebcaac")
