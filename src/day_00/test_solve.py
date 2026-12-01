import unittest
from pathlib import Path

from solve import parse, part1, part2


class Day00Tests(unittest.TestCase):
    def test_shared_example(self):
        example = Path(__file__).with_name("example.txt")
        numbers = parse(example.read_text())
        self.assertEqual(part1(numbers), 6)
        self.assertEqual(part2(numbers), 2)

    def test_empty_input(self):
        numbers = parse("")
        self.assertEqual(part1(numbers), 0)
        self.assertEqual(part2(numbers), 0)

    def test_invalid_number(self):
        with self.assertRaises(ValueError):
            parse("1 potato 3")
