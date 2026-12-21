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
            floor = floors[str(path)][metric]
            counts = file["summary"][metric]
            if metric == "branches" and floor is None:
                if counts["count"] != 0 or counts["covered"] != 0:
                    raise ValueError(f"New branch counters require a floor for {path}")
                results.append(f"{path} branches unmeasured")
                continue
            minimum, sample = floor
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
    root = Path(__file__).resolve().parents[1]

    def production(folder):
        return {p.relative_to(root) for p in (root / folder).glob("**/*.rs")}

    if component in {"graphics", "desktop", "bridge"}:
        folder = {"graphics": "graphics", "desktop": "desktop/raw", "bridge": "mobile/bridge"}[component]
        return production(folder + "/src")
    if component == "core":
        return {p.relative_to(root) for p in (root / "crates").glob("*/src/**/*.rs")}
    if component == "research":
        # External adapters are exercised separately with wgpu and an actual server.
        return production("research/src") - {
            Path("research/src/studio.rs"), Path("research/src/sync.rs")
        }
    raise ValueError(f"Unknown coverage component {component}")


if __name__ == "__main__":
    raw = json.loads(Path(sys.argv[1]).read_text())
    scope = sys.argv[2] if len(sys.argv) > 2 else "core"
    tracked = sources(scope)
    baseline = json.loads(Path(f"scripts/{scope}-floors.json").read_text())
    print(*verify(raw, baseline, tracked), sep="\n")
