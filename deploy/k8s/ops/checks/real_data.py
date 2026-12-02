#!/usr/bin/env python3
"""The real-data check (fix list T4a; AGENTS.md "Rules": real data only, tests for real cases), run by release.sh.

usage: real_data.py <source tree> [--allow <digest allowlist>] [--refuse-replace]

Reads the source tree of a release (an engine or core checkout, `git archive` of the release commit) and reports, each
with file:line:
  1. IEEE 754 special values (NaN, infinities, -0.0, subnormals, 0/0, 1/0) in test code outside h1-numerics' own tests
     (the one boundary: AGENTS.md, owner 2026-11-29). The recurrence that made this a release check: a NaN spot in
     h3-asset's d588_range_bid.rs:58, written after the 4.12.6 prune had removed the others.
  2. Random-number generators and their constants (an LCG fixture is a constructed series: h5-field/src/intraday.rs:613).
  3. A test without an origin line (`// Origin ...` / `# Origin ...` in the comments above it, or in its docstring).
  4. A digest assert (a 64-hex literal in test code) not on the allowlist (the determinism checks that need one).
  5. The REPLACE count: tests still tagged "REPLACE pending" (constructed inputs to rebuild on their real case).
Exit 1 when any of 1-4 is found, or 5 is above zero with --refuse-replace (release.sh turns that on once streams S1-S4
and S7 have finished); exit 0 otherwise. The report goes to stdout.
"""
import os
import re
import sys

# test code: files under a crate's tests/ (or benches/), and everything after a src file's first #[cfg(test)]
RUST_IEEE = re.compile(
    r"\b(?:f64|f32)::(?:NAN|INFINITY|NEG_INFINITY|MIN_POSITIVE)\b|(?<![\w.])-0\.0(?:_?f64)?(?![\w.]*\d)"
    r"|\b\d+(?:\.\d+)?e-3(?:0[89]|[1-9]\d)\b|\b(?:0|1)\.0\s*/\s*0\.0\b"
)
PY_IEEE = re.compile(r"float\(\s*['\"](?:nan|inf|-inf|infinity|-infinity)['\"]\s*\)|\b(?:math|np|numpy)\.(?:nan|inf|NaN|NINF|PINF)\b|(?<![\w.])-0\.0\b", re.I)
RNG = re.compile(
    r"\b(?:rand::|StdRng|SmallRng|ThreadRng|thread_rng|seed_from_u64|from_seed|Xorshift\w*|ChaCha\w*Rng|fastrand)\b"
    r"|\b(?:6364136223846793005|1442695040888963407|1103515245|2862933555777941757|0x5DEECE66D|0x9E3779B97F4A7C15|"
    r"0x9e3779b97f4a7c15|0xBF58476D1CE4E5B9|0x94D049BB133111EB|6364136223846793005u64|214013|2531011|69069|16807|48271)\b"
)
PY_RNG = re.compile(r"\bimport random\b|\bfrom random import\b|\brandom\.(?:random|randint|seed|uniform|gauss|choice)\b|\bnp\.random\b|\bnumpy\.random\b|default_rng\(")
DIGEST = re.compile(r"[\"'][0-9a-f]{64}[\"']")
REPLACE = re.compile(r"\bREPLACE pending\b")
RUST_TEST = re.compile(r"^\s*#\[(?:tokio::)?test(?:\(.*\))?\]")
# a comment above the test naming its origin (`// Origin (real witness): ...`, or a doc comment's "Origin: ..."); a
# REPLACE tag is counted as REPLACE instead
ORIGIN = re.compile(r"^\s*(?://[/!]?|#).*(?:\bOrigin\b|\b4\.12\.6 REPLACE pending\b)")
SKIP_DIRS = {".git", "target", "vendor", "node_modules", "__pycache__", ".venv"}


def files(root):
    for d, dirs, names in os.walk(root):
        dirs[:] = [x for x in dirs if x not in SKIP_DIRS]
        for n in names:
            if n.endswith((".rs", ".py")):
                yield os.path.join(d, n)


def crate_of(rel):
    parts = rel.split(os.sep)
    return parts[1] if parts[0] == "crates" and len(parts) > 1 else None


def rust_test_lines(rel, lines):
    """Indices of the lines that are test code: a crate's tests/ and benches/, and each item a #[cfg(test)] marks
    (a module to its closing brace, any other item to its end)."""
    parts = rel.split(os.sep)
    if "tests" in parts or "benches" in parts:
        return set(range(len(lines)))
    marked = set()
    for i, line in enumerate(lines):
        if not line.strip().startswith("#[cfg(test)]"):
            continue
        depth, opened, j = 0, False, i
        while j < len(lines):
            code = strip_rust(lines[j]) if j > i else ""
            marked.add(j)
            for ch in code:
                if ch == "{":
                    depth, opened = depth + 1, True
                elif ch == "}":
                    depth -= 1
            if j > i and ((opened and depth <= 0) or (not opened and code.rstrip().endswith(";"))):
                break
            j += 1
    return marked


def strip_rust(line):
    """The line's code without its string and char literals and its // comment (for brace counting)."""
    out, k, n = [], 0, len(line)
    while k < n:
        ch = line[k]
        if line.startswith("//", k):
            break
        if ch == '"':
            k += 1
            while k < n and line[k] != '"':
                k += 2 if line[k] == "\\" else 1
            k += 1
            continue
        if ch == "'" and k + 2 < n and (line[k + 2] == "'" or (line[k + 1] == "\\" and "'" in line[k + 2:k + 5])):
            k = line.index("'", k + 2) + 1
            continue
        out.append(ch)
        k += 1
    return "".join(out)


def code_part(line, py):
    """The line without its comment (a comment may name a value without using it)."""
    if py:
        return line.split("#", 1)[0] if '"' not in line and "'" not in line else re.sub(r"\s#\s.*$", "", line)
    # a // inside a string is rare in tests; cut at the first // not inside quotes
    out, quoted = [], False
    for k, ch in enumerate(line):
        if ch == '"' and (k == 0 or line[k - 1] != "\\"):
            quoted = not quoted
        if not quoted and line.startswith("//", k):
            break
        out.append(ch)
    return "".join(out)


def origin_above(lines, i, py):
    """Whether the comments, attributes and decorators above line i (the test's attribute or def) state an origin."""
    j = i - 1
    while j >= 0:
        s = lines[j].strip()
        if ORIGIN.match(lines[j]):
            return True
        if s.startswith(("//", "#[", "#", "@")) and not (py and s.startswith("def ")):
            j -= 1
            continue
        # a Python decorator's continuation lines (an indented argument list, its closing bracket)
        if py and s and (lines[j][:1] in " \t" or s[0] in ")]}"):
            j -= 1
            continue
        break
    if py:
        # a docstring right below the def
        for k in range(i + 1, min(i + 4, len(lines))):
            if re.search(r"\bOrigin\b", lines[k]):
                return True
    else:
        # the attribute may stand above further comments and #[ignore]: look down to the fn
        for k in range(i + 1, min(i + 8, len(lines))):
            if ORIGIN.match(lines[k]):
                return True
            if re.match(r"\s*(?:pub\s+)?(?:async\s+)?fn\b", lines[k]):
                break
    return False


def check(root, allow):
    found = {"ieee": [], "rng": [], "origin": [], "digest": [], "replace": []}
    for path in files(root):
        rel = os.path.relpath(path, root)
        py = rel.endswith(".py")
        if py and not (os.sep + "tests" + os.sep in os.sep + rel or os.path.basename(rel).startswith("test_")):
            continue
        try:
            lines = open(path, encoding="utf-8", errors="replace").read().split("\n")
        except OSError:
            continue
        test = set(range(len(lines))) if py else rust_test_lines(rel, lines)
        # an origin stated once for the file's (or module's) tests: a `//!` line, or the Python module's docstring
        if py:
            head = "\n".join(lines[: next((k for k, x in enumerate(lines) if re.match(r"(?:async\s+)?def |class ", x)), len(lines))])
            file_origin = re.search(r"\bOrigin\b", head) is not None
        else:
            file_origin = any(x.lstrip().startswith("//!") and re.search(r"\bOrigin\b", x) for x in lines)
        crate = crate_of(rel)
        in_doc = False
        for i, line in enumerate(lines):
            if py:
                # text inside a docstring names values, it does not use them
                quotes = line.count('"""') + line.count("'''")
                was = in_doc
                in_doc ^= quotes % 2 == 1
                if was or quotes:
                    if REPLACE.search(line):
                        found["replace"].append(f"{rel}:{i + 1}")
                    continue
            where = f"{rel}:{i + 1}"
            if REPLACE.search(line):
                found["replace"].append(where)
            if i not in test:
                continue
            code = code_part(line, py)
            # a min or max fold's seed is no input
            if crate != "h1-numerics" and (PY_IEEE if py else RUST_IEEE).search(re.sub(r"fold\(\s*f64::(?:NEG_)?INFINITY", "fold(", code)):
                found["ieee"].append(f"{where}: {line.strip()[:140]}")
            if (PY_RNG if py else RNG).search(code):
                found["rng"].append(f"{where}: {line.strip()[:140]}")
            for m in DIGEST.finditer(code):
                key = f"{rel} {m.group(0)[1:-1]}"
                if key not in allow:
                    found["digest"].append(f"{where}: {m.group(0)[1:-1]}")
            is_test = (py and re.match(r"\s*(?:async\s+)?def test_", line)) or (not py and RUST_TEST.match(line))
            if is_test and not file_origin and not origin_above(lines, i, py):
                found["origin"].append(where)
    return found


def main(argv):
    args = [a for a in argv[1:] if not a.startswith("--")]
    if len(args) < 1:
        sys.exit(__doc__)
    root = args[0]
    allow = set()
    if "--allow" in argv:
        allow_file = argv[argv.index("--allow") + 1]
        args = [a for a in args if a != allow_file]
        for line in open(allow_file):
            line = line.split("#", 1)[0].strip()
            if line:
                allow.add(" ".join(line.split()[:2]))
    refuse_replace = "--refuse-replace" in argv
    found = check(root, allow)
    names = {"ieee": "IEEE special values in tests outside h1-numerics", "rng": "random-number generators or their constants",
             "origin": "tests without an origin line", "digest": "digest asserts not on the allowlist",
             "replace": "REPLACE pending (constructed inputs still to rebuild on their real case)"}
    bad = False
    for k in ("ieee", "rng", "origin", "digest", "replace"):
        rows = found[k]
        refused = rows and (k != "replace" or refuse_replace)
        bad |= bool(refused)
        print(f"{len(rows):>5}  {names[k]}{'  REFUSED' if refused else ('  (reported)' if rows else '')}")
        for r in rows[:400]:
            print(f"         {r}")
        if len(rows) > 400:
            print(f"         ... {len(rows) - 400} more")
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
