"""Compare all-feature Rustdoc operations with registered Criterion timing loops."""

import os
import re
import sys
from pathlib import Path


ROOT = Path(__file__).resolve().parents[1]
DOC = Path(os.environ.get("CARGO_TARGET_DIR", ROOT / "target")) / "doc"


def operations(folder):
    pages = list(folder.rglob("*.html"))
    owners = {}
    for page in pages:
        if page.stem.partition(".")[0] in {"trait", "struct", "enum", "union"}:
            if 'http-equiv="refresh"' not in page.read_text()[:1000].lower():
                owners.setdefault(page.stem, set()).add(page.parent)
    for page in pages:
        kind, _, owner = page.stem.partition(".")
        if kind not in {"fn", "trait", "struct", "enum", "union"}:
            continue
        text = page.read_text()
        if 'http-equiv="refresh"' in text[:1000].lower():
            continue
        source = re.search(r'href="([^"]+\.rs\.html#[^"]+)"', text)
        if source and f"src/{folder.name}/" not in source[1]:
            continue
        if kind == "fn":
            yield "::".join((*page.relative_to(folder).parts[:-1], owner))
            continue
        if len(owners[page.stem]) > 1:
            owner = "::".join((*page.relative_to(folder).parts[:-1], owner))
        declarations = {}
        for match in re.finditer(r'id="(?:tymethod|method)\.(\w+)(?:-\d+)?" ', text):
            header = text[match.end():text.index("</h4>", match.end())]
            if kind == "trait" or ">pub " in header:
                key = f"{owner}/{match[1]}"
                if kind == "trait" and key in declarations:
                    continue
                declarations.setdefault(key, []).append(match.start())
        for key, positions in declarations.items():
            if len(positions) == 1:
                yield key
                continue
            for position in positions:
                start = text.rindex('<section id="impl-', 0, position)
                impl = text[start:text.index("</h3>", start)]
                signature = re.sub("<[^>]+>", "", impl)
                if owner == "Field":
                    suffix = "scalar" if "f32" in signature else "vector"
                else:
                    dimension = re.search(r"([234])&gt;", signature)
                    if not dimension:
                        raise ValueError(f"Unknown specialization: {key}: {signature}")
                    suffix = dimension[1] + "d"
                yield f"{key}/{suffix}"


def arguments(text, start):
    """Split a call at top-level commas, keeping closure bodies and tuples intact."""
    begin = start
    depth = 0
    in_params = False
    for token in re.finditer(r'"(?:\\.|[^"\\])*"|::<[^<>]*>|[()\[\]{},|]', text[start:]):
        value = token[0]
        if value == "|" and depth == 0:
            in_params = not in_params
        elif value in "([{":
            depth += 1
        elif value in ")]}":
            if not depth:
                yield text[begin:start + token.start()].strip()
                return
            depth -= 1
        elif value == "," and not depth and not in_params:
            yield text[begin:start + token.start()].strip()
            begin = start + token.end()
    raise ValueError("unclosed benchmark call")


def cases(path):
    source = re.sub(r"(?m)^\s*//.*$", "", path.read_text())
    group = re.search(r'\.benchmark_group\("(\w+)"\)', source)
    for case in re.finditer(r"\.bench_function\(", source):
        label, body, *_ = arguments(source, case.end())
        timing = re.search(r"\.iter(_batched(?:_ref)?|_custom)?\(", body)
        if not timing:
            raise ValueError(f"{path}: missing timing loop for {label}")
        timed = list(arguments(body, timing.end()))[int(timing[1] in {"_batched", "_batched_ref"})]
        if timing[1] == "_custom":
            helper = re.search(r"\btime_(?:publications|merges|dependency_reads)\(", timed)
            if helper:
                timed = list(arguments(timed, helper.end()))[1]
            elif (interval := re.search(r"let (\w+) = std::time::Instant::now\(\);(.*?)elapsed \+= \1\.elapsed\(\);", timed, re.S)):
                timed = interval[2]
            else:
                raise ValueError(f"{path}: unrecognized custom timing for {label}")
        if timed.isidentifier():
            bindings = re.findall(rf"let\s+{timed}\s*=\s*(\|[^|]*\|[^;]+);", source[:case.start()])
            if bindings:
                timed = bindings[-1]
        if "stringify!($ty)" in label:
            for ty in re.findall(r"integer!\((u\d+)\)", source):
                yield label.split('"')[1] + ty, timed.replace("$ty", ty)
            continue
        if label == "name":
            labels = re.findall(r'\(\s*"(projection/\w+)"', source)
        else:
            labels = re.findall(r'"([^"]+)"', label)
        for name in labels:
            if group:
                name = group[1] + "/" + name
            yield name, timed


def audit(package, verbose=False):
    folder = DOC / package.name.replace("-", "_")
    if not (folder / "index.html").exists():
        raise ValueError(f"Build all-feature docs for {package.name} first")
    public = set(operations(folder))
    found = set()
    bench = package / "benches" / package.name
    main = (bench / "main.rs").read_text() if bench.exists() else ""
    groups = re.findall(r"criterion_group!\((.*?)\);", main, re.S)
    if public and not groups:
        raise ValueError(f"No Criterion target for {package.name}")
    for path in sorted(bench.glob("*.rs")):
        if path.stem != "main":
            registered = any(f"{path.stem}::bench" in group for group in groups)
            if not registered and not re.search(rf"(?m)^\s*{path.stem}::benches\(c\);", main):
                continue
        for name, body in cases(path):
            owner, method, *variants = name.split("/") if "/" in name else ("", name)
            if owner == "Filter" and "filter::" not in body:
                continue
            variant = next((v for v in variants if v in {"2d", "3d", "4d"}), "2d")
            if owner in {"ScalarField", "VectorField"}:
                variant = owner.removesuffix("Field").lower()
            owner = {"ScalarField": "Field", "VectorField": "Field"}.get(owner, owner)
            operation = f"{owner}/{method}"
            if f"{operation}/{variant}" in public:
                operation = f"{operation}/{variant}"
            if operation not in public:
                matches = [op for op in public if "/" not in op and op.split("::")[-1] == method]
                if len(matches) != 1:
                    continue
                operation = matches[0]
            if re.search(rf"\b{method}\s*(?:\(|::<|$)", body):
                found.add(operation)
                if verbose:
                    print(f"{package.name}\t{operation}\t{name}\t{path.relative_to(ROOT)}")
    return public, found


if __name__ == "__main__":
    total = covered = 0
    for crate in sorted((ROOT / "crates").glob("vonk-*")):
        if not (crate / "src/lib.rs").exists():
            continue
        public, found = audit(crate, "--details" in sys.argv)
        total += len(public)
        covered += len(found)
        print(f"{crate.name}: {len(found)}/{len(public)}", *sorted(public - found))
    print(f"Total: {covered}/{total}")
    raise SystemExit(covered != total)
