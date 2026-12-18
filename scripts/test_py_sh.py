"""Tests for scripts/py.sh and .claude/hooks/run.sh against the shared resolver cases (rule R4).

Run: scripts/py.sh -m unittest scripts/test_py_sh.py

Each test puts stand-in interpreters (small sh scripts) first on PATH. A stand-in answers the probe
with its own path or a reason, and otherwise prints "ran" and its arguments, so a test sees which
candidate py.sh chose without a real Python. Case ids follow .work/setup-1-0/resolver-cases.json.
"""
import json
import os
import shutil
import subprocess
import tempfile
import unittest

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
PY_SH = os.path.join(ROOT, "scripts", "py.sh")
RUN_SH = os.path.join(ROOT, ".claude", "hooks", "run.sh")
SH = shutil.which("sh")
NAMES = ("python", "python3", "py", "uv")


def tools_dir(tmp):
    """A folder with `cat` and no Python, so PATH holds only the stand-ins and the tools run.sh needs."""
    cat = shutil.which("cat")
    d = os.path.dirname(cat)
    if not any(n.startswith(NAMES) for n in os.listdir(d)):
        return d
    own = os.path.join(tmp, "tools")
    os.makedirs(own)
    shutil.copy(cat, own)
    return own


def write(path, body):
    with open(path, "w", encoding="utf-8", newline="\n") as f:
        f.write("#!/bin/sh\n" + body + "\n")
    os.chmod(path, 0o755)


def good(path):
    write(path, 'if [ "$1" = -I ]; then echo "$0"; exit 0; fi\necho "ran $0 $*"')


def bad(path, reason):
    write(path, f'if [ "$1" = -I ]; then echo "{reason}"; exit 1; fi\necho "ran $0 $*"')


def launcher(d, versions):
    """A `py` stand-in: `py -X ...` runs d/py<X> when it exists, as the Windows launcher picks a version."""
    for flag, make in versions.items():
        make(os.path.join(d, "py" + flag))
    write(os.path.join(d, "py"), 'f="${0%/*}/py$1"\nshift\n[ -f "$f" ] && exec "$f" "$@"\necho "No suitable Python runtime found" >&2\nexit 103')


class PySh(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.mkdtemp()
        self.bin = os.path.join(self.tmp, "bin")
        os.makedirs(self.bin)
        self.cache = os.path.join(self.tmp, "python-path").replace("\\", "/")
        self.path = self.bin + os.pathsep + tools_dir(self.tmp)

    def tearDown(self):
        shutil.rmtree(self.tmp)

    def run_py_sh(self, *args, path=None):
        env = {"PATH": path or self.path, "PY_SH_CACHE": self.cache, "PY_SH_TRACE": "1",
               "LOCALAPPDATA": self.tmp, "ProgramFiles": self.tmp, "SystemRoot": os.environ.get("SystemRoot", "")}
        return subprocess.run([SH, PY_SH, *args], env=env, capture_output=True, text=True, timeout=60)

    def test_py_launcher_newest_without_packages(self):
        # py -3 picks an empty 3.15. The complete 3.13 comes first, and py -3 never runs.
        launcher(self.bin, {"-3": lambda p: bad(p, "3.15: tomllib missing"), "-3.13": good})
        r = self.run_py_sh("x.py")
        self.assertEqual(r.returncode, 0, r.stderr)
        self.assertIn("ran", r.stdout)
        self.assertIn("py-3.13", r.stdout)

    def test_newest_empty_is_skipped_with_the_module_named(self):
        launcher(self.bin, {"-3.13": lambda p: bad(p, "3.15: tomllib missing")})
        good(os.path.join(self.bin, "python3"))
        r = self.run_py_sh("x.py")
        self.assertEqual(r.returncode, 0, r.stderr)
        self.assertIn("/python3 x.py", r.stdout)
        self.assertIn("3.15: tomllib missing", r.stderr)

    def test_python_only_too_new_and_too_old(self):
        bad(os.path.join(self.bin, "python"), "3.8: too old")
        launcher(self.bin, {"-3": lambda p: bad(p, "3.14: tomllib missing")})
        r = self.run_py_sh("x.py", path=self.path + os.pathsep + "/none-uv")
        self.assertEqual(r.returncode, 127)
        self.assertIn("3.8: too old", r.stderr)
        self.assertIn("3.14: tomllib missing", r.stderr)
        self.assertIn("Python 3.13", r.stderr)

    def test_python_app_alias_only(self):
        alias = os.path.join(self.tmp, "WindowsApps")
        os.makedirs(alias)
        good(os.path.join(alias, "python3"))
        good(os.path.join(alias, "python"))
        r = self.run_py_sh("x.py", path=alias + os.pathsep + tools_dir(self.tmp))
        self.assertEqual(r.returncode, 127)
        self.assertIn("app execution alias", r.stderr)
        self.assertNotIn("ran", r.stdout)

    def test_the_last_interpreter_is_tried_first_and_remembered(self):
        good(os.path.join(self.bin, "python3"))
        r = self.run_py_sh("x.py")
        self.assertEqual(r.returncode, 0, r.stderr)
        with open(self.cache, encoding="utf-8") as f:
            remembered = f.read().strip()
        self.assertTrue(remembered.endswith("/python3"), remembered)
        other = os.path.join(self.tmp, "kept")
        os.makedirs(other)
        good(os.path.join(other, "python3.13"))
        with open(self.cache, "w", encoding="utf-8") as f:
            f.write(os.path.join(other, "python3.13").replace("\\", "/") + "\n")
        r = self.run_py_sh("x.py")
        self.assertIn("kept/python3.13 x.py", r.stdout)

    def test_a_stale_remembered_path_is_passed_over(self):
        with open(self.cache, "w", encoding="utf-8") as f:
            f.write(self.tmp.replace("\\", "/") + "/gone/python.exe\n")
        good(os.path.join(self.bin, "python3"))
        r = self.run_py_sh("x.py")
        self.assertEqual(r.returncode, 0, r.stderr)
        self.assertIn("/python3 x.py", r.stdout)

    def test_at_most_eight_candidates_run(self):
        for v in ("3.13", "3.12", "3.11"):
            bad(os.path.join(self.bin, "python" + v), v + ": sqlite3 missing")
        launcher(self.bin, {f: (lambda p, f=f: bad(p, f + ": sqlite3 missing")) for f in ("-3.13", "-3.12", "-3.11", "-3")})
        bad(os.path.join(self.bin, "python3"), "3.10: too old")
        bad(os.path.join(self.tmp, "kept"), "3.9: too old")
        with open(self.cache, "w", encoding="utf-8") as f:
            f.write(os.path.join(self.tmp, "kept").replace("\\", "/") + "\n")
        good(os.path.join(self.bin, "python"))
        r = self.run_py_sh("x.py", path=self.path + os.pathsep + "/none-uv")
        self.assertEqual(r.returncode, 127, r.stdout)
        self.assertEqual(r.stderr.count("missing") + r.stderr.count("too old"), 8, r.stderr)
        self.assertNotIn("-3: ", r.stderr)

    def test_no_arguments_is_refused(self):
        r = self.run_py_sh()
        self.assertEqual(r.returncode, 2)


class RunSh(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.mkdtemp()
        self.bin = os.path.join(self.tmp, "bin")
        os.makedirs(self.bin)
        self.cache = os.path.join(self.tmp, "python-path").replace("\\", "/")

    def tearDown(self):
        shutil.rmtree(self.tmp)

    def hook(self, path):
        env = {"PATH": path, "PY_SH_CACHE": self.cache, "SystemRoot": os.environ.get("SystemRoot", "")}
        return subprocess.run([SH, RUN_SH, "stop_check"], input=json.dumps({}), env=env,
                              capture_output=True, text=True, timeout=60)

    def test_a_hook_uses_the_remembered_interpreter(self):
        good(os.path.join(self.bin, "python3.13"))
        with open(self.cache, "w", encoding="utf-8") as f:
            f.write(os.path.join(self.bin, "python3.13").replace("\\", "/") + "\n")
        launcher(self.bin, {"-3": good})
        r = self.hook(self.bin + os.pathsep + tools_dir(self.tmp))
        self.assertIn("python3.13 -X utf8", r.stdout)

    def test_a_hook_takes_py_minus_3_last_and_never_the_alias(self):
        alias = os.path.join(self.tmp, "WindowsApps")
        os.makedirs(alias)
        good(os.path.join(alias, "python3"))
        launcher(self.bin, {"-3": good})
        r = self.hook(alias + os.pathsep + self.bin + os.pathsep + tools_dir(self.tmp))
        self.assertIn("py-3 -X utf8", r.stdout)
        good(os.path.join(self.bin, "python"))
        r = self.hook(alias + os.pathsep + self.bin + os.pathsep + tools_dir(self.tmp))
        self.assertIn("/python -X utf8", r.stdout)


if __name__ == "__main__":
    unittest.main()
