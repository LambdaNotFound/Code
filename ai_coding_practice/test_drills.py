"""Checks that every drill does what its answers say.

A reading drill keeps in private/ what main.py prints, and the change its last
question asks for. A slow-code drill keeps a solution, and a half-way idea that
must fix one data file and not the other. Run with: python3 -m unittest test_drills
"""

import json
import shutil
import sys
import tempfile
import unittest
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

from pad import DRILLS, run_command, run_tests


def attempt(drill, answer=None, modules=(), extra=None):
    """Run tests, or main.py when there are none, on a copy of the drill."""
    with tempfile.TemporaryDirectory() as scratch:
        shutil.copytree(drill / "starter", scratch, dirs_exist_ok=True)
        if answer:
            shutil.copytree(drill / "private" / answer, scratch, dirs_exist_ok=True)
        if extra:
            shutil.copy(drill / "private" / extra, Path(scratch) / "src")
        return run_tests(Path(scratch), modules) if modules else run_command([sys.executable, "src/main.py"], scratch)


class DrillsTest(unittest.TestCase):
    def setUp(self):
        self.drills = {folder: json.loads((folder / "drill.json").read_text()) for folder in sorted(DRILLS.iterdir())}

    def of(self, skill):
        found = [folder for folder, about in self.drills.items() if about["skill"] == skill]
        self.assertTrue(found)
        return found

    def test_every_question_has_an_answer(self):
        for folder, about in self.drills.items():
            with self.subTest(folder.name):
                answers = json.loads((folder / "private/answers.json").read_text())
                self.assertEqual(len(answers), len(about["parts"]))
                self.assertTrue(all(a["needs"] and a["answer"] for a in answers))
                self.assertTrue(10 >= sum(p["minutes"] for p in about["parts"]) or about["skill"] == "scale")

    def test_reading(self):
        for folder in self.of("read"):
            with self.subTest(folder.name):
                self.assertEqual(attempt(folder), (folder / "private/prints.txt").read_text().strip())
                before = attempt(folder, None, ["test_change"], "test_change.py")
                self.assertFalse(before["passed"]["test_change"], "the change is already there")
                after = attempt(folder, "solution", ["test_change"], "test_change.py")
                self.assertTrue(after["passed"]["test_change"], after["output"])

    def test_slow_code(self):
        folders = self.of("scale")
        jobs = [(folder, answer) for folder in folders for answer in (None, "half", "solution")]
        with ThreadPoolExecutor(4) as pool:
            results = list(pool.map(lambda job: attempt(*job, ["test_speed"]), jobs))
        for (folder, answer), result in zip(jobs, results):
            with self.subTest(f"{folder.name}, {answer or 'starter'}"):
                slow_files = {None: 2, "half": 1, "solution": 0}[answer]
                self.assertEqual(result["failed"], slow_files, result["output"])
                self.assertEqual(result["output"].count("TimeoutError: took"), slow_files)


if __name__ == "__main__":
    unittest.main()
