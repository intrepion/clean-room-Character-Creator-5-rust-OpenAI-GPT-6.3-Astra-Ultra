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


def sources(component):
    if component == "core":
        return set(Path("crates").glob("*/src/**/*.rs"))
    if component == "research":
        # External adapters are exercised separately with wgpu and an actual server.
        return set(Path("research/src").glob("**/*.rs")) - {
            Path("research/src/studio.rs"), Path("research/src/sync.rs")
        }
    raise ValueError(f"Unknown coverage component {component}")


if __name__ == "__main__":
    raw = json.loads(Path(sys.argv[1]).read_text())
    scope = sys.argv[2] if len(sys.argv) > 2 else "core"
    tracked = sources(scope)
    baseline = json.loads(Path(f"scripts/{scope}-floors.json").read_text())
    print(*verify(raw, baseline, tracked), sep="\n")
