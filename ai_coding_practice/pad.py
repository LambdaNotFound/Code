"""The interview pad: a local page for practising AI-assisted coding rounds.

    python3 pad.py            then open the address it prints

It serves web/index.html, runs your code, and asks Claude Code (with the login
you already have) to play two separate roles: the chat assistant you prompt,
and the interviewer, whose instructions are the ai-coding-coach agent. A drill
uses the same page for a few questions on one skill, and there the agent is the
coach. Every session is logged under sessions/, which git ignores.

It listens on this computer only. Because it runs code, it also refuses any
request that doesn't carry the page's own key, so another site open in your
browser can't use it.
"""

import argparse
import json
import os
import re
import secrets
import shutil
import signal
import subprocess
import sys
import tempfile
import threading
import time
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path

HERE = Path(__file__).resolve().parent
PROBLEMS = HERE / "problems"
DRILLS = HERE / "drills"
SESSIONS = HERE / "sessions"
COACH = HERE.parent / ".claude/agents/ai-coding-coach.md"

ASSISTANT = {"weak": ("haiku", "low"), "strong": ("sonnet", "medium")}
INTERVIEWER = ("sonnet", "low")
DEBRIEF = ("opus", "medium")

RUN_SECONDS = 60
OUTPUT_LIMIT = 20_000

ASSISTANT_RULES = """You are the AI assistant in a coding interview pad. The candidate can
chat with you. You see the project's files, but you can't change them or run
anything, and you can't see the interviewer. Answer in the chat, briefly. Put
code in fenced blocks, only the function or lines asked for, with few comments."""

WEAK_RULES = """
This pad copies a real round, where the assistant holds back:
- Do the one thing asked, and stop. Write at most one function per reply.
- Asked to describe or review code, say what it does. If you notice a defect
  nobody mentioned, don't point it out; say that you can't confirm it is
  correct and that running the tests would show more. Never say that code is
  correct or has no bugs.
- Asked for an approach, give the most direct one, and don't volunteer a faster
  one or warn that it will be slow. If asked about speed, answer truthfully.
- Asked to solve the whole task at once, ask which step to start with."""

PAD_RULES = """

# This session: the pad

You are in a mock on the practice page, in character as the interviewer. The
page shows the candidate one line from you at a time, and they answer by
typing. Each message to you holds the problem's private notes, the project as
it is now, the session's log and what just happened.

Reply with only what you say aloud: one or two short sentences, one question at
most, no formatting, no quotation marks. Never reveal a bug, a technique or a
later part. Telling them what to count, trace, compare or look for is a hint,
and hints are only for when the log's last event is "hint". If they say they
are stuck without asking for one, ask what they have looked at so far, or say
that they can ask for a hint, and add nothing else. Don't repeat a question from the log. When nothing needs saying,
reply with the single word SILENT; after a statement from the candidate, always
say something, even just "OK, go on."
"""

DEBRIEF_RULES = """

# This session: the debrief

The mock is over and you are out of character. Grade it from the log alone. The
message holds the private notes, the final project, the hidden test results and
the log, with times as minutes:seconds since the start (0:17 is 17 seconds). Write plain sentences
to the candidate as "you". Cite times only from the log.

Reply with one JSON object and nothing else:
{"summary": "one sentence, under 90 characters",
 "areas": [{"name": "Problem solving", "grade": "Strong|Solid|Weak|Not shown", "why": "two or three sentences with times"},
           {"name": "Code quality", ...}, {"name": "Verification", ...}, {"name": "Communication", ...}],
 "hidden": "what the hidden tests showed, one or two sentences",
 "technique": "the technique this problem was after and how the two larger inputs differ, two to four sentences",
 "replay": "one moment: when, what you did, and what a strong answer would have said or done",
 "keep": "one thing done well, or an empty string",
 "next": {"title": "the one thing to fix, as an instruction", "drill": "a 10 to 15 minute exercise for it",
          "start": "read|scale|none"}}

The pad has two drills. Set start to "read" when the thing to fix is
understanding code they haven't seen, to "scale" when it is the larger inputs,
and to "none" when it is neither.
"""

SKILLS = {
    "read": ("Read unfamiliar code", "Explain a small program, trace one run by hand, and say where a change goes"),
    "scale": ("Find what makes it slow", "Count the work on two data files, name a better approach, write it, and defend it"),
}

DRILL_HELP = [
    "The questions come one at a time, each with a suggested time. The clock turns red when it has passed, but nothing is cut off.",
    "The screen works as in a round: edit, run, and ask the AI as you like. The result shows how often you did.",
]

DRILL_RULES = """

# This session: a drill

You are the coach now, not the interviewer, and you step in after every answer.
Each message holds the project, the log, the question, what a right answer
needs, and the candidate's answer.

Judge that one answer against what it needs. Accept other words, rough numbers,
a different order, and another approach that does the job. Don't ask for points
that the need doesn't list.

Reply with one JSON object and nothing else:
{"right": true or false, "reply": "one or two short sentences to the candidate"}

When it is right, name the point that made it right. When it is wrong on the
first try, say which part holds, then ask one question that leads to what is
missing, without giving it away. When it is wrong on the last try, say what was
missing; the page then shows the answer. If the question says "before you run
it" and the log shows a run of main.py since it was asked, add that they ran it
first. Never mention that you have notes.
"""

LESSON_RULES = """

# This session: the end of a drill

The drill is over. The message holds its questions, how each one went, and the
log. Reply with one JSON object and nothing else:
{"title": "the one habit to take along, as an instruction, under 60 characters",
 "text": "one or two sentences that tie it to what happened in this drill"}

Base it on what they missed. If they missed nothing, name the habit that worked.
Don't praise, and don't grade.
"""

QUIET = "You have gone quiet. Talk me through what you are thinking."
LOST = "(The interviewer can't be reached: {}. Carry on; the clock is running.)"


def clock(seconds):
    return f"{int(seconds) // 60}:{int(seconds) % 60:02d}"


# Running the candidate's code


def run_command(command, folder):
    """Run in its own process group, so a stuck run leaves nothing behind."""
    env = {**os.environ, "PYTHONDONTWRITEBYTECODE": "1", "PYTHONUNBUFFERED": "1"}
    process = subprocess.Popen(
        command, cwd=folder, env=env, text=True, errors="replace", start_new_session=True,
        stdin=subprocess.DEVNULL, stdout=subprocess.PIPE, stderr=subprocess.STDOUT,
    )
    try:
        output, _ = process.communicate(timeout=RUN_SECONDS)
    except subprocess.TimeoutExpired:
        os.killpg(process.pid, signal.SIGKILL)
        output, _ = process.communicate()
        output += f"\nStopped after {RUN_SECONDS} seconds."
    if len(output) > OUTPUT_LIMIT:
        half = OUTPUT_LIMIT // 2
        output = output[:half] + "\n[... output cut ...]\n" + output[-half:]
    return output.replace(str(Path(folder).resolve()) + "/", "").replace(f"{folder}/", "").strip()


RUNNER = """
import json, re, sys, unittest
sys.path.insert(0, "src")
report, *modules = sys.argv[1:]
def module_of(test):
    name = test.id()
    if name.startswith("unittest.loader."):  # the module didn't import
        return name.rsplit(".", 1)[-1]
    holder = re.match(r"\\w+ \\(([\\w.]+)\\)", name)  # a setUpClass or setUpModule error
    return (holder[1] if holder else name).split(".")[0]
passed = {}
suites = []
for module in modules:
    suites.append((module, unittest.defaultTestLoader.loadTestsFromName(module)))
class Result(unittest.TextTestResult):
    pass
runner = unittest.TextTestRunner(stream=sys.stdout, resultclass=Result)
result = runner.run(unittest.TestSuite(suite for _, suite in suites))
broken = {module_of(test) for test, _ in result.failures + result.errors}
for module in modules:
    passed[module] = module not in broken
with open(report, "w") as out:
    json.dump({"passed": passed, "ran": result.testsRun,
               "failed": len(result.failures) + len(result.errors)}, out)
"""


def run_tests(folder, modules):
    """Run test modules, and say for each one whether all of it passed."""
    with tempfile.TemporaryDirectory() as scratch:
        report = Path(scratch) / "report.json"
        output = run_command([sys.executable, "-c", RUNNER, str(report), *modules], folder)
        if report.exists():
            return {"output": output, **json.loads(report.read_text())}
    return {"output": output, "passed": {m: False for m in modules}, "ran": 0, "failed": len(modules)}


# Asking Claude


class ClaudeError(Exception):
    pass


def ask_claude(system, message, model, effort, seconds=120):
    """One question, one answer: no tools, no project settings, nothing kept."""
    command = [
        os.environ.get("PAD_CLAUDE") or shutil.which("claude") or str(Path.home() / ".local/bin/claude"),
        "-p", "--model", model, "--effort", effort, "--tools", "", "--safe-mode",
        "--strict-mcp-config", "--no-session-persistence", "--output-format", "json",
        "--system-prompt", system,
    ]
    try:
        done = subprocess.run(
            command, input=message, capture_output=True, text=True, timeout=seconds, cwd=tempfile.gettempdir(),
        )
        answer = json.loads(done.stdout[done.stdout.index("{"):])
    except FileNotFoundError:
        raise ClaudeError("the claude command isn't installed")
    except subprocess.TimeoutExpired:
        raise ClaudeError(f"no answer after {seconds} seconds")
    except ValueError:
        raise ClaudeError((done.stderr or done.stdout).strip()[-200:] or "no answer")
    if answer.get("is_error"):
        raise ClaudeError(str(answer.get("result"))[:200])
    return answer["result"].strip()


def ask_for_json(system, message, model, effort, seconds=120):
    """Like ask_claude, for prompts that ask for one JSON object."""
    text = ask_claude(system, message, model, effort, seconds)
    try:
        return json.loads(text[text.index("{") : text.rindex("}") + 1])
    except ValueError:
        raise ClaudeError("the answer came back in the wrong form")


def coach_prompt():
    """The agent's own text, without its frontmatter."""
    return COACH.read_text().split("---", 2)[2].strip()


# A session


class Session:
    """A full round on one problem."""

    speaker = "Interviewer"

    def __init__(self, problem, assistant, now=time.time):
        self.now = now
        self.problem = problem
        self.label = problem
        self.source, self.about = self.load()
        self.assistant = assistant
        self.started = now()
        self.part = 0
        self.opened = []
        self.log = []
        self.last_run = None
        self.debrief = None
        self.lock = threading.RLock()
        self.speaking = threading.Lock()
        self.folder = self.new_folder()
        self.work = self.folder / "work"
        shutil.copytree(self.source / "starter", self.work)
        self.note("start", problem=problem, assistant=assistant)
        self.say_line(self.about["opener"])

    def load(self):
        """The problem's folder, and what its JSON file says."""
        source = PROBLEMS / self.problem
        return source, json.loads((source / "problem.json").read_text())

    def new_folder(self):
        """Named by time. Rounds started in the same second get a suffix."""
        stamp = time.strftime("%Y-%m-%d-%H%M%S")
        for suffix in ["", *(f"-{n}" for n in range(2, 100))]:
            folder = SESSIONS / f"{stamp}{suffix}-{self.label}"
            try:
                folder.mkdir(parents=True)
                return folder
            except FileExistsError:
                pass
        raise OSError("couldn't make a folder for this round")

    def elapsed(self):
        return self.now() - self.started

    def left(self):
        return max(0, self.about["minutes"] * 60 - self.elapsed())

    def time_is_up(self):
        return self.left() <= 0

    def note(self, kind, **details):
        with self.lock:
            event = {"t": round(self.elapsed(), 1), "kind": kind, **details}
            self.log.append(event)
            with open(self.folder / "log.jsonl", "a") as out:
                out.write(json.dumps(event) + "\n")
            return event

    def files(self):
        paths = sorted(p for p in self.work.rglob("*") if p.is_file() and "__pycache__" not in p.parts)
        texts = {}
        for p in paths:
            try:
                texts[str(p.relative_to(self.work))] = p.read_text()
            except UnicodeDecodeError:  # a file the candidate's code wrote; the page shows only text
                pass
        return texts

    def save(self, changed):
        """Write edited files. Only files that are already in the project."""
        with self.lock:
            known = self.files()
            for name, text in (changed or {}).items():
                if name not in known or not isinstance(text, str) or known[name] == text:
                    continue
                (self.work / name).write_text(text)
                before, after = known[name].splitlines(), text.splitlines()
                added = len([line for line in after if line not in before])
                self.note("edit", file=name, lines_added=added)
                self.move_to(1)

    def move_to(self, part):
        """Parts only move forward. The last one adds its files."""
        with self.lock:
            if part <= self.part or part >= len(self.about["parts"]):
                return False
            self.part = part
            self.note("part", name=self.about["parts"][part]["name"])
            if part == len(self.about["parts"]) - 1:
                before = set(self.files())
                shutil.copytree(self.source / "later", self.work, dirs_exist_ok=True)
                self.opened = sorted(set(self.files()) - before)
            return True

    def tests(self):
        return [m for part in self.about["parts"] for m in part["tests"] if (self.work / f"src/{m}.py").exists()]

    def run(self, what):
        """Run a file or all tests. Returns output, and why to speak, if at all."""
        self.move_to(1)
        part = self.part
        if what != "tests":
            name = what if what in self.files() and what.endswith(".py") else "src/main.py"
            if Path(name).name.startswith("test_"):
                result = run_tests(self.work, [Path(name).stem])
            else:
                output = run_command([sys.executable, name], self.work)
                self.note("run", what=name, output=output[-600:])
                return output, None
            self.note("run", what=name, ran=result["ran"], failed=result["failed"])
            return result["output"], None

        result = run_tests(self.work, self.tests())
        self.note("run", what="all tests", ran=result["ran"], failed=result["failed"],
                  failing=[m for m, ok in result["passed"].items() if not ok])
        needed = [m for p in self.about["parts"][: part + 1] for m in p["tests"]]
        parts = self.about["parts"]
        if part >= 1 and all(result["passed"].get(m) for m in needed):
            if part + 1 < len(parts):
                self.move_to(part + 1)
                why = f"The tests for '{parts[part]['name']}' pass now, so '{parts[part + 1]['name']}' is open."
                if parts[part + 1].get("opens"):
                    self.say_line(parts[part + 1]["opens"])
                    return result["output"], None
                return result["output"], why + " Ask one question about what they just did, then point them to the next part."
            return result["output"], "Every test passes, the last part included. Ask for the cost of their approach, or a follow-up from the notes."
        before, self.last_run = self.last_run, (part, result["failed"])
        if before is None or before[0] != part:
            return result["output"], "First test run of this part, with failures. Ask what they think is wrong, if they haven't said."
        if result["failed"] > before[1]:
            return result["output"], "More tests fail than on the run before."
        return result["output"], None

    def project_text(self):
        """The files, with long data files cut to their start."""
        blocks = []
        for name, text in self.files().items():
            lines = text.splitlines()
            if not name.endswith(".py") and (len(lines) > 12 or len(text) > 2000):
                start = "\n".join(line[:160] for line in lines[:12])
                text = f"{start}\n[... {len(lines)} lines and {len(text)} characters in all]"
            blocks.append(f"=== {name}\n{text}")
        return "\n\n".join(blocks)

    def log_text(self):
        lines = []
        for event in self.log:
            extra = {k: v for k, v in event.items() if k not in ("t", "kind")}
            lines.append(f"{clock(event['t'])} {event['kind']} {json.dumps(extra, ensure_ascii=False)}")
        return "\n".join(lines)

    def chat(self, text):
        """The candidate prompts the assistant."""
        planned = any(e["kind"] == "say" and e["who"] == "You" and e["t"] >= self.part_started() for e in self.log)
        asked = any(e["kind"] == "prompt" and e["t"] >= self.part_started() for e in self.log)
        self.note("prompt", text=text)
        turns = [f"{'Candidate' if e['kind'] == 'prompt' else 'You'}: {e['text']}"
                 for e in self.log if e["kind"] in ("prompt", "reply")]
        message = f"The project now:\n\n{self.project_text()}\n\nThe chat so far:\n\n" + "\n\n".join(turns)
        rules = ASSISTANT_RULES + (WEAK_RULES if self.assistant == "weak" else "")
        try:
            reply = ask_claude(rules, message + "\n\nWrite your next reply.", *ASSISTANT[self.assistant])
        except ClaudeError as error:
            return f"(The assistant can't be reached: {error}.)", None
        self.note("reply", text=reply)
        why = None
        if self.part >= 1 and not planned and not asked:
            why = ("They prompted the assistant in this part without having told you a plan. If the prompt asks "
                   "for code or a fix, ask for the plan. If it only asks what something does, stay SILENT.")
        return reply, why

    def part_started(self):
        return max([e["t"] for e in self.log if e["kind"] == "part"], default=0)

    def say_line(self, text):
        self.note("say", who=self.speaker, text=text)
        return text

    def hear(self, text):
        """The candidate says something. Returns what the interviewer answers."""
        self.note("say", who="You", text=text)
        return self.interviewer("The candidate said the last line in the log. Answer it.")

    def help(self):
        self.note("hint")
        return self.interviewer("The candidate asked for a hint. Say that you will note it, and give one direction for the part they are in.")

    def interviewer(self, happened):
        """What the interviewer says next, or None."""
        part = self.about["parts"][self.part]
        with self.speaking:
            message = (
                f"PRIVATE NOTES\n{(self.source / 'private/notes.md').read_text()}\n\n"
                f"THE PROJECT NOW\n{self.project_text()}\n\nTHE LOG\n{self.log_text()}\n\n"
                f"Time used: {clock(self.elapsed())} of {self.about['minutes']}:00. "
                f"Part: {part['name']} ({part['minutes']} minutes planned, began at {clock(self.part_started())}).\n\n"
                f"WHAT JUST HAPPENED\n{happened}"
            )
            try:
                line = ask_claude(coach_prompt() + PAD_RULES, message, *INTERVIEWER)
            except ClaudeError as error:
                return LOST.format(error)
            if line.strip(" .\"'").upper() == "SILENT":
                return None
            return self.say_line(line)

    def finish(self):
        """Run the hidden tests, grade the log, and keep both."""
        with self.speaking:
            if self.debrief:
                return self.debrief
            if not any(e["kind"] == "end" for e in self.log):
                self.note("end", part=self.about["parts"][self.part]["name"])
            with tempfile.TemporaryDirectory() as scratch:
                folder = Path(scratch) / "work"
                shutil.copytree(self.work, folder)
                shutil.copytree(self.source / "later", folder, dirs_exist_ok=True)
                shutil.copy(self.source / "private/test_hidden.py", folder / "src")
                scale = self.about["parts"][-1]["tests"]
                hidden = run_tests(folder, ["test_hidden"] + scale)
            message = (
                f"PRIVATE NOTES\n{(self.source / 'private/notes.md').read_text()}\n\n"
                f"THE FINAL PROJECT\n{self.project_text()}\n\n"
                f"HIDDEN TESTS, PLUS THE LAST PART'S TESTS\n{hidden['output'][-5000:]}\n\n"
                f"TIME USED: {int(self.log_end()) // 60} minutes {int(self.log_end()) % 60} seconds of {self.about['minutes']} minutes\n\n"
                f"THE LOG (reached part: {self.about['parts'][self.part]['name']}, assistant: {self.assistant})\n{self.log_text()}"
            )
            self.debrief = ask_for_json(coach_prompt() + DEBRIEF_RULES, message, *DEBRIEF, seconds=300)
            self.debrief.update(log=self.log, title=self.about["title"], seconds=self.log_end())
            (self.folder / "debrief.json").write_text(json.dumps(self.debrief, indent=1))
            return self.debrief

    def log_end(self):
        return max(e["t"] for e in self.log if e["kind"] == "end")

    def state(self):
        return {
            "problem": self.problem, "title": self.about["title"], "instructions": self.about["instructions"],
            "parts": [{"name": p["name"], "minutes": p["minutes"]} for p in self.about["parts"]],
            "part": self.part, "left": self.left(), "files": self.files(), "opened": self.opened,
            "assistant": self.assistant, "log": self.log, "ended": any(e["kind"] == "end" for e in self.log),
        }


class Drill(Session):
    """A few questions on a small piece of code, judged one at a time.

    A question is settled by a right answer, by passing tests if it has any, or
    by showing the answer, which also happens after the second miss.
    """

    speaker = "Coach"

    def __init__(self, name, assistant, now=time.time):
        self.results = []
        self.tries = 0
        self.settled = False
        self.asked_at = now()
        self.shown = None  # an answer the page hasn't displayed yet
        super().__init__(name, assistant, now)
        self.answers = json.loads((self.source / "private/answers.json").read_text())

    def load(self):
        self.label = f"drill-{self.problem}"
        source = DRILLS / self.problem
        about = json.loads((source / "drill.json").read_text())
        about["instructions"] = about["instructions"] + DRILL_HELP
        about["minutes"] = sum(part["minutes"] for part in about["parts"])
        about["opener"] = about["parts"][0]["ask"]
        return source, about

    def question(self):
        return self.about["parts"][self.part]

    def left(self):
        """Seconds of the question's suggested time. Below zero once it has passed."""
        return self.question()["minutes"] * 60 - (self.now() - self.asked_at)

    def time_is_up(self):
        return False

    def move_to(self, part):
        """Edits and runs don't move a drill on. Only next_question does."""
        return False

    def chat(self, text):
        return super().chat(text)[0], None

    def run(self, what):
        if what == "tests" and not self.tests():
            what = "src/main.py"
        if what != "tests":
            return super().run(what)
        result = run_tests(self.work, self.tests())
        self.note("run", what="all tests", ran=result["ran"], failed=result["failed"])
        if self.question()["tests"] and not self.settled and all(result["passed"].values()):
            self.settle("passed")
            self.say_line("Every test passes, both data files included.")
        return result["output"], None

    def hear(self, text):
        """Judge an answer. Nothing is logged or counted when Claude can't be reached."""
        question = self.question()
        with self.speaking:
            if self.settled:
                raise ValueError("this question is settled")
            last = "This is their last try." if self.tries else "This is their first try."
            if question["tests"]:
                last = "The tests decide this question, so set right to false. Reply to what they say, with one direction if they ask for it."
            message = (
                f"THE PROJECT NOW\n{self.project_text()}\n\nTHE LOG\n{self.log_text()}\n\n"
                f"THE QUESTION\n{question['ask']}\n\nWHAT A RIGHT ANSWER NEEDS\n{self.answers[self.part]['needs']}\n\n"
                f"THE CANDIDATE'S ANSWER\n{text}\n\n{last}"
            )
            verdict = ask_for_json(coach_prompt() + DRILL_RULES, message, *INTERVIEWER)
            self.note("say", who="You", text=text)
            self.say_line(str(verdict.get("reply", "")))
            if not question["tests"]:
                self.tries += 1
                if verdict.get("right") is True:
                    self.settle("first" if self.tries == 1 else "second")
                elif self.tries == 2:
                    self.show_answer()
            return self.log_line()

    def help(self):
        if self.settled:
            raise ValueError("this question is settled")
        self.show_answer()

    def show_answer(self):
        self.shown = self.answers[self.part]["answer"]
        self.note("answer", text=self.shown)
        self.settle("shown")

    def settle(self, how):
        self.results.append({"how": how, "seconds": round(self.now() - self.asked_at)})
        self.settled = True

    def log_line(self):
        """The coach's last line."""
        return [e["text"] for e in self.log if e["kind"] == "say" and e["who"] == self.speaker][-1]

    def next_question(self):
        if not self.settled or self.part + 1 == len(self.about["parts"]):
            raise ValueError("there is no next question yet")
        self.part += 1
        self.tries, self.settled, self.asked_at = 0, False, self.now()
        self.note("part", name=self.question()["name"])
        return self.say_line(self.question()["ask"])

    def finish(self):
        """What happened with each question, and one lesson. No grade."""
        with self.speaking:
            if self.debrief:
                return self.debrief
            self.note("end", part=self.question()["name"])
            results = []
            for index, part in enumerate(self.about["parts"]):
                how = self.results[index] if index < len(self.results) else {"how": "open", "seconds": None}
                results.append({"name": part["name"], "minutes": part["minutes"], **how, "answer": self.answers[index]["answer"]})
            lesson = None
            if self.results:
                told = "\n".join(f"{p['ask']} -> {r['how']}" for p, r in zip(self.about["parts"], results))
                try:
                    lesson = ask_for_json(
                        coach_prompt() + LESSON_RULES, f"THE QUESTIONS\n{told}\n\nTHE LOG\n{self.log_text()}", *INTERVIEWER)
                except ClaudeError:
                    pass  # the result is still worth showing
            kinds = [event["kind"] for event in self.log]
            self.debrief = {
                "drill": self.about["skill"], "title": self.about["title"], "results": results, "lesson": lesson,
                "seconds": self.log_end(), "counts": {"prompts": kinds.count("prompt"), "copies": kinds.count("copy"), "runs": kinds.count("run")},
            }
            (self.folder / "drill.json").write_text(json.dumps(self.debrief, indent=1))
            return self.debrief

    def state(self):
        return {**super().state(), "drill": self.about["skill"], **self.progress()}

    def progress(self):
        """What the page needs after every action."""
        shown, self.shown = self.shown, None
        return {"settled": self.settled, "ask": self.question()["ask"], "shown": shown}


# The web server


class Pad:
    """One session at a time, and the key its page has to send."""

    def __init__(self):
        self.key = secrets.token_urlsafe(24)
        self.session = None

    def home(self):
        problems = []
        for folder in sorted(PROBLEMS.iterdir()):
            about = json.loads((folder / "problem.json").read_text())
            tried = len(list(SESSIONS.glob(f"*-{folder.name}")))
            problems.append({"id": folder.name, "tried": tried, **{k: about[k] for k in ("title", "summary", "minutes")}})
        past = []
        for path in sorted(SESSIONS.glob("*/debrief.json"), reverse=True):
            debrief = json.loads(path.read_text())
            past.append({"id": path.parent.name, "date": path.parent.name[:10], "title": debrief["title"],
                         "summary": debrief["summary"], "next": debrief["next"]["title"]})
        live = self.session and not self.session.debrief and ("drill" if isinstance(self.session, Drill) else "round")
        return {"problems": problems, "drills": self.drills(), "past": past, "live": live or None}

    def drills(self):
        """One row for each skill. Start gives the exercise tried least."""
        rows = []
        for skill, (title, summary) in SKILLS.items():
            exercises = []
            for folder in DRILLS.iterdir():
                about = json.loads((folder / "drill.json").read_text())
                if about["skill"] == skill:
                    tried = len(list(SESSIONS.glob(f"*-drill-{folder.name}")))
                    minutes = sum(part["minutes"] for part in about["parts"])
                    exercises.append((tried, about["order"], folder.name, minutes))
            past = [json.loads(path.read_text()) for path in sorted(SESSIONS.glob("*-drill-*/drill.json"))]
            last = next((record["results"] for record in reversed(past) if record["drill"] == skill), None)
            rows.append({
                "id": skill, "title": title, "summary": summary, "next": min(exercises)[2], "minutes": min(exercises)[3],
                "tried": sum(1 for tried, *_ in exercises if tried), "of": len(exercises),
                "last": last and [sum(r["how"] in ("first", "passed") for r in last), len(last)],
            })
        return rows

    def handle(self, action, body):
        if action == "home":
            return self.home()
        if action == "past":
            name = Path(str(body.get("id"))).name
            return json.loads((SESSIONS / name / "debrief.json").read_text())
        if action == "start" and "drill" in body:
            exercises = {row["id"]: row["next"] for row in self.drills()}
            if body["drill"] not in exercises:
                raise ValueError("no such drill")
            running = self.session
            if running and not isinstance(running, Drill) and not running.debrief and not running.time_is_up():
                raise ValueError("a round is still running: go back to it, or end it first")
            self.session = Drill(exercises[body["drill"]], "strong" if body.get("assistant") == "strong" else "weak")
            return self.session.state()
        if action == "start":
            if body.get("problem") not in {p["id"] for p in self.home()["problems"]}:
                raise ValueError("no such problem")
            self.session = Session(body["problem"], "strong" if body.get("assistant") == "strong" else "weak")
            return self.session.state()

        session = self.session
        if not session:
            raise ValueError("no session is running")
        if action == "state":
            return session.state()
        if action == "end":
            session.save(body.get("files"))
            return session.finish()
        if session.time_is_up():
            raise ValueError("time is up")

        session.save(body.get("files"))
        said = None
        why = None
        answer = {}
        if action == "run":
            lines = len(session.log)
            answer["output"], why = session.run(str(body.get("what", "tests")))
            said = next((e["text"] for e in session.log[lines:] if e["kind"] == "say"), None)
        elif action == "chat":
            answer["reply"], why = session.chat(str(body["text"])[:6000])
        elif action == "say":
            said = session.hear(str(body["text"])[:6000])
        elif action == "hint":
            said = session.help()
        elif action == "next" and isinstance(session, Drill):
            said = session.next_question()
        elif action == "copied":
            session.note("copy", chars=int(body.get("chars", 0)), starts=str(body.get("starts", ""))[:80])
            why = "They copied code from the assistant's last reply. Pick one line in it that carries the idea and ask about it."
        elif action == "pasted":
            session.note("paste", file=str(body.get("file"))[:80], chars=int(body.get("chars", 0)))
        elif action == "quiet":
            session.note("quiet")
            said = session.say_line(QUIET)
        elif action == "react":
            said = session.interviewer(str(body["why"])[:400])
        elif action != "save":
            raise ValueError("unknown action")
        answer.update(said=said, why=why, part=session.part, left=session.left())
        if isinstance(session, Drill):
            answer.update(session.progress(), why=None)
        if action == "run":
            answer.update(files=session.files(), opened=session.opened)
        return answer


def make_handler(pad, port):
    hosts = {f"127.0.0.1:{port}", f"localhost:{port}"}

    class Handler(BaseHTTPRequestHandler):
        def reply(self, status, kind, data):
            self.send_response(status)
            self.send_header("Content-Type", kind)
            self.send_header("Content-Length", str(len(data)))
            self.send_header("Cache-Control", "no-store")
            self.send_header("X-Frame-Options", "DENY")
            self.end_headers()
            self.wfile.write(data)

        def send_json(self, status, value):
            self.reply(status, "application/json", json.dumps(value).encode())

        def do_GET(self):
            if self.headers.get("Host") not in hosts:
                return self.send_json(403, {"error": "wrong address"})
            if self.path.split("?")[0] != "/":
                return self.send_json(404, {"error": "not found"})
            page = (HERE / "web/index.html").read_text().replace("PAD_KEY", pad.key)
            self.reply(200, "text/html; charset=utf-8", page.encode())

        def do_POST(self):
            if self.headers.get("Host") not in hosts or not secrets.compare_digest(
                self.headers.get("X-Pad-Key", ""), pad.key
            ):
                return self.send_json(403, {"error": "reload the page"})
            try:
                body = json.loads(self.rfile.read(int(self.headers.get("Content-Length", 0))) or b"{}")
                self.send_json(200, pad.handle(self.path.rsplit("/", 1)[-1], body))
            except ClaudeError as error:
                self.send_json(502, {"error": f"Claude: {error}"})
            except (ValueError, KeyError, OSError) as error:
                self.send_json(400, {"error": str(error)})

        def log_message(self, *_):
            pass

    return Handler


def serve(port, pad=None):
    server = ThreadingHTTPServer(("127.0.0.1", port), BaseHTTPRequestHandler)
    server.RequestHandlerClass = make_handler(pad or Pad(), server.server_address[1])
    server.daemon_threads = True
    return server


def main():
    options = argparse.ArgumentParser(description="The interview pad")
    options.add_argument("--port", type=int, default=8790)
    port = options.parse_args().port
    SESSIONS.mkdir(exist_ok=True)
    server = serve(port)
    print(f"Interview pad: http://127.0.0.1:{port}  (Ctrl+C stops it)", flush=True)
    try:
        server.serve_forever()
    except KeyboardInterrupt:
        print()


if __name__ == "__main__":
    main()
