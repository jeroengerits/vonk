import re
import sys
from collections import Counter
from pathlib import Path


def require(condition, message):
    if not condition:
        raise SystemExit(message)


def archived_rows(path):
    inventory = set()
    unfinished = set()
    reasons = Counter()
    render = set()
    window_review = False
    for line in path.read_text().splitlines():
        if line.startswith("## vonk-"):
            package = line[3:]
        if line.startswith("Outside the snapshot: `Gpu3/"):
            render.update(re.findall(r"`([^`]+)`", line))
        if line.startswith("**Outside the snapshot:** [`Window::poll_ui`]"):
            window_review = "[test assertion]" in line and "[timed call]" in line
        if not line.startswith("| [`"):
            continue
        key = package, line.split("`")[1]
        require(key not in inventory, f"Duplicate archive entry: {key}")
        inventory.add(key)
        cells = line.split(" | ")
        require(len(cells) in (4, 5), f"Unexpected archive row: {key}")
        if len(cells) == 4 or cells[-1] == "Pending |":
            unfinished.add(key)
            reasons["family" if len(cells) == 4 else "pending"] += 1
    require(len(inventory) == 1530 and len(render) == 13 and window_review,
            "Wrong archive snapshot")
    require(reasons == {"family": 18, "pending": 3}, "Unexpected backlog classification")
    print(f"Archive: {len(inventory)}; {len(inventory - unfinished)} findings; "
          f"{reasons['family']} family-only; {reasons['pending']} pending")
    return inventory, unfinished, render


def reviewed_rows(path, callbacks):
    sections = {}
    seen = set()
    for line in path.read_text().splitlines():
        if line.startswith("## "):
            section = line[3:]
            sections[section] = set()
        match = re.match(r"\| \[([^]]+)\]\(([^)]+)\)(?: (\d+))? \| (.+) \|$", line)
        if not match:
            continue
        name, link, case, finding = match.groups()
        source, _, number = link.partition("#L")
        package = source.split("/")[2]
        key = package, name.replace("::", "/")
        require(key not in seen and finding != "Pending", f"Invalid finding: {key}")
        seen.add(key)
        sections[section].add(key)
        lines = (path.parent / source).read_text().splitlines()
        if number:
            require(1 <= int(number) <= len(lines), f"Invalid source line: {link}")
        if section != "Archived operations":
            require(number and case, f"Missing line reference: {key}")
            require(key in callbacks, f"No callback: {key}")
            label, filename = callbacks[key]
            source_lines = (path.parents[1] / filename).read_text().splitlines()
            require(1 <= int(case) <= len(source_lines) and
                    f'"{label}"' in source_lines[int(case) - 1],
                    f"Check {filename}:{case} for {key}")
    return sections


def compare(archive, details):
    old, missing, render = archived_rows(archive)
    callbacks = {}
    rows = [row for row in details.read_text().splitlines() if "\t" in row]
    for row in rows:
        package, name, label, filename = row.split("\t")
        callbacks.setdefault((package, name), (label, filename))
    current = set(callbacks)
    require(old <= current, f"Missing archived keys: {sorted(old - current)}")
    print(f"Current: {len(rows)} callbacks, {len(current)} operations; "
          f"{len(old & current)} retained, {len(current - old)} added")
    sections = reviewed_rows(Path(__file__).resolve().parents[1] / "docs/operation-review.md",
                             callbacks)
    backlog = {
        "vonk-render": render,
        "vonk-asset": set("pack compress_package expand_package Package/open Package/version "
                          "Package/entries Package/get".split()),
        "vonk-physics": set("Body3/new Body3/impulse_at Character3/step step3 step3_with_joints".split()),
        "vonk-ui": {f"Ui/{op}" for op in "new layout input widget bounds focus paint".split()},
        "vonk-audio": {"Sample/new", "Sample/wav", "write_wav"} |
                      {f"StereoMixer/{op}" for op in
                       "new set_listener set_bus play stream place stop render".split()},
    }
    expected = {(pkg, name) for pkg, names in backlog.items() for name in names}
    for title, keys in [("Archived operations", missing), ("Standardization backlog", expected)]:
        diff = keys ^ sections[title]
        require(not diff, f"{title} discrepancies: {sorted(diff)}")
        print(f"{title}: {len(keys)}/{len(keys)} individual rows")
    extra = sections["Other additions reviewed"]
    additions = expected | extra | {("vonk-window", "Window/poll_ui")}
    require(additions <= current - old, f"Unexpected additions: {sorted(additions - (current - old))}")
    remaining = current - old - additions
    print(f"Other reviewed additions: {len(extra)} plus Window/poll_ui in archive")
    print(f"Outside the review: {len(remaining)}")
    for pkg in sorted({pkg for pkg, _ in remaining}):
        names = sorted(op for owner, op in remaining if owner == pkg)
        print(f"{pkg} ({len(names)}):", " ".join(names))
    require((len(missing), len(expected), len(extra), len(current)) == (21, 43, 31, 1710),
            "Inventory counts differ from the documented 0.2.0 snapshot")


if __name__ == "__main__":
    require(len(sys.argv) == 3, "Usage: check-operation-review.py ARCHIVE.md DETAILS.tsv")
    compare(Path(sys.argv[1]), Path(sys.argv[2]))
