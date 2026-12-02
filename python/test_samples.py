"""Check the examples supplied in the puzzle statements."""

from pathlib import Path
import unittest

import day01
import day02
from lib import read_file


SAMPLES = Path(__file__).resolve().parents[1] / "data" / "samples"


class Day01Samples(unittest.TestCase):
    def test_part1_sample(self) -> None:
        input_path = SAMPLES / "day01.txt"
        raw_bytes = read_file(input_path)
        data = day01.parse(raw_bytes)
        answer = day01.part1(data)
        self.assertEqual(answer, 186276)

    def test_part1_additional_examples(self) -> None:
        for program, expected in [("roygbv", 11), ("vbgyor", 30), ("vvvvvv", 35)]:
            with self.subTest(program=program):
                data = day02.parse(program.encode("utf-8"))
                answer = day02.part1(data)
                self.assertEqual(answer, expected)

    def test_part2_sample(self) -> None:
        input_path = SAMPLES / "day01.txt"
        raw_bytes = read_file(input_path)
        data = day01.parse(raw_bytes)
        answer = day01.part2(data)
        self.assertEqual(answer, 193050)


class Day02Samples(unittest.TestCase):
    def test_part1_sample(self) -> None:
        input_path = SAMPLES / "day02.txt"
        raw_bytes = read_file(input_path)
        data = day02.parse(raw_bytes)
        answer = day02.part1(data)
        self.assertEqual(answer, 16)

    def test_part2_sample(self) -> None:
        input_path = SAMPLES / "day02_part2.txt"
        raw_bytes = read_file(input_path)
        data = day02.parse(raw_bytes)
        answer = day02.part2(data)
        self.assertEqual(answer, 32)

    def test_part2_additional_examples(self) -> None:
        examples = [
            ("vrvbvg", 33),
            ("groovyyoyo", 55),
            ("roygbvroygbvroygbv", 103),
        ]
        for program, expected in examples:
            with self.subTest(program=program):
                data = day02.parse(program.encode("utf-8"))
                answer = day02.part2(data)
                self.assertEqual(answer, expected)


if __name__ == "__main__":
    unittest.main()
