"""Checks that every problem starts broken in the right places and can be solved.

Each problem keeps three things: starter/ (what the candidate opens), later/
(files that the last part adds) and private/ (notes, a reference solution in
solution/, and hidden tests). Run with: python3 -m unittest test_problems
"""

import json
import shutil
import tempfile
import unittest
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

from pad import run_tests

HERE = Path(__file__).parent


class ProblemsTest(unittest.TestCase):
    def try_out(self, problem):
        """Run the starter, the solution and the plain answer."""
        about = json.loads((problem / "problem.json").read_text())
        parts = [part["tests"] for part in about["parts"]]
        early, every = parts[1] + parts[2], [module for tests in parts for module in tests]
        results = []
        for answer, modules in ((None, early), ("solution", every + ["test_hidden"]), ("first_try", every + ["test_hidden"])):
            with tempfile.TemporaryDirectory() as scratch:
                shutil.copytree(problem / "starter", scratch, dirs_exist_ok=True)
                if answer:
                    shutil.copytree(problem / "later", scratch, dirs_exist_ok=True)
                    shutil.copytree(problem / "private" / answer, scratch, dirs_exist_ok=True)
                    shutil.copy(problem / "private/test_hidden.py", Path(scratch) / "src")
                results.append(run_tests(Path(scratch), modules))
        return about, parts, results

    def test_every_problem(self):
        problems = sorted((HERE / "problems").iterdir())
        self.assertTrue(problems)
        # Most of the time goes to plain answers that run into the time limit.
        with ThreadPoolExecutor(4) as pool:
            tried = list(pool.map(self.try_out, problems))
        for problem, (about, parts, (start, solution, plain)) in zip(problems, tried):
            with self.subTest(problem.name):
                self.assertEqual(sum(part["minutes"] for part in about["parts"]), about["minutes"])
                for module in parts[1] + parts[2]:
                    self.assertFalse(start["passed"][module], f"{module} passes before any work")
                self.assertTrue(all(solution["passed"].values()), solution["output"])
                for module in parts[1] + parts[2] + ["test_hidden"]:
                    self.assertTrue(plain["passed"][module], plain["output"])
                self.assertFalse(plain["passed"][parts[3][0]], "the plain answer is fast enough")


if __name__ == "__main__":
    unittest.main()
