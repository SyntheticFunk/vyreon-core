#!/usr/bin/env python3
"""Test fixtures kept out of git (owner, 2026-12-01: "we cant hard build intrinio data into our github"; fix list N4+T4b).

Git keeps, in each fixture directory, a manifest `FIXTURES`: each fixture's name, what produced it (the provider request,
or its origin where no request reproduces it), and each file's SHA-256 and size. The bytes live in the private Spaces
bucket under one prefix, `fixtures/sha256/<sha256>`, stored once whatever repository or path names them. Tests read the
files where they always did; this tool puts them there.

usage:
  fixtures.py fetch [<dir>...]       every file of every manifest (under the repository, or the dirs given) present and
                                     checked: from the local cache, else Spaces, else (a file whose line names its
                                     provider request) the provider's API; each checked against its SHA-256
  fixtures.py verify [<dir>...]      every file present with its SHA-256; exit 1 naming each one missing or different
  fixtures.py add <fixture dir> [--origin "<text>"] [--request <file> "GET <path>"]...
                                     write or refresh the manifest of a fixture directory from the files in it git does
                                     not track (each top-level entry one fixture), upload every file Spaces lacks, keep
                                     the manifest's requests and origins
  fixtures.py upload-dir <dir> <name>  (replay slices and other staged sets) the files of <dir> into Spaces, and a
                                     manifest section printed for the caller to place

Settings (the bucket core's archive uses; nothing printed): VYREON_CORE_SPACES_ENDPOINT (default
https://nyc3.digitaloceanspaces.com), VYREON_CORE_SPACES_REGION (nyc3), VYREON_CORE_SPACES_BUCKET (vyreon-data), and the
key: VYREON_CORE_SPACES_KEY_ID_FILE and VYREON_CORE_SPACES_SECRET_FILE, or VYREON_CORE_SPACES_KEY_FILE (two lines: id,
then secret). VYREON_FIXTURE_CACHE: a directory of files named by their SHA-256, read before Spaces and filled after.
The provider's key for a re-fetch: INTRINIO_API_KEY, or the file VYREON_INTRINIO_KEY_FILE.
"""
import datetime
import hashlib
import hmac
import os
import sys
import urllib.error
import urllib.parse
import urllib.request

PREFIX = "fixtures/sha256/"
MANIFEST = "FIXTURES"
SKIP = {".git", "target", "vendor", "node_modules", "__pycache__"}
HEADER = (
    "# Fixtures of this directory, kept in the private Spaces bucket (fixtures/sha256/<sha256>), not in git (owner\n"
    "# 2026-12-01, fix list N4+T4b). `python3 tools/fixtures.py fetch` puts each file here, checked against its SHA-256.\n"
    "# fixture <name>: one top-level entry of this directory; request/origin: what produced it; then each file:\n"
    "#   <sha256> <bytes> <path>[<TAB>GET <provider path>: the request that re-fetches it when Spaces has none]\n"
)


def sha256_file(path):
    h = hashlib.sha256()
    with open(path, "rb") as f:
        for block in iter(lambda: f.read(1 << 20), b""):
            h.update(block)
    return h.hexdigest()


# ---------------------------------------------------------------- Spaces (S3, AWS Signature Version 4)
def settings():
    def read(path):
        with open(path) as f:
            return f.read()

    key_file = os.environ.get("VYREON_CORE_SPACES_KEY_FILE")
    if key_file:
        lines = [l.strip() for l in read(key_file).splitlines() if l.strip()]
        key_id, secret = lines[-2], lines[-1]
    else:
        try:
            key_id = read(os.environ["VYREON_CORE_SPACES_KEY_ID_FILE"]).strip()
            secret = read(os.environ["VYREON_CORE_SPACES_SECRET_FILE"]).strip()
        except KeyError:
            return None
    endpoint = os.environ.get("VYREON_CORE_SPACES_ENDPOINT", "https://nyc3.digitaloceanspaces.com").rstrip("/")
    if "://" not in endpoint:
        endpoint = "https://" + endpoint
    return {"endpoint": endpoint, "region": os.environ.get("VYREON_CORE_SPACES_REGION", "nyc3"),
            "bucket": os.environ.get("VYREON_CORE_SPACES_BUCKET", "vyreon-data"), "id": key_id, "secret": secret}


def signed(s, method, key, body=b""):
    url = f"{s['endpoint']}/{s['bucket']}/{urllib.parse.quote(key)}"
    host = urllib.parse.urlparse(url).netloc
    now = datetime.datetime.now(datetime.timezone.utc)
    amz, day = now.strftime("%Y%m%dT%H%M%SZ"), now.strftime("%Y%m%d")
    payload = hashlib.sha256(body).hexdigest() if method == "PUT" else "UNSIGNED-PAYLOAD"
    headers = {"host": host, "x-amz-content-sha256": payload, "x-amz-date": amz}
    if method == "PUT":
        headers["x-amz-acl"] = "private"
    names = ";".join(sorted(headers))
    canonical = "\n".join([method, urllib.parse.urlparse(url).path, "", "".join(f"{k}:{headers[k]}\n" for k in sorted(headers)), names, payload])
    scope = f"{day}/{s['region']}/s3/aws4_request"
    to_sign = "\n".join(["AWS4-HMAC-SHA256", amz, scope, hashlib.sha256(canonical.encode()).hexdigest()])
    k = ("AWS4" + s["secret"]).encode()
    for part in (day, s["region"], "s3", "aws4_request"):
        k = hmac.new(k, part.encode(), hashlib.sha256).digest()
    signature = hmac.new(k, to_sign.encode(), hashlib.sha256).hexdigest()
    headers["Authorization"] = f"AWS4-HMAC-SHA256 Credential={s['id']}/{scope}, SignedHeaders={names}, Signature={signature}"
    del headers["host"]
    return urllib.request.Request(url, data=body if method == "PUT" else None, method=method, headers=headers)


def spaces_get(s, sha):
    try:
        with urllib.request.urlopen(signed(s, "GET", PREFIX + sha), timeout=120) as r:
            return r.read()
    except urllib.error.HTTPError as e:
        if e.code == 404:
            return None
        raise RuntimeError(f"Spaces GET {PREFIX}{sha}: HTTP {e.code}") from None


def spaces_has(s, sha):
    try:
        with urllib.request.urlopen(signed(s, "HEAD", PREFIX + sha), timeout=60):
            return True
    except urllib.error.HTTPError as e:
        if e.code == 404:
            return False
        raise RuntimeError(f"Spaces HEAD {PREFIX}{sha}: HTTP {e.code}") from None


def spaces_put(s, sha, body):
    if hashlib.sha256(body).hexdigest() != sha:
        raise RuntimeError(f"{sha}: the bytes are not this digest")
    try:
        with urllib.request.urlopen(signed(s, "PUT", PREFIX + sha, body), timeout=300):
            pass
    except urllib.error.HTTPError as e:
        raise RuntimeError(f"Spaces PUT {PREFIX}{sha}: HTTP {e.code}") from None


# ---------------------------------------------------------------- the provider (a file whose line names its request)
def provider_get(path):
    key = os.environ.get("INTRINIO_API_KEY")
    if not key and os.environ.get("VYREON_INTRINIO_KEY_FILE"):
        with open(os.environ["VYREON_INTRINIO_KEY_FILE"]) as f:
            key = f.read().strip()
    if not key:
        return None
    req = urllib.request.Request("https://api-v2.intrinio.com" + path, headers={"Authorization": f"Bearer {key}"})
    try:
        with urllib.request.urlopen(req, timeout=120) as r:
            return r.read()
    except urllib.error.HTTPError as e:
        raise RuntimeError(f"provider GET {path.split('?')[0]}: HTTP {e.code}") from None


# ---------------------------------------------------------------- manifests
def read_manifest(path):
    """[(name, {"request"|"origin": text}, [(sha, size, rel, request)])] in file order."""
    fixtures, cur = [], None
    with open(path, encoding="utf-8") as f:
        for n, line in enumerate(f, 1):
            line = line.rstrip("\n")
            if not line.strip() or line.startswith("#"):
                continue
            if line.startswith("fixture "):
                cur = (line[8:].strip(), {}, [])
                fixtures.append(cur)
                continue
            body = line.strip()
            if cur is None:
                raise SystemExit(f"{path}:{n}: a line before the first fixture")
            word = body.split(" ", 1)[0]
            if word in ("request", "origin"):
                cur[1][word] = body.split(" ", 1)[1] if " " in body else ""
                continue
            rest, _, request = body.partition("\t")
            parts = rest.split(" ", 2)
            if len(parts) != 3 or len(parts[0]) != 64:
                raise SystemExit(f"{path}:{n}: not <sha256> <bytes> <path>")
            cur[2].append((parts[0], int(parts[1]), parts[2], request.strip() or None))
    return fixtures


def write_manifest(path, fixtures):
    out = [HEADER]
    for name, meta, files in fixtures:
        out.append(f"\nfixture {name}\n")
        for k in ("request", "origin"):
            if k in meta:
                out.append(f"  {k} {meta[k]}\n")
        for sha, size, rel, request in files:
            out.append(f"  {sha} {size} {rel}" + (f"\t{request}" if request else "") + "\n")
    with open(path, "w", encoding="utf-8") as f:
        f.write("".join(out))


def manifests(roots):
    for root in roots:
        if os.path.isfile(os.path.join(root, MANIFEST)):
            yield os.path.join(root, MANIFEST)
            continue
        for d, dirs, names in os.walk(root):
            dirs[:] = sorted(x for x in dirs if x not in SKIP)
            if MANIFEST in names:
                yield os.path.join(d, MANIFEST)


def repo_root():
    return os.path.dirname(os.path.dirname(os.path.abspath(__file__)))


# ---------------------------------------------------------------- commands
def fetch(roots, check_only=False):
    s, cache = None, os.environ.get("VYREON_FIXTURE_CACHE")
    bad, got = [], {"present": 0, "cache": 0, "spaces": 0, "provider": 0}
    for m in manifests(roots):
        base = os.path.dirname(m)
        for name, meta, files in read_manifest(m):
            for sha, size, rel, request in files:
                path = os.path.join(base, rel)
                if os.path.isfile(path) and os.path.getsize(path) == size and sha256_file(path) == sha:
                    got["present"] += 1
                    continue
                if check_only:
                    bad.append(f"{os.path.relpath(path)}: {'differs' if os.path.exists(path) else 'missing'}")
                    continue
                body, source = None, None
                if cache and os.path.isfile(os.path.join(cache, sha)):
                    with open(os.path.join(cache, sha), "rb") as f:
                        body, source = f.read(), "cache"
                if body is None:
                    s = s or settings()
                    if s:
                        body, source = spaces_get(s, sha), "spaces"
                if body is None and request:
                    body, source = provider_get(request.split(" ", 1)[1] if request.startswith("GET ") else request), "provider"
                if body is None:
                    bad.append(f"{os.path.relpath(path)}: not in the cache, not in Spaces{' (no key: VYREON_CORE_SPACES_*)' if not s else ''}, and no provider request")
                    continue
                if hashlib.sha256(body).hexdigest() != sha:
                    bad.append(f"{os.path.relpath(path)}: the {source}'s bytes are not its SHA-256 {sha[:12]}")
                    continue
                os.makedirs(os.path.dirname(path), exist_ok=True)
                with open(path, "wb") as f:
                    f.write(body)
                if cache and source != "cache":
                    os.makedirs(cache, exist_ok=True)
                    with open(os.path.join(cache, sha), "wb") as f:
                        f.write(body)
                got[source] += 1
    print(", ".join(f"{v} {k}" for k, v in got.items()) + (f"; {len(bad)} not fetched" if bad else ""))
    for b in bad:
        print(f"  {b}")
    return 1 if bad else 0


def git_origin(path):
    """The commit that first added `path` to git, as the fixture's origin where nothing else is recorded."""
    import subprocess
    out = subprocess.run(["git", "-C", os.path.dirname(os.path.abspath(path)), "log", "--diff-filter=A", "--format=%h %ad %s", "--date=short", "--",
                          os.path.abspath(path)], capture_output=True, text=True).stdout.strip().splitlines()
    return f"added to git in {out[-1][:160]}" if out else "not recorded"


def tracked(directory):
    """The files under `directory` git tracks, relative to it: they are in git already, so no manifest names them (fix
    list X21: `add` had listed core's two tracked scorecard projections)."""
    import subprocess
    out = subprocess.run(["git", "-C", directory, "ls-files", "-z", "--", "."], capture_output=True, text=True)
    return {p for p in out.stdout.split("\0") if p} if out.returncode == 0 else set()


def entries(directory):
    """[(entry, [file paths relative to `directory`])]: each top-level entry a fixture, its untracked files; an entry
    whose files git tracks, all of them, is no fixture."""
    skip, out = tracked(directory), []
    for entry in sorted(os.listdir(directory)):
        if entry == MANIFEST or entry in SKIP:
            continue
        full = os.path.join(directory, entry)
        rels = []
        if os.path.isdir(full):
            for d, dirs, names in os.walk(full):
                dirs.sort()
                rels += [os.path.relpath(os.path.join(d, n), directory) for n in sorted(names)]
        else:
            rels = [entry]
        rels = [r for r in rels if r not in skip]
        if rels:
            out.append((entry, rels))
    return out


def add(directory, origin=None, requests=None):
    """The manifest of `directory` from its untracked files (each top-level entry a fixture), every file uploaded once.
    A file the manifest names that is not on disk (an unfetched directory) keeps its entry (fix list X86: `add` rewrote
    the whole manifest from the files present and dropped every absent fixture); a fixture is removed from the manifest by
    hand."""
    s = settings()
    if not s:
        raise SystemExit("no Spaces key: set VYREON_CORE_SPACES_KEY_FILE or _KEY_ID_FILE and _SECRET_FILE")
    path = os.path.join(directory, MANIFEST)
    old = {name: (meta, files) for name, meta, files in (read_manifest(path) if os.path.exists(path) else [])}
    requests = requests or {}
    present = dict(entries(directory))
    fixtures = []
    for entry in sorted(set(old) | set(present)):
        meta, old_files = old.get(entry, ({}, []))
        meta = dict(meta)
        if "request" not in meta and "origin" not in meta:
            meta["origin"] = origin or git_origin(os.path.join(directory, entry))
        old_req = {rel: req for _, _, rel, req in old_files}
        on_disk = {}
        for rel in present.get(entry, []):
            p = os.path.join(directory, rel)
            sha = sha256_file(p)
            if not spaces_has(s, sha):
                with open(p, "rb") as f:
                    spaces_put(s, sha, f.read())
            on_disk[rel] = (sha, os.path.getsize(p), rel, requests.get(rel) or old_req.get(rel))
        # the manifest's order kept: each named file as on disk, or its entry where it is absent; new files after
        files = [on_disk.pop(f[2], f) for f in old_files if f[2] in on_disk or not os.path.exists(os.path.join(directory, f[2]))]
        fixtures.append((entry, meta, files + list(on_disk.values())))
    write_manifest(path, fixtures)
    print(f"{path}: {len(fixtures)} fixtures, {sum(len(f[2]) for f in fixtures)} files")
    return 0


def main(argv):
    if len(argv) < 2:
        sys.exit(__doc__)
    cmd, rest = argv[1], argv[2:]
    if cmd in ("fetch", "verify"):
        return fetch(rest or [repo_root()], check_only=cmd == "verify")
    if cmd == "add":
        if not rest:
            sys.exit(__doc__)
        origin, requests, i = None, {}, 1
        while i < len(rest):
            if rest[i] == "--origin":
                origin, i = rest[i + 1], i + 2
            elif rest[i] == "--request":
                requests[rest[i + 1]], i = rest[i + 2], i + 3
            else:
                sys.exit(f"unknown argument {rest[i]}")
        return add(rest[0], origin, requests)
    sys.exit(__doc__)


if __name__ == "__main__":
    try:
        sys.exit(main(sys.argv))
    except RuntimeError as e:
        sys.exit(f"fixtures.py: {e}")
