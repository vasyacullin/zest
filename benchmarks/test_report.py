"""Check the recorded comparison without building the four UI libraries."""
import io
import unittest
from collections import Counter
from contextlib import redirect_stdout
from itertools import pairwise, permutations

import run


class ReportTests(unittest.TestCase):
    def test_balanced_runs(self):
        rounds = [run.order(i) for i in range(8)]
        for row in rounds:
            self.assertCountEqual(row, run.ENGINES)
        for column in zip(*rounds):
            self.assertCountEqual(column, run.ENGINES * 2)
        pairs = Counter(pair for row in rounds for pair in pairwise(row))
        self.assertEqual(pairs, {pair: 2 for pair in permutations(run.ENGINES, 2)})

    def test_nearest_rank(self):
        self.assertEqual(run.ranks(range(500, 0, -1)), [250, 475, 495])
        for invalid in [range(1, 500), range(500), range(1, 502)]:
            with self.assertRaises(ValueError):
                run.ranks(invalid)

    def test_readme_matches_recorded_samples(self):
        output = io.StringIO()
        with redirect_stdout(output):
            run.report(run.ROOT / "windows-x64.csv")
        readme = (run.ROOT.parent / "README.md").read_text(encoding="utf8")
        self.assertIn(output.getvalue(), readme)


if __name__ == "__main__":
    unittest.main()
