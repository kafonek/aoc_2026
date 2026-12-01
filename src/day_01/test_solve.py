import unittest
from pathlib import Path

from solve import parse, part1, part2


class Day01Tests(unittest.TestCase):
    def test_supplied_sample(self):
        ids = parse(Path(__file__).with_name("sample_data.txt").read_text())
        self.assertEqual(part1(ids), 186276)
        self.assertEqual(part2(ids), 193050)

    def test_ranks_by_frequency_not_id_size(self):
        self.assertEqual(part1([2, 2, 2, 3, 3, 5, 5, 99]), 30)
        self.assertEqual(part2([2, 2, 2, 3, 3, 5, 5, 99]), 1485)

    def test_ties_use_smaller_ids_first(self):
        self.assertEqual(part1([7, 5, 3, 2]), 30)
        self.assertEqual(part2([7, 5, 3, 2]), 30)

    def test_needs_three_distinct_ids(self):
        for ids in ([], [2, 2, 3]):
            with self.assertRaises(ValueError):
                part1(ids)
            with self.assertRaises(ValueError):
                part2(ids)

    def test_parses_whitespace_and_rejects_invalid_ids(self):
        self.assertEqual(parse(" 2\n3\r\n\n5 "), [2, 3, 5])
        for text in ("2 potato 5", "-1", str(2**32)):
            with self.assertRaises(ValueError):
                parse(text)
