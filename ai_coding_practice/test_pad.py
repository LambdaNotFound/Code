"""Tests the pad with a stand-in for Claude, so they need no login or network.

Run with: python3 -m unittest test_pad
"""

import json
import os
import shutil
import stat
import tempfile
import threading
import unittest
import urllib.error
import urllib.request
from pathlib import Path

import pad

STAND_IN = """#!/usr/bin/env python3
import json, os, sys
system, message = sys.argv[-1], sys.stdin.read()
with open(os.environ["PAD_SEEN"], "a") as seen:
    seen.write(json.dumps({"system": system, "message": message, "args": sys.argv[1:-1]}) + "\\n")
area = lambda name: {"name": name, "grade": "Solid", "why": "At 0:00."}
if "# This session: the debrief" in system:
    result = "Here it is: " + json.dumps({"summary": "Fine", "areas": [area("Problem solving")], "hidden": "",
        "technique": "", "replay": "", "keep": "", "next": {"title": "Plan", "drill": "Do it"}})
elif "# This session: a drill" in system:
    answer = message.split("THE CANDIDATE'S ANSWER")[1]
    result = json.dumps({"right": "good" in answer, "reply": "Yes." if "good" in answer else "What about the queue?"})
elif "# This session: the end of a drill" in system:
    result = json.dumps({"title": "Trace first", "text": "You did."})
elif "AI assistant in a coding" in system:
    result = "Use a set."
else:
    result = "SILENT" if "More tests fail" in message else "Why?"
print("Warning: something first")
print(json.dumps({"is_error": os.environ.get("PAD_BROKEN") == "1", "result": result}))
"""

PROBLEM = "festival-line-up"


class PadCase(unittest.TestCase):
    """A pad whose sessions and Claude are stand-ins."""

    def setUp(self):
        scratch = tempfile.TemporaryDirectory()
        self.addCleanup(scratch.cleanup)
        self.scratch = Path(scratch.name)
        claude = self.scratch / "claude"
        claude.write_text(STAND_IN)
        claude.chmod(claude.stat().st_mode | stat.S_IEXEC)
        self.seen = self.scratch / "seen"
        self.swap(os.environ, "PAD_CLAUDE", str(claude))
        self.swap(os.environ, "PAD_SEEN", str(self.seen))
        self.swap(vars(pad), "SESSIONS", self.scratch / "sessions")
        self.pad = pad.Pad()

    def swap(self, where, key, value):
        old = where.get(key)
        where[key] = value
        self.addCleanup(lambda: where.pop(key) if old is None else where.__setitem__(key, old))

    def start(self, assistant="weak"):
        return self.pad.handle("start", {"problem": PROBLEM, "assistant": assistant})

    def solution(self, which):
        folder = pad.PROBLEMS / PROBLEM / "private" / which / "src"
        return {f"src/{path.name}": path.read_text() for path in folder.glob("*.py")}

    def calls(self):
        return [json.loads(line) for line in self.seen.read_text().splitlines()]

    def kinds(self):
        return [event["kind"] for event in self.pad.session.log]


class RoundTest(PadCase):
    def test_a_round_from_start_to_debrief(self):
        state = self.start()
        self.assertEqual(state["part"], 0)
        self.assertNotIn("src/test_scale.py", state["files"])

        first = self.pad.handle("run", {"what": "tests"})
        self.assertEqual(first["part"], 1)
        self.assertIn("First test run", first["why"])

        fixed = self.solution("first_try")
        both = self.pad.handle("run", {"what": "tests", "files": fixed})
        self.assertEqual(both["part"], 2)  # one part opens at a time
        last = self.pad.handle("run", {"what": "tests"})
        self.assertEqual(last["part"], 3)
        self.assertIn("src/test_scale.py", last["opened"])
        self.assertIn("Two bigger sheets", last["said"])

        self.assertEqual(self.pad.handle("say", {"text": "I will read the data"})["said"], "Why?")
        debrief = self.pad.handle("end", {"files": self.solution("solution")})
        self.assertEqual(debrief["summary"], "Fine")
        self.assertIn("OK", self.calls()[-1]["message"].split("HIDDEN TESTS")[1])
        self.assertEqual(self.pad.handle("home", {})["past"][0]["next"], "Plan")
        self.assertEqual(self.pad.handle("end", {}), debrief)  # graded once

    def test_the_assistant_never_sees_what_is_private(self):
        self.start()
        self.pad.handle("say", {"text": "a secret for the interviewer"})
        answer = self.pad.handle("chat", {"text": "What does acts.py do?"})
        self.assertEqual(answer["reply"], "Use a set.")
        asked = self.calls()[-1]
        text = asked["system"] + asked["message"]
        self.assertIn("class Act", text)
        for private in ("Notes for the interviewer", "a secret for the interviewer", "test_hidden", "test_scale"):
            self.assertNotIn(private, text)
        self.assertEqual(asked["args"][asked["args"].index("--tools") + 1], "")

    def test_weak_and_strong_differ(self):
        for kind, model, held_back in (("weak", "haiku", True), ("strong", "sonnet", False)):
            self.start(kind)
            self.pad.handle("chat", {"text": "hi"})
            asked = self.calls()[-1]
            self.assertIn(model, asked["args"])
            self.assertEqual("holds back" in asked["system"], held_back)

    def test_prompting_without_a_plan_is_noticed_once(self):
        self.start()
        self.pad.handle("run", {"what": "tests"})
        self.assertIn("without having told you a plan", self.pad.handle("chat", {"text": "fix it"})["why"])
        self.assertIsNone(self.pad.handle("chat", {"text": "again"})["why"])

    def test_silence_is_not_spoken_or_logged(self):
        self.start()
        before = len(self.pad.session.log)
        self.assertIsNone(self.pad.handle("react", {"why": "More tests fail than before."})["said"])
        self.assertEqual(len(self.pad.session.log), before)

    def test_only_project_files_can_be_written(self):
        self.start()
        self.pad.handle("save", {"files": {"../../escape.py": "x", "src/new.py": "x", "src/main.py": "print('hi')"}})
        self.assertEqual(list(self.scratch.rglob("escape.py")) + list(self.scratch.rglob("new.py")), [])
        self.assertEqual(self.pad.handle("run", {"what": "src/main.py"})["output"], "hi")

    def test_a_file_that_is_not_text_is_left_out(self):
        self.start()
        self.pad.handle("run", {"what": "src/main.py", "files": {"src/main.py": "open('out.bin', 'wb').write(b'\\xff')"}})
        self.assertTrue((self.pad.session.work / "out.bin").exists())
        self.assertNotIn("out.bin", self.pad.session.files())
        self.assertIn("src/main.py", self.pad.handle("state", {})["files"])

    def test_a_stuck_run_is_stopped(self):
        self.start()
        self.swap(vars(pad), "RUN_SECONDS", 1)
        answer = self.pad.handle("run", {"what": "src/main.py", "files": {"src/main.py": "while True: pass"}})
        self.assertIn("Stopped after 1 seconds", answer["output"])

    def test_code_that_does_not_parse_fails_its_tests(self):
        self.start()
        answer = self.pad.handle("run", {"what": "tests", "files": {"src/lineup.py": "def ("}})
        self.assertIn("SyntaxError", answer["output"])
        self.assertEqual(answer["part"], 1)

    def test_rounds_started_together_get_their_own_folders(self):
        folders = {pad.Session(PROBLEM, "weak").folder for _ in range(3)}
        self.assertEqual(len(folders), 3)

    def test_the_ai_gets_only_the_start_of_long_data(self):
        session = pad.Session(PROBLEM, "weak")
        (session.work / "data/one_line.txt").write_text("x" * 50_000)
        (session.work / "data/many_lines.txt").write_text("row\n" * 5_000)
        self.assertNotIn("x" * 200, session.project_text())
        self.assertNotIn("row\n" * 13, session.project_text())
        self.assertIn("1 lines and 50000 characters in all", session.project_text())

    def test_time_runs_out(self):
        self.start()
        self.pad.session.started -= 3601
        with self.assertRaisesRegex(ValueError, "time is up"):
            self.pad.handle("run", {"what": "tests"})
        self.assertEqual(self.pad.handle("end", {})["summary"], "Fine")

    def test_claude_out_of_reach(self):
        self.start()
        self.swap(os.environ, "PAD_BROKEN", "1")
        self.assertIn("can't be reached", self.pad.handle("chat", {"text": "hi"})["reply"])
        self.assertIn("can't be reached", self.pad.handle("say", {"text": "hi"})["said"])
        self.assertNotIn("reply", self.kinds())
        with self.assertRaises(pad.ClaudeError):
            self.pad.handle("end", {})
        os.environ["PAD_BROKEN"] = "0"
        self.assertEqual(self.pad.handle("end", {})["summary"], "Fine")
        self.assertEqual(self.kinds().count("end"), 1)


class DrillTest(PadCase):
    """Drills run on the same pad, with other rules."""

    def begin(self, skill):
        return self.pad.handle("start", {"drill": skill})

    def say(self, text):
        return self.pad.handle("say", {"text": text})

    def test_a_reading_drill(self):
        state = self.begin("read")
        self.assertEqual((state["drill"], state["part"], state["settled"]), ("read", 0, False))
        self.assertEqual(state["log"][-1], {"t": 0.0, "kind": "say", "who": "Coach", "text": state["ask"]})

        right = self.say("good")
        self.assertEqual((right["said"], right["settled"], right["shown"]), ("Yes.", True, None))
        asked = self.pad.handle("next", {})
        self.assertEqual((asked["part"], asked["settled"], asked["said"]), (1, False, asked["ask"]))

        self.assertFalse(self.say("bad")["settled"])
        self.assertTrue(self.say("good")["settled"])
        self.pad.handle("next", {})
        self.say("bad")
        missed = self.say("bad")
        self.assertTrue(missed["settled"])
        self.assertIn("take_back", missed["shown"])

        result = self.pad.handle("end", {})
        self.assertEqual([r["how"] for r in result["results"]], ["first", "second", "shown"])
        self.assertEqual(result["lesson"]["title"], "Trace first")
        row = self.pad.handle("home", {})["drills"][0]
        self.assertEqual((row["tried"], row["last"]), (1, [1, 3]))
        self.assertNotEqual(row["next"], "library-desk")  # the next one is new

    def test_tests_settle_the_writing_question(self):
        self.begin("scale")
        for _ in range(2):
            self.say("good")
            self.pad.handle("next", {})
        self.assertFalse(self.say("good, it is fast now")["settled"])  # saying so isn't enough
        name = self.pad.session.problem
        code = (pad.DRILLS / name / "private/solution/src/receipts.py").read_text()
        answer = self.pad.handle("run", {"what": "tests", "files": {"src/receipts.py": code}})
        self.assertIn("OK", answer["output"])
        self.assertEqual((answer["settled"], answer["part"]), (True, 2))
        self.pad.handle("next", {})
        result = self.pad.handle("end", {})
        self.assertEqual([r["how"] for r in result["results"]], ["first", "first", "passed", "open"])
        self.assertEqual(result["counts"]["runs"], 1)

    def test_nothing_is_cut_off(self):
        self.begin("read")
        self.pad.session.asked_at -= 600
        self.assertLess(self.pad.handle("save", {})["left"], 0)
        self.assertTrue(self.say("good")["settled"])

    def test_the_answer_can_be_shown_once(self):
        self.begin("read")
        self.assertTrue(self.pad.handle("hint", {})["shown"])
        for action in ("hint", "say"):
            with self.assertRaisesRegex(ValueError, "settled"):
                self.pad.handle(action, {"text": "good"})

    def test_questions_stay_in_order(self):
        self.begin("read")
        with self.assertRaisesRegex(ValueError, "no next question"):
            self.pad.handle("next", {})

    def test_the_ai_never_sees_the_answers(self):
        self.begin("scale")
        self.say("good")
        self.assertIsNone(self.pad.handle("chat", {"text": "make it fast"})["why"])
        asked = self.calls()[-1]
        needs = json.loads((self.pad.session.source / "private/answers.json").read_text())
        for private in (needs[1]["needs"], needs[1]["answer"], "Yes.", "Coach"):
            self.assertNotIn(private, asked["system"] + asked["message"])

    def test_an_answer_is_not_lost_when_claude_is_out_of_reach(self):
        self.begin("read")
        os.environ["PAD_BROKEN"] = "1"
        self.addCleanup(os.environ.pop, "PAD_BROKEN", None)
        with self.assertRaises(pad.ClaudeError):
            self.say("good")
        self.assertEqual(self.pad.session.tries, 0)
        self.assertEqual(self.pad.handle("end", {})["lesson"], None)

    def test_a_drill_does_not_replace_a_running_round(self):
        self.start()
        with self.assertRaisesRegex(ValueError, "a round is still running"):
            self.begin("read")
        self.pad.handle("end", {})
        self.assertEqual(self.begin("read")["drill"], "read")
        self.assertEqual(self.pad.handle("home", {})["live"], "drill")


class RunTestsTest(unittest.TestCase):
    """Each module's result is its own, whatever the other modules do."""

    def test_a_module_is_not_blamed_for_another(self):
        with tempfile.TemporaryDirectory() as scratch:
            src = Path(scratch) / "src"
            src.mkdir()
            ok = "import unittest\nclass T(unittest.TestCase):\n    def test_a(self): pass\n"
            (src / "test_play.py").write_text(ok)
            (src / "test_player.py").write_text("import not_written_yet\n")
            (src / "test_sub.py").write_text(
                "import unittest\nclass T(unittest.TestCase):\n    def test_a(self):\n"
                "        with self.subTest(i=1): self.fail()\n")
            passed = pad.run_tests(scratch, ["test_play", "test_player", "test_sub"])["passed"]
        self.assertEqual(passed, {"test_play": True, "test_player": False, "test_sub": False})


class ServerTest(unittest.TestCase):
    def setUp(self):
        self.pad = pad.Pad()
        self.server = pad.serve(0, self.pad)
        self.port = self.server.server_address[1]
        threading.Thread(target=self.server.serve_forever, daemon=True).start()
        self.addCleanup(self.server.server_close)
        self.addCleanup(self.server.shutdown)

    def ask(self, path="/", data=None, **headers):
        request = urllib.request.Request(f"http://127.0.0.1:{self.port}{path}", data=data, headers=headers)
        try:
            with urllib.request.urlopen(request) as answer:
                return answer.status, answer.read().decode()
        except urllib.error.HTTPError as error:
            with error:
                return error.code, error.read().decode()

    def test_the_page_carries_the_key(self):
        status, page = self.ask()
        self.assertEqual(status, 200)
        self.assertIn(self.pad.key, page)

    def test_requests_need_the_key_and_this_address(self):
        good = {"X-Pad-Key": self.pad.key}
        self.assertEqual(self.ask("/api/home", b"{}", **good)[0], 200)
        self.assertEqual(self.ask("/api/home", b"{}")[0], 403)
        self.assertEqual(self.ask("/api/home", b"{}", **{"X-Pad-Key": "wrong"})[0], 403)
        self.assertEqual(self.ask("/api/home", b"{}", Host="evil.example", **good)[0], 403)
        self.assertEqual(self.ask("/", None, Host="evil.example")[0], 403)
        self.assertEqual(self.ask("/problems/festival-line-up/private/notes.md")[0], 404)

    def test_it_listens_on_this_computer_only(self):
        self.assertEqual(self.server.server_address[0], "127.0.0.1")


if __name__ == "__main__":
    unittest.main()
