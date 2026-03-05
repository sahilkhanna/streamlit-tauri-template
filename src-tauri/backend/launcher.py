import json
import pathlib
import subprocess
import sys

ROOT = pathlib.Path(__file__).resolve().parents[1]

manifest_path = ROOT / "backend" / "app.manifest.json"

with open(manifest_path) as f:
    config = json.load(f)

entrypoint = ROOT / config["entrypoint"]

port = sys.argv[1]

cmd = [
    sys.executable,
    "-m",
    "streamlit",
    "run",
    str(entrypoint),
    "--server.port",
    str(port),
    "--server.headless",
    "true",
]

print("Starting Streamlit:", " ".join(cmd), flush=True)

subprocess.run(cmd)