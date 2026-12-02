#!/usr/bin/env python3
"""The dead-code list (fix list N6, owner 2026-12-01): pub items and binaries with no production caller.

usage: dead_code.py <source tree> [--callers <tree> ...] [--allow <file>]

Reads a Rust workspace (an engine or core checkout, or `git archive` of a release commit) and lists, each with
file:line:
  1. pub items (`pub` or `pub(crate)` / `pub(super)` fn, struct, enum, trait, type, const, static) whose name appears
     nowhere in production code but their own definition line. Production code: every .rs file under a crate's src/
     and its build.rs, without its test code (a crate's tests/ and benches/, and each #[cfg(test)] item: the same
     reading as the real-data check) and without comments and string literals. A name is matched as a whole word, so
     an item whose name another item shares (`new`, `read`) is not listed: the list holds what it can prove, a lower
     bound of the dead code.
  2. binaries (src/main.rs, src/bin/*.rs, [[bin]] in Cargo.toml) whose name no production file names: not the
     workspace's production code, its deploy/ and tools/ files, and the --callers trees (core's crates, deploy and
     tools name the engine binaries core runs), each read whole (a binary is named in a string, a manifest, a script).
     A binary's own sources are not its caller.
An item or binary kept on purpose is named in --allow (`<path>:<name>  <reason>`, one per line). Exit 1 when the list
is not empty; the report goes to stdout.
"""
import os
import re
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from real_data import code_part, rust_test_lines, strip_rust  # noqa: E402  (the same test-code reading as the real-data check)

ITEM = re.compile(r"^\s*pub(?:\((?:crate|super)\))?\s+(?:unsafe\s+|async\s+|const\s+(?=fn))*(fn|struct|enum|trait|type|const|static)\s+(?:mut\s+)?([A-Za-z_]\w*)")
IMPL = re.compile(r"^\s*impl\b")
TEST_FEATURE = re.compile(r"^\s*#\[cfg\(any\(test, feature = \"[^\"]+\"\)\)\]")
SKIP_DIRS = {".git", "target", "vendor", "node_modules", "__pycache__", ".venv", "fixtures"}
# lists of every binary, not callers: the build record names each binary the image holds
NOT_CALLERS = {os.path.join("crates", "vyreon-cli", "src", "build_id.rs")}
TEXT = (".rs", ".py", ".sh", ".yaml", ".yml", ".toml", "Dockerfile", ".service", ".timer", ".json", ".sql")


def walk(root, exts):
    for d, dirs, names in os.walk(root):
        dirs[:] = sorted(x for x in dirs if x not in SKIP_DIRS)
        for n in sorted(names):
            if n.endswith(exts) or n in exts:
                yield os.path.join(d, n)


def dev_only_crates(root):
    """The workspace's crates (by directory) that other crates take only as a dev-dependency: test code whole."""
    deps, dev, dirs = set(), set(), {}
    for path in walk(os.path.join(root, "crates"), ("Cargo.toml",)):
        with open(path, encoding="utf-8") as f:
            toml = f.read()
        name = re.search(r'^name\s*=\s*"([^"]+)"', toml, re.M)
        if name:
            dirs[name.group(1)] = os.path.basename(os.path.dirname(path))
        section = None
        for line in toml.split("\n"):
            head = re.match(r"^\[([^\]]+)\]", line.strip())
            if head:
                section = head.group(1)
                continue
            dep = re.match(r"^([A-Za-z0-9_-]+)\s*=", line.strip())
            if dep and section and section.endswith("dev-dependencies"):
                dev.add(dep.group(1))
            elif dep and section and section.endswith("dependencies"):
                deps.add(dep.group(1))
    return {dirs[c] for c in dev - deps if c in dirs}


def production_rust(root):
    """{relative path: [code lines]} of the workspace's production Rust: comments, strings and test code removed."""
    out = {}
    crates = os.path.join(root, "crates")
    # a module declared under a test cfg (`#[cfg(test)] mod x;`, or a test-only feature) is test code, its file whole
    gated = set()
    for path in walk(crates, (".rs",)):
        with open(path, encoding="utf-8", errors="replace") as f:
            lines = f.read().split("\n")
        for i, line in enumerate(lines[:-1]):
            m = re.match(r"^\s*(?:pub(?:\([a-z]+\))?\s+)?mod\s+(\w+)\s*;", lines[i + 1])
            if m and (line.strip() == "#[cfg(test)]" or TEST_FEATURE.match(line)):
                base = os.path.dirname(path) if os.path.basename(path) in ("lib.rs", "main.rs", "mod.rs") else path[:-3]
                gated |= {os.path.join(base, m.group(1) + ".rs"), os.path.join(base, m.group(1), "mod.rs")}
    test_crates = dev_only_crates(root)
    for path in walk(crates, (".rs",)):
        rel = os.path.relpath(path, root)
        parts = rel.split(os.sep)
        if "tests" in parts or "benches" in parts or "examples" in parts or path in gated or parts[1] in test_crates:
            continue
        if not ("src" in parts or parts[-1] == "build.rs"):
            continue
        with open(path, encoding="utf-8", errors="replace") as f:
            lines = f.read().split("\n")
        # an item compiled for tests or a test-only feature (`#[cfg(any(test, feature = ...))]`, a fixture other crates'
        # tests turn on as a dev-dependency) is test code too
        test = rust_test_lines(rel, [TEST_FEATURE.sub("#[cfg(test)]", x) for x in lines])
        code, block = [], False
        for i, line in enumerate(lines):
            if i in test:
                code.append("")
                continue
            # a format string's inline arguments (`"{NAME} ..."`) use NAME
            inline = re.findall(r"\{([A-Za-z_]\w*)(?=[:}])", code_part(line, False))
            # /* ... */ block comments (rare in this code), read on the code without its strings and // comment (a `/*`
            # inside a doc comment or a glob string opens none)
            bare = strip_rust(line)
            if block:
                if "*/" in bare:
                    bare, block = bare.split("*/", 1)[1], False
                else:
                    code.append("")
                    continue
            if "/*" in bare and "*/" not in bare.split("/*", 1)[1]:
                bare, block = bare.split("/*", 1)[0], True
            code.append(bare + (" " + " ".join(inline) if inline else ""))
        out[rel] = code
    return out


def bins(root):
    """[(binary name, its source paths relative to root)]."""
    found = []
    for path in walk(os.path.join(root, "crates"), ("Cargo.toml",)):
        crate = os.path.dirname(path)
        with open(path, encoding="utf-8") as f:
            toml = f.read()
        pkg = re.search(r'^\[package\][^\[]*?^name\s*=\s*"([^"]+)"', toml, re.M | re.S)
        declared = re.findall(r'^\[\[bin\]\]\s*\n(?:[^\[]*?\n)*?\s*name\s*=\s*"([^"]+)"(?:[^\[]*?\n)*?\s*path\s*=\s*"([^"]+)"', toml, re.M)
        seen = set()
        for name, p in declared:
            found.append((name, [os.path.relpath(os.path.join(crate, p), root)]))
            seen.add(os.path.normpath(os.path.join(crate, p)))
        if pkg and os.path.isfile(os.path.join(crate, "src", "main.rs")) and os.path.normpath(os.path.join(crate, "src", "main.rs")) not in seen:
            found.append((pkg.group(1), [os.path.relpath(os.path.join(crate, "src", "main.rs"), root)]))
        bindir = os.path.join(crate, "src", "bin")
        if os.path.isdir(bindir):
            for n in sorted(os.listdir(bindir)):
                full = os.path.normpath(os.path.join(bindir, n))
                if full in seen:
                    continue
                if n.endswith(".rs"):
                    found.append((n[:-3], [os.path.relpath(full, root)]))
                elif os.path.isfile(os.path.join(full, "main.rs")):
                    found.append((n, [os.path.relpath(os.path.join(full, "main.rs"), root)]))
    return found


def caller_text(root, extra):
    """{path: text} of every file that can name a binary: production Rust (its strings kept, its comments and tests
    not), deploy/, tools/, and the --callers trees (a crate's Cargo.toml declares its binaries: no caller)."""
    out = {}
    for base in [root] + extra:
        for sub in ("crates", "deploy", "tools", "docker", "systemd"):
            top = os.path.join(base, sub)
            if not os.path.isdir(top):
                continue
            for path in walk(top, TEXT):
                rel = os.path.relpath(path, base)
                parts = rel.split(os.sep)
                if sub == "crates" and ("tests" in parts or "benches" in parts or not ("src" in parts or parts[-1] == "build.rs")):
                    continue
                if rel in NOT_CALLERS:
                    continue
                with open(path, encoding="utf-8", errors="replace") as f:
                    text = f.read()
                if path.endswith(".rs"):
                    # a doc comment naming a binary is not a caller; its test code neither
                    lines = text.split("\n")
                    test = rust_test_lines(rel, lines)
                    text = "\n".join(code_part(x, False) for k, x in enumerate(lines) if k not in test)
                out[os.path.join(base, rel)] = text
    return out


def main(argv):
    if len(argv) < 2:
        sys.exit(__doc__)
    root, extra, allow, i = argv[1], [], {}, 2
    while i < len(argv):
        if argv[i] == "--callers":
            extra.append(argv[i + 1])
            i += 2
        elif argv[i] == "--allow":
            with open(argv[i + 1], encoding="utf-8") as f:
                for line in f:
                    line = line.split("#", 1)[0].strip()
                    if line:
                        allow[line.split()[0]] = True
            i += 2
        else:
            sys.exit(f"unknown argument {argv[i]}")
    code = production_rust(root)
    words = {}
    for rel, lines in code.items():
        for n, line in enumerate(lines):
            for w in set(re.findall(r"[A-Za-z_]\w*", line)):
                words.setdefault(w, []).append((rel, n))
    items = []
    for rel, lines in sorted(code.items()):
        with open(os.path.join(root, rel), encoding="utf-8", errors="replace") as f:
            raw = f.read().split("\n")
        for n, line in enumerate(lines):
            m = ITEM.match(raw[n]) if line.strip() else None
            if not m:
                continue
            kind, name = m.groups()
            # its own impl blocks (`impl Name`, `impl Trait for Name`) are no use of it
            uses = [u for u in words.get(name, []) if u != (rel, n) and not IMPL.match(code[u[0]][u[1]])]
            if not uses and f"{rel}:{name}" not in allow:
                items.append(f"{rel}:{n + 1}: {kind} {name}")
    texts = caller_text(root, extra)
    dead_bins = []
    for name, srcs in bins(root):
        own = {os.path.join(root, s) for s in srcs}
        pat = re.compile(r"(?<![\w-])" + re.escape(name) + r"(?![\w-])")
        if any(p not in own and pat.search(t) for p, t in texts.items()):
            continue
        if f"{srcs[0]}:{name}" not in allow:
            dead_bins.append(f"{srcs[0]}: binary {name}")
    print(f"{len(items)}  pub items with no production caller")
    for x in items:
        print(f"     {x}")
    print(f"{len(dead_bins)}  binaries with no production caller")
    for x in dead_bins:
        print(f"     {x}")
    return 1 if items or dead_bins else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
