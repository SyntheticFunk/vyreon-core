#!/usr/bin/env python3
"""The guard sweep of plan line 4.12.7, run on the release line by release.sh at every release (fix list E56).

usage: guards.py <engine source tree> <table.tsv> [--list]

Every SCREAMING_SNAKE string literal in the engine's production Rust (crates/*/src, outside tests and #[cfg(test)]
items; the 4.12.7 extraction, `evidence/phase1-rebuild/4.12.7/grep.txt` 1a), and every code an enum emits by its
variants' names (a SCREAMING_SNAKE variant, which Debug and serde write as it stands, or a variant serde renames
SCREAMING_SNAKE_CASE; fix list X12: h5-company's `Reason::NOT_REPORTED_BY_FILER`), is a withholding reason or something
else, and the table (code <TAB> class <TAB> note) says which. The lens (AGENTS.md priority 1): a value is withheld only
when its input is absent, stamped for another day or instrument, or arithmetically undefined; every reason in the code
has one of those grounds, or is outside the count, or is an engine fault, or is not a reason at all.

Classes a code in the code may have:
  GROUND-ABSENT, GROUND-OTHER-INSTRUMENT, GROUND-UNDEFINED, GROUND-CONDITIONAL  the withholding's ground (note: the trigger)
  OUTSIDE-COUNT       NOT APPLICABLE by a declared fact, or BEFORE DATA BEGINS (6.0 (b), (d))
  ENGINE-FAULT        fault containment, not a guard
  NOT-A-REASON        a label, state, setting or operational word (note: which)
  MIXED               a generic code whose sites have more than one ground (note: each site's ground)
Classes that refuse the release while the code is in the code (the reason has no ground yet):
  FIX                 a guard the lens removes (note: the fix-list line); the release waits for its fix commit
  UNCLASSIFIED        not yet read
A code in the code and not in the table refuses too (a new reason, or a new literal, is classified before release).
A table row whose code is no longer in the code is reported (retired), never refused: the table is the census's record.
--list prints every literal with its sites instead (for classifying new codes).
Exit 1 on a refusal, 0 otherwise.
"""
import os
import re
import sys

LIT = re.compile(r'"([A-Z][A-Z0-9]*(?:_[A-Z0-9]+)+|WITHHELD)"')
GROUNDED = {"GROUND-ABSENT", "GROUND-OTHER-INSTRUMENT", "GROUND-UNDEFINED", "GROUND-CONDITIONAL", "OUTSIDE-COUNT",
            "ENGINE-FAULT", "NOT-A-REASON", "MIXED"}
PENDING = {"FIX", "UNCLASSIFIED"}

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from real_data import rust_test_lines, strip_rust  # noqa: E402  (the same test-code reading as the real-data check)


CODE = re.compile(r"^[A-Z][A-Z0-9]*(?:_[A-Z0-9]+)+$")
ENUM = re.compile(r"^\s*(?:pub(?:\([^)]*\))?\s+)?enum\s+(\w+)")
VARIANT = re.compile(r"^\s*([A-Za-z_]\w*)\s*(?:[,({=]|$)")


def screaming(name):
    """A CamelCase variant's name as serde's rename_all = "SCREAMING_SNAKE_CASE" writes it."""
    return re.sub(r"(?<=[a-z0-9])(?=[A-Z])", "_", name).upper()


def enum_codes(rel, lines, test):
    """The codes a production enum emits by its variants' names (fix list X12): a variant whose own name is a code,
    which `format!("{:?}")` and serde both write as it stands (h5-company's `Reason::NOT_REPORTED_BY_FILER`, emitted as
    `reason_code: format!("{reason:?}")`), and every variant of an enum serde renames SCREAMING_SNAKE_CASE. Each is
    [(code, line index, the enum's name, its variant)]: the declaration's line."""
    out = []
    for i, line in enumerate(lines):
        m = ENUM.match(line)
        if not m or i in test:
            continue
        attrs, j = [], i - 1
        while j >= 0 and lines[j].strip().startswith(("#[", "///", "//")):
            attrs.append(lines[j])
            j -= 1
        renamed = any("rename_all" in a and "SCREAMING_SNAKE_CASE" in a and "serde" in a for a in attrs)
        depth, k = 0, i
        while k < len(lines):
            code = strip_rust(lines[k])
            if k > i and depth == 1:
                v = VARIANT.match(code)
                if v and not code.strip().startswith("#"):
                    name = v.group(1)
                    emitted = name if CODE.match(name) else (screaming(name) if renamed else None)
                    if emitted and CODE.match(emitted):
                        out.append((emitted, k, m.group(1), name))
            depth += code.count("{") - code.count("}")
            if k > i and depth <= 0 and "{" in "".join(strip_rust(x) for x in lines[i:k + 1]):
                break
            k += 1
    return out


def literals(root):
    sites = {}
    crates = os.path.join(root, "crates")
    for d, dirs, names in os.walk(crates):
        dirs[:] = [x for x in dirs if x not in {"tests", "benches", "examples", "target", "vendor"}]
        if "src" not in os.path.relpath(d, crates).split(os.sep):
            continue
        for n in names:
            if not n.endswith(".rs"):
                continue
            path = os.path.join(d, n)
            rel = os.path.relpath(path, root)
            lines = open(path, encoding="utf-8", errors="replace").read().split("\n")
            test = rust_test_lines(rel, lines)
            for i, line in enumerate(lines):
                if i in test or line.strip().startswith("//"):
                    continue
                for m in LIT.finditer(line):
                    sites.setdefault(m.group(1), []).append(f"{rel}:{i + 1}")
            for code, k, enum, variant in enum_codes(rel, lines, test):
                sites.setdefault(code, []).append(f"{rel}:{k + 1}({enum}::{variant})")
    return sites


def table(path):
    rows = {}
    for n, line in enumerate(open(path, encoding="utf-8"), 1):
        if not line.strip() or line.startswith("#"):
            continue
        parts = line.rstrip("\n").split("\t")
        if len(parts) < 2:
            sys.exit(f"{path}:{n}: not <code> <TAB> <class> <TAB> <note>")
        code, cls = parts[0].strip(), parts[1].strip()
        if cls not in GROUNDED | PENDING | {"RETIRED"}:
            sys.exit(f"{path}:{n}: class {cls!r} is none of {sorted(GROUNDED | PENDING | {'RETIRED'})}")
        rows[code] = (cls, parts[2].strip() if len(parts) > 2 else "")
    return rows


def main(argv):
    if len(argv) < 3 and "--list" not in argv:
        sys.exit(__doc__)
    sites = literals(argv[1])
    if "--list" in argv:
        for code in sorted(sites):
            print(f"{code}\t{len(sites[code])}\t{' '.join(sites[code][:6])}")
        return 0
    rows = table(argv[2])
    new = sorted(c for c in sites if c not in rows)
    pending = sorted(c for c in sites if c in rows and rows[c][0] in PENDING)
    back = sorted(c for c in sites if c in rows and rows[c][0] == "RETIRED")
    gone = sorted(c for c, (cls, _) in rows.items() if c not in sites and cls != "RETIRED")
    print(f"{len(sites)} literals in production code; table {len(rows)} rows")
    print(f"{len(new):>5}  in the code, not in the table{'  REFUSED' if new else ''}")
    for c in new:
        print(f"         {c}  ({len(sites[c])} sites: {' '.join(sites[c][:3])})")
    print(f"{len(pending):>5}  a reason with no ground yet (FIX or UNCLASSIFIED){'  REFUSED' if pending else ''}")
    for c in pending:
        print(f"         {c}  {rows[c][0]}: {rows[c][1][:160]}  ({' '.join(sites[c][:3])})")
    print(f"{len(back):>5}  a retired reason back in the code{'  REFUSED' if back else ''}")
    for c in back:
        print(f"         {c}  ({' '.join(sites[c][:3])}); retired: {rows[c][1][:120]}")
    print(f"{len(gone):>5}  in the table, no longer in the code (reported: mark RETIRED with its commit)")
    for c in gone:
        print(f"         {c}  {rows[c][0]}")
    return 1 if new or pending or back else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
