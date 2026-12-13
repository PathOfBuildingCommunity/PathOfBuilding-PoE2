"""Regenerate the data-driven pages of docs-AI from src/Data.

Usage (from the repo root):  python docs-AI/_generator/generate.py

Pipeline:
  extract.py  parses src/Data/** and src/TreeData/1_0/tree.lua  -> data.json
  render.py   renders markdown tables from data.json             -> docs-AI/**

Only generated pages are (re)written: equipment/<group>/<category>.md, gems/<type>.md,
gems/support.md, mods/<pool>.md (except mods/README.md), uniques/README.md, classes/README.md.
Hand-written pages (README.md files of docs-AI, equipment, gems, mods, and everything
under project/) are never touched.
"""
import subprocess
import sys
import tempfile
from pathlib import Path

HERE = Path(__file__).resolve().parent
DOCS = HERE.parent
ROOT = DOCS.parent


def main() -> int:
    with tempfile.TemporaryDirectory() as tmp:
        data = Path(tmp) / "data.json"
        subprocess.run([sys.executable, str(HERE / "extract.py"), str(ROOT), str(data)], check=True)
        subprocess.run([sys.executable, str(HERE / "render.py"), str(data), str(DOCS), str(ROOT)], check=True)
    print("docs-AI regenerated. Review with: git diff -- docs-AI")
    return 0


if __name__ == "__main__":
    sys.exit(main())
