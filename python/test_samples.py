"""Check the examples supplied in the puzzle statements."""

from pathlib import Path
import unittest

import day01
import day02


SAMPLES = Path(__file__).resolve().parents[1] / "data" / "samples"


class Day01Samples(unittest.TestCase):
    def test_sample_answers(self) -> None:
        data = day01.parse((SAMPLES / "day01.txt").read_bytes())
        self.assertEqual(day01.part1(data), 186276)
        self.assertEqual(day01.part2(data), 193050)


class Day02Samples(unittest.TestCase):
    def test_part1_sample(self) -> None:
        data = day02.parse((SAMPLES / "day02.txt").read_bytes())
        self.assertEqual(day02.part1(data), 16)

    def test_part1_additional_examples(self) -> None:
        for program, expected in [("roygbv", 11), ("vbgyor", 30), ("vvvvvv", 35)]:
            with self.subTest(program=program):
                data = day02.parse(program.encode("utf-8"))
                self.assertEqual(day02.part1(data), expected)

    def test_part2_examples(self) -> None:
        examples = [
            ("rybryb", 32),
            ("vrvbvg", 33),
            ("groovyyoyo", 55),
            ("roygbvroygbvroygbv", 103),
        ]
        for program, expected in examples:
            with self.subTest(program=program):
                data = day02.parse(program.encode("utf-8"))
                self.assertEqual(day02.part2(data), expected)


if __name__ == "__main__":
    unittest.main()
