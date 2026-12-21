"""Verify raw LLVM summary counts against per-file thresholds."""

import json
from pathlib import Path
import sys


def verify(report, floors, sources):
    if not sources or set(map(Path, floors)) != sources:
        raise ValueError(f"Coverage floors do not match sources {sources ^ set(map(Path, floors))}")
    data, = report["data"]
    files = data["files"]
    seen = set()
    results = []
    for file in files:
        path = Path(file["filename"]).resolve().relative_to(Path.cwd())
        if path not in sources or path in seen:
            raise ValueError(f"Unexpected or duplicate source {path}")
        seen.add(path)
        for metric in ("lines", "branches"):
            minimum, sample = floors[str(path)][metric]
            counts = file["summary"][metric]
            covered, total = counts["covered"], counts["count"]
            if (any(type(v) is not int for v in (minimum, sample, covered, total))
                    or not 0 < minimum <= sample or not 0 <= covered <= total or total == 0):
                raise ValueError(f"Invalid {metric} counts for {path}")
            results.append(f"{path} {metric} {covered}/{total}")
            if covered * sample < minimum * total:
                raise ValueError(f"{results[-1]} below {minimum}/{sample}")
    if seen != sources:
        raise ValueError(f"Missing coverage {sources - seen}")
    return results


if __name__ == "__main__":
    raw = json.loads(Path(sys.argv[1]).read_text())
    baseline = json.loads(Path("scripts/core-floors.json").read_text())
    tracked = set(Path("crates").glob("*/src/**/*.rs"))
    print(*verify(raw, baseline, tracked), sep="\n")
