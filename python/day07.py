"""Day 7: follow chained location instructions to find the backup shovel."""
# https://adventofcode.com/2026/day/7
#
# Underneath, this is a system of linear equations. Every instruction is a
# small equation linking locations ("Y is -2,+8 from X" says Y - X = -2,+8),
# and many of them link locations we do not know yet. We solve them the way
# school algebra does, by substitution: use each equation to write one
# location in terms of the others, and swap that in everywhere else, until
# the location we want has nothing unknown left in it. Done systematically,
# that method is called Gauss-Jordan elimination.
# https://en.wikipedia.org/wiki/System_of_linear_equations
# https://en.wikipedia.org/wiki/Gaussian_elimination
#
# Cost: each newly solved location is swapped into every formula solved so
# far, so twice as many instructions means about four times the work. That is
# a few hundred thousand cheap checks for our input.

from dataclasses import dataclass, field
from fractions import Fraction
from typing import TypeAlias

from grid import Point, Vector
from lib import run


# One line of the input. Each kind carries only what it needs.
@dataclass(frozen=True)
class At:  # "X is at 123,456": the coordinates are given directly.
    name: str
    point: Point


@dataclass(frozen=True)
class Offset:  # "Y is -2,+8 from X": start at another location and take one step.
    name: str
    step: Vector
    start: str


@dataclass(frozen=True)
class Between:  # "Z is between X and Y": exactly halfway between two others.
    name: str
    first: str
    second: str


Instruction: TypeAlias = At | Offset | Between

# Each day's problem has three general steps:
# read(path) -> text
# parse(text) -> Data type
# solve(Data type) -> Answer type
#
# Data keeps the instructions as a list rather than a dict by name: a location
# can be described on several lines, and some are only ever mentioned inside
# another location's instruction.
Data: TypeAlias = list[Instruction]
# The answer is a coordinate pair such as "10185,13797", so it is text.
Answer: TypeAlias = str


# A position written as a fixed part plus multiples of locations we have not
# pinned down yet. For example "10,20 + 1/2 of B" has x = 10, y = 20 and
# terms = {"B": Fraction(1, 2)}. With no terms left, it is simply a known position.
#
# Fraction is an exact fraction: halving and dividing while we solve can leave
# halves and quarters along the way, and floating point would round them.
@dataclass
class Formula:
    x: Fraction = Fraction(0)
    y: Fraction = Fraction(0)
    terms: dict[str, Fraction] = field(default_factory=dict)


def add_term(formula: Formula, name: str, multiple: Fraction) -> None:
    """Add multiple of the location name to the formula."""
    total = formula.terms.get(name, Fraction(0)) + multiple
    if total == 0:
        # The location cancelled out, so the formula no longer mentions it.
        formula.terms.pop(name, None)
    else:
        formula.terms[name] = total


def add_formula(formula: Formula, multiple: Fraction, other: Formula) -> None:
    """Add multiple copies of a whole other formula to the formula."""
    formula.x += multiple * other.x
    formula.y += multiple * other.y
    for name, amount in other.terms.items():
        add_term(formula, name, multiple * amount)


def substitute(formula: Formula, name: str, replacement: Formula) -> None:
    """If the formula mentions name, swap in what that location equals."""
    multiple = formula.terms.pop(name, None)
    if multiple is not None:
        add_formula(formula, multiple, replacement)


def as_equation(instruction: Instruction) -> Formula:
    """Rewrite an instruction as a formula that must come to zero."""
    equation = Formula()
    match instruction:
        # "X is at 5,7" means X - 5,7 = 0.
        case At(name, point):
            add_term(equation, name, Fraction(1))
            equation.x -= point.x
            equation.y -= point.y
        # "Y is -2,+8 from X" means Y - X - (-2,+8) = 0.
        case Offset(name, step, start):
            add_term(equation, name, Fraction(1))
            add_term(equation, start, Fraction(-1))
            equation.x -= step.dx
            equation.y -= step.dy
        # "Z is between X and Y" means Z = (X + Y) / 2, or 2Z - X - Y = 0.
        case Between(name, first, second):
            add_term(equation, name, Fraction(2))
            add_term(equation, first, Fraction(-1))
            add_term(equation, second, Fraction(-1))
    return equation


# What each solved location equals, by name. These formulas only ever mention
# locations that are not solved yet.
Solved: TypeAlias = dict[str, Formula]


def solve(instructions: Data) -> Solved:
    """Solve all the instructions together, in one pass from top to bottom."""
    solved: Solved = {}

    for instruction in instructions:
        equation = as_equation(instruction)

        # Swap in everything we already know about the locations it mentions.
        for name in list(equation.terms):
            if name in solved:
                substitute(equation, name, solved[name])

        # Pick a location the equation still mentions and solve for it.
        # If none is left, the instruction tells us nothing new. (We trust the
        # puzzle here and do not check that it agrees with what we know.)
        if not equation.terms:
            continue
        # min picks the first name alphabetically, so every run picks the same one.
        name = min(equation.terms)
        # The equation reads: multiple * name + rest = 0,
        # so name = -rest / multiple.
        multiple = equation.terms.pop(name)
        formula = Formula()
        add_formula(formula, Fraction(-1) / multiple, equation)

        # Swap the newly solved location into the formulas we already have,
        # so they keep mentioning only unsolved locations.
        for other in solved.values():
            substitute(other, name, formula)
        solved[name] = formula
    return solved


def position_of(solved: Solved, target: str) -> Point | None:
    """Where target is, read from the solved formulas.

    Returns None when the instructions do not pin it down to whole coordinates.
    """
    formula = solved.get(target)
    if formula is None:
        return None
    # Terms left over mean the instructions never pinned the target down.
    if formula.terms:
        return None
    # A whole number is a fraction whose denominator is 1.
    if formula.x.denominator != 1 or formula.y.denominator != 1:
        return None
    return Point(int(formula.x), int(formula.y))


# Turn "123,456" or "-2,+8" into two numbers. int() accepts a leading + or -,
# so the signed steps need no special handling.
def parse_pair(text: str) -> tuple[int, int]:
    if "," not in text:
        raise ValueError(f"Expected two numbers separated by a comma: {text}")
    x, y = text.split(",", maxsplit=1)
    return int(x), int(y)


# Turn file text into instructions, one per line.
def parse(text: str) -> Data:
    data: Data = []
    for line in text.splitlines():
        # A sequence pattern checks the number of words and the fixed words
        # ("is", "at", ...) at once, and names the remaining words.
        match line.split():
            case [name, "is", "at", coordinates]:
                x, y = parse_pair(coordinates)
                data.append(At(name, Point(x, y)))
            case [name, "is", step, "from", start]:
                dx, dy = parse_pair(step)
                data.append(Offset(name, Vector(dx, dy), start))
            case [name, "is", "between", first, "and", second]:
                data.append(Between(name, first, second))
            case _:
                raise ValueError(f"Unrecognized instruction: {line}")
    return data


# Find the coordinates of the SHOVEL.
def part1(instructions: Data) -> Answer:
    shovel = position_of(solve(instructions), "SHOVEL")
    if shovel is None:
        # The puzzle promises the instructions lead to the SHOVEL.
        raise ValueError("The instructions should place the SHOVEL")
    return f"{shovel.x},{shovel.y}"


# Find the coordinates of the X that marks the buried barrel.
def part2(instructions: Data) -> Answer:
    x_mark = position_of(solve(instructions), "X")
    if x_mark is None:
        # The puzzle promises the instructions also pin down the X.
        raise ValueError("The instructions should place the X")
    return f"{x_mark.x},{x_mark.y}"


def main() -> None:
    run("data/day07.txt", parse, part1, part2)


if __name__ == "__main__":
    main()
else:
    import unittest

    SAMPLE = """\
A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B"""

    class Day07Samples(unittest.TestCase):
        def test_part1_sample(self) -> None:
            data = parse(SAMPLE)
            answer = part1(data)
            self.assertEqual(answer, "10185,13797")

        def test_part1_steps_along_the_way(self) -> None:
            # The locations the puzzle works out on its way to the SHOVEL.
            data = parse(SAMPLE)
            solved = solve(data)
            examples = [
                ("B", Point(10623, 13546)),
                ("D", Point(10501, 13717)),
                ("C", Point(10410, 13777)),
            ]
            for name, expected in examples:
                with self.subTest(name=name):
                    self.assertEqual(position_of(solved, name), expected)

        def test_part2_instructions_read_backwards(self) -> None:
            # Part 2 has no sample of its own. These use only the puzzle's X, Y, Z
            # example (X at 123,456; Y at 121,464; Z at 122,460), with X left for
            # us to work out from the locations that are described in terms of it.
            examples = [
                "Y is at 121,464\nY is -2,+8 from X",
                "Y is at 121,464\nZ is at 122,460\nZ is between X and Y",
                "Y is at 121,464\nZ is at 122,460\nZ is between Y and X",
            ]
            for text in examples:
                with self.subTest(text=text):
                    data = parse(text)
                    self.assertEqual(part2(data), "123,456")
