"""Checks that every problem starts broken in the right places and can be solved.

Each problem keeps three things: starter/ (what the candidate opens), later/
(files that the last part adds) and private/ (notes, a reference solution in
solution/, and hidden tests). Run with: python3 -m unittest test_problems
"""

import json
import shutil
import tempfile
import unittest
from pathlib import Path

from pad import run_tests

HERE = Path(__file__).parent


class ProblemsTest(unittest.TestCase):
    def project(self, problem, *layers):
        folder = Path(tempfile.mkdtemp(dir=self.scratch.name))
        for layer in layers:
            shutil.copytree(problem / layer, folder, dirs_exist_ok=True)
        return folder

    def setUp(self):
        self.scratch = tempfile.TemporaryDirectory()
        self.addCleanup(self.scratch.cleanup)

    def test_every_problem(self):
        problems = sorted((HERE / "problems").iterdir())
        self.assertTrue(problems)
        for problem in problems:
            about = json.loads((problem / "problem.json").read_text())
            parts = [part["tests"] for part in about["parts"]]
            every = [module for tests in parts for module in tests]
            with self.subTest(problem.name):
                self.assertEqual(sum(part["minutes"] for part in about["parts"]), about["minutes"])

                started = run_tests(self.project(problem, "starter"), parts[1] + parts[2])
                for module in parts[1] + parts[2]:
                    self.assertFalse(started["passed"][module], f"{module} passes before any work")

                folder = self.project(problem, "starter", "later", "private/solution")
                shutil.copy(problem / "private/test_hidden.py", folder / "src")
                solved = run_tests(folder, every + ["test_hidden"])
                self.assertTrue(all(solved["passed"].values()), solved["output"])

                folder = self.project(problem, "starter", "later", "private/first_try")
                tried = run_tests(folder, every)
                for module in parts[1] + parts[2]:
                    self.assertTrue(tried["passed"][module], tried["output"])
                self.assertFalse(tried["passed"][parts[3][0]], "the plain answer is fast enough")


if __name__ == "__main__":
    unittest.main()
