"""Generate reproducible parse cases and optionally compare them to the locked PHP package.

Run composer install in conformance/php first. From the repository root run
python3 -B conformance/differential.py --seed 12 --count 2000 --compare
Add --go /path/to/laravel-go-css-parser to check the twin too.
Without --compare the cases go to standard output. No fixture files are changed.
"""
import argparse
import json
import os
from pathlib import Path
import shutil
import subprocess
import tempfile

import vocab


def generate(seed, count):
    r = vocab.r
    r.seed(seed)
    for i in range(count):
        css = vocab.stylesheet()
        if r.random() < 0.5:
            css = vocab.corrupt(css)
        # Keep the random corpus in the shared UTF-8 domain. The separate
        # differences group exercises charset handling and PHP namespace errors.
        css = css.encode("ascii", "replace").decode().replace("\\", "_")
        css = css.replace("@charset", "@x").replace("@namespace", "@y")
        yield {"id": f"random-{seed}-{i}", "op": "parse", "css": css,
               "settings": {"lenient": r.random() >= 0.25}}


def compare(cases, go):
    root = Path(__file__).resolve().parent
    with tempfile.TemporaryDirectory() as directory:
        work = Path(directory)
        (work / "php").mkdir()
        (work / "cases").mkdir()
        (work / "php/vendor").symlink_to(root / "php/vendor", target_is_directory=True)
        shutil.copy(root / "php/generate.php", work / "php")
        # The four deliberate differences have their own two-sided assertions.
        # Regenerate their inputs too, so a change in PHP is visible at a re-pin.
        shutil.copy(root / "cases/differences.json", work / "cases")
        (work / "cases/random.json").write_text(json.dumps({"cases": cases}))
        subprocess.run(["php", work / "php/generate.php"], check=True)
        env = dict(os.environ, CSS_COMPARISON_DIR=str(work / "fixtures"))
        subprocess.run(["cargo", "test", "-p", "laravel-rust-css-parser-core",
                        "--test", "conformance", "conformance_"], cwd=root.parent,
                       env=env, check=True)
        if go:
            subprocess.run(["go", "test", ".", "-count=1", "-run", "TestConformance"],
                           cwd=go, env=env, check=True)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--seed", type=int, default=12)
    parser.add_argument("--count", type=int, default=2000)
    parser.add_argument("--compare", action="store_true")
    parser.add_argument("--go", type=Path)
    args = parser.parse_args()
    cases = list(generate(args.seed, args.count))
    if args.compare:
        compare(cases, args.go)
    else:
        print(json.dumps({"cases": cases}))
