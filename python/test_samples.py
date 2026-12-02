"""Check the examples supplied in the puzzle statements."""

import unittest

import day01
import day02


class Day01Samples(unittest.TestCase):
    def test_part1_sample(self) -> None:
        raw_bytes = b"""57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76
"""
        data = day01.parse(raw_bytes)
        answer = day01.part1(data)
        self.assertEqual(answer, 186276)

    def test_part2_sample(self) -> None:
        raw_bytes = b"""57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76
"""
        data = day01.parse(raw_bytes)
        answer = day01.part2(data)
        self.assertEqual(answer, 193050)


class Day02Samples(unittest.TestCase):
    def test_part1_sample(self) -> None:
        raw_bytes = b"obbvb"
        data = day02.parse(raw_bytes)
        answer = day02.part1(data)
        self.assertEqual(answer, 16)

    def test_part1_additional_examples(self) -> None:
        for program, expected in [("roygbv", 11), ("vbgyor", 30), ("vvvvvv", 35)]:
            with self.subTest(program=program):
                data = day02.parse(program.encode("utf-8"))
                answer = day02.part1(data)
                self.assertEqual(answer, expected)

    def test_part2_sample(self) -> None:
        raw_bytes = b"rybryb"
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
