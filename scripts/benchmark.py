#!/usr/bin/env python3
from __future__ import annotations

import argparse
import json
import math
import os
import platform
import subprocess
import sys
import time
from datetime import datetime, timezone
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]


def discover(headless: bool) -> tuple[Path, list[dict], list[str]]:
    data = json.loads(subprocess.check_output(
        ["cargo", "metadata", "--locked", "--format-version", "1", "--no-deps"], cwd=ROOT
    ))
    targets, excluded = [], []
    for package in sorted(data["packages"], key=lambda p: p["name"]):
        if package["id"] not in data["workspace_members"]:
            continue
        name = package["name"]
        benches = [t for t in package["targets"] if t["kind"] == ["bench"]]
        if not benches:
            excluded.append(f"{name}: no benchmark target")
        for bench in benches:
            if headless and {"desktop", "gpu"}.intersection(bench.get("required-features", [])):
                excluded.append(f"{name}: requires a display")
                continue
            features = sorted(set(package["features"]) - {"default", "desktop", "gpu"})
            targets.append({
                "package": name,
                "target": bench["name"],
                "features": features if headless else ["all"],
            })
    return Path(data["target_directory"]) / "vonk-perf", targets, excluded


def criterion_rows(home: Path) -> list[dict]:
    rows = {}
    directories = {file.parent for pattern in ("new/benchmark.json", "new/estimates.json")
                   for file in home.rglob(pattern)}
    for directory in directories:
        metadata = json.loads((directory / "benchmark.json").read_text())
        estimates = json.loads((directory / "estimates.json").read_text())
        case = metadata["full_id"]
        median = estimates["median"]
        interval = median["confidence_interval"]
        values = [interval["lower_bound"], median["point_estimate"], interval["upper_bound"]]
        if not case or case in rows or not all(math.isfinite(x) and x >= 0 for x in values):
            raise ValueError(f"invalid or duplicate measurement: {case}")
        if values[1] == 0 or values[0] > values[2]:
            raise ValueError(f"invalid timing: {case}")
        rows[case] = dict(case=case, median_ns=values[1], low_ns=values[0], high_ns=values[2])
    if not rows:
        raise ValueError("no Criterion results produced")
    return sorted(rows.values(), key=lambda row: row["case"])


def measure(target: dict, run: Path, args: argparse.Namespace) -> None:
    name = target["package"]
    home = run / name / target["target"]
    target["log"] = str((home / "cargo.log").relative_to(run))
    home.mkdir(parents=True)
    command = ["cargo", "bench", "--locked", "-p", name, "--bench", target["target"]]
    if args.headless:
        command.append("--no-default-features")
        if target["features"]:
            command.extend(["--features", ",".join(target["features"])])
    else:
        command.append("--all-features")
    if args.quick and name != "vonk-event":
        command.extend(["--", "--quick"])
    with (home / "cargo.log").open("w") as log, (home / "stdout.log").open("w") as out:
        subprocess.run(command, cwd=ROOT, check=True, stdout=out, stderr=log,
                       env={**os.environ, "CRITERION_HOME": str(home / "criterion")})
    if name == "vonk-event":
        text = (home / "stdout.log").read_text().strip()
        if not all(key in text for key in ("transport,bytes,", "ns_per_rejection=", "operation,ns_per_input,", "append_ns=")):
            raise ValueError("incomplete event benchmark output")
        target["event_output"] = text
    else:
        target["rows"] = criterion_rows(home / "criterion")


def duration(ns: float) -> str:
    for scale, unit in [(1e9, "s"), (1e6, "ms"), (1e3, "µs")]:
        if ns >= scale:
            return f"{ns / scale:.4g} {unit}"
    return f"{ns:.4g} ns"


def publish(run: Path, report: dict) -> str:
    targets = report["targets"]
    passed = sum(t["status"] == "ok" for t in targets)
    count = sum(len(t.get("rows", [])) for t in targets)
    summary = (f"{report['status']} | {report['mode']} | {passed}/{len(targets)} targets | "
               f"{count} Criterion cases | {report['seconds']:.1f}s elapsed")
    lines = ["# Vonk function benchmarks", "", summary, "",
             f"Run: `{run.name}` · `{report['host']}` · `{report['rustc']}`", "",
             "Elapsed time includes compilation. Timings are per benchmark iteration.",
             "Event measurements use the units in their own headers.", "",
             "## Coverage", "", "| Package / target | Status | Cases | Elapsed |",
             "|---|---|---:|---:|"]
    for t in targets:
        cases = "event tables" if "event_output" in t else str(len(t.get("rows", [])))
        lines.append(f"| {t['package']} / {t['target']} | {t['status']} | {cases} | "
                     f"{t.get('seconds', 0):.1f}s |")
    lines.extend(["", "## Exclusions", "", *["- " + item for item in report["excluded"]]])
    for t in targets:
        if t["status"] == "pending":
            continue
        lines.extend(["", f"## {t['package']} / {t['target']}", ""])
        if "error" in t:
            lines.append(f"{t['error']} — [Cargo log]({t['log']})")
        elif "event_output" in t:
            lines.extend(["```text", t["event_output"], "```"])
        elif "rows" in t:
            lines.extend(["| Function / case | Median | Confidence interval |", "|---|---:|---:|"])
            for row in t["rows"]:
                case = row["case"].replace("|", "\\|")
                lines.append(f"| `{case}` | {duration(row['median_ns'])} | "
                             f"{duration(row['low_ns'])} – {duration(row['high_ns'])} |")
    report["summary"] = summary
    for path, text in [(run / "report.md", "\n".join(lines)),
                       (run / "report.json", json.dumps(report, indent=2, allow_nan=False)),
                       (run.parent / "latest.txt", f"{summary}\n{run / 'report.md'}")]:
        temp = run / (path.name + ".tmp")
        temp.write_text(text + "\n", encoding="utf-8")
        temp.replace(path)
    return summary


def main() -> int:
    parser = argparse.ArgumentParser(description="Measure all registered Vonk benchmark targets.")
    actions = parser.add_mutually_exclusive_group()
    actions.add_argument("--plan", action="store_true", help="show targets without running them")
    actions.add_argument("--status", action="store_true", help="read the latest cached summary")
    parser.add_argument("--headless", action="store_true", help="omit desktop and GPU cases")
    parser.add_argument("--quick", action="store_true", help="use shorter Criterion sampling")
    args = parser.parse_args()
    base, targets, excluded = discover(args.headless)
    if args.status:
        latest = base / "latest.txt"
        print(latest.read_text().strip() if latest.exists() else "No saved benchmark report.")
        return 0
    if not targets:
        raise ValueError("no benchmark targets found")
    if args.plan:
        for t in targets:
            print(f"{t['package']} / {t['target']} ({', '.join(t['features']) or 'no features'})")
        print(f"{len(targets)} targets; excluded: {', '.join(excluded)}")
        return 0

    start = time.monotonic()
    run = base / datetime.now(timezone.utc).strftime("%Y%m%dT%H%M%S.%fZ")
    run.mkdir(parents=True)
    for target in targets:
        target["status"] = "pending"
    report = {
        "schema": 1, "status": "RUNNING", "targets": targets, "excluded": excluded,
        "mode": ("headless" if args.headless else "all features") + (" quick" if args.quick else ""),
        "host": platform.platform(), "seconds": 0,
        "rustc": subprocess.check_output(["rustc", "--version"], cwd=ROOT, text=True).strip(),
    }
    print(f"Report: {run / 'report.md'}", flush=True)
    publish(run, report)
    for index, target in enumerate(targets, 1):
        print(f"[{index}/{len(targets)}] {target['package']}", end=" ", flush=True)
        before = time.monotonic()
        try:
            measure(target, run, args)
            target["status"] = "ok"
        except KeyboardInterrupt:
            target["status"] = "interrupted"
            report["status"] = "INTERRUPTED"
        except (OSError, ValueError, KeyError, TypeError, subprocess.CalledProcessError) as error:
            target["status"] = "failed"
            target["error"] = str(error)
        target["seconds"] = time.monotonic() - before
        report["seconds"] = time.monotonic() - start
        print(f"{target['status']} ({target['seconds']:.1f}s)", flush=True)
        if report["status"] == "INTERRUPTED":
            publish(run, report)
            return 130
        publish(run, report)
    report["status"] = "COMPLETE" if all(t["status"] == "ok" for t in targets) else "INCOMPLETE"
    print(publish(run, report))
    print(run / "report.md")
    return 0 if report["status"] == "COMPLETE" else 1


if __name__ == "__main__":
    try:
        sys.exit(main())
    except (OSError, ValueError, subprocess.CalledProcessError) as error:
        sys.exit(f"benchmark: {error}")
