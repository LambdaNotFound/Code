# Python solutions

Needs Python 3.10 or newer and pytest. A system-managed Python won't let you install packages globally, so use a virtual environment, created once from this folder:

```bash
python3 --version          # must be 3.10 or newer
python3 -m venv venv       # create the virtual environment
source venv/bin/activate   # activate it, in every new terminal
pip install pytest
pytest                     # run all tests
```

The prompt shows `(venv)` while it is active; `deactivate` leaves it. [CLAUDE.md](CLAUDE.md) has the layout, the import rules and the test conventions.
