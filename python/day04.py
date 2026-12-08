"""Day 4: find the shortest repeating instructions that reprint damaged barcodes."""
# https://adventofcode.com/2026/day/4
#
# This problem is about finding the smallest repeating pattern (the period) of
# a string, with the twist that some letters are unknown. Strings with holes
# like that are called partial words; a length works when every known letter
# agrees with the known letters one, two, three... repeats further along.
# https://en.wikipedia.org/wiki/Partial_word
#
# Cost: we try each length in turn and each try reads the whole barcode, so a
# barcode twice as long can take about four times the work.

from enum import Enum
from typing import TypeAlias

from lib import run


class Color(Enum):
    RED = "r"
    ORANGE = "o"
    YELLOW = "y"
    GREEN = "g"
    BLUE = "b"
    VIOLET = "v"


# One barcode, left to right. None marks a stripe that is too damaged to read (?).
Barcode: TypeAlias = list[Color | None]

# Each day's problem has three general steps:
# read(path) -> text
# parse(text) -> Data type
# solve(Data type) -> Answer type
Data: TypeAlias = list[Barcode]
Answer: TypeAlias = int


def repeats_with_length(barcode: Barcode, length: int) -> bool:
    """Could the printer produce this barcode by repeating `length` instructions?

    Stripe 0 uses instruction 0, stripe 1 uses instruction 1, and so on, wrapping
    back to instruction 0 after the last one. So every readable stripe that lands
    on the same instruction must be the same color. Damaged stripes match anything.
    """
    # The color each instruction must print; None until a readable stripe decides it.
    instructions: list[Color | None] = [None] * length
    for position, color in enumerate(barcode):
        if color is None:
            continue  # A damaged stripe can be any color.
        decided = instructions[position % length]
        if decided is None:
            instructions[position % length] = color
        elif decided != color:
            return False
    return True


def fewest_instructions(barcode: Barcode) -> int:
    """Try instruction lists from shortest to longest and keep the first that works."""
    for length in range(1, len(barcode)):
        if repeats_with_length(barcode, length):
            return length
    # One instruction per stripe always works, because nothing repeats.
    return len(barcode)


# Turn file text into barcodes: one per line, one color or ? per letter.
def parse(text: str) -> Data:
    data: Data = []
    for line in text.splitlines():
        barcode: Barcode = []
        for letter in line:
            if letter == "?":
                barcode.append(None)
            else:
                barcode.append(Color(letter))  # ValueError for an unknown letter.
        data.append(barcode)
    return data


# Total the fewest instructions needed to reprint every barcode.
def part1(barcodes: Data) -> Answer:
    total = 0
    for barcode in barcodes:
        total += fewest_instructions(barcode)
    return total


# Join every line into one long barcode and find its fewest instructions.
def part2(barcodes: Data) -> Answer:
    # Listing the stripes of each barcode in turn is the same as removing the newlines.
    long_barcode: Barcode = []
    for barcode in barcodes:
        long_barcode.extend(barcode)
    return fewest_instructions(long_barcode)


def main() -> None:
    run("data/day04.txt", parse, part1, part2)


if __name__ == "__main__":
    main()
else:
    import unittest

    class Day04Samples(unittest.TestCase):
        def test_part1_sample(self) -> None:
            text = """\
rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???"""
            data = parse(text)
            answer = part1(data)
            self.assertEqual(answer, 16)

        def test_part1_each_barcode(self) -> None:
            for barcode, expected in [
                ("rgbrgbrgbr", 3),
                ("?rv", 2),
                ("o??v???y", 5),
                ("??bg?v??", 4),
                ("??b?????", 1),
                ("???", 1),
            ]:
                with self.subTest(barcode=barcode):
                    data = parse(barcode)
                    answer = part1(data)
                    self.assertEqual(answer, expected)

        def test_part2_sample(self) -> None:
            text = """\
rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r"""
            data = parse(text)
            answer = part2(data)
            self.assertEqual(answer, 16)
