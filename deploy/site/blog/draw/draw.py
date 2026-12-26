"""python draw.py <article folder> [name]: runs drawings/<name>.py (all of them without a name) and exports the SVG files."""
import glob, os, subprocess, sys

here = os.path.dirname(os.path.abspath(__file__))
folder = os.path.abspath(os.path.join(sys.argv[1], "drawings"))
names = sys.argv[2:] or sorted(os.path.basename(p)[:-3] for p in glob.glob(os.path.join(folder, "*.py")))
env = dict(os.environ, DRAW_OUT=folder, PYTHONPATH=here, PYTHONDONTWRITEBYTECODE="1", PYTHONUTF8="1")
for n in names:
    subprocess.run([sys.executable, os.path.join(folder, n + ".py")], check=True, env=env)
subprocess.run(["node", os.path.join(here, "export.mjs"), folder, *names], check=True)
