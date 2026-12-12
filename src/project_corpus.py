"""Read project fixtures and their external expectations without invoking an analyzer."""
import json
import re
from pathlib import Path, PureWindowsPath

from corpus import CORPUS_LANGUAGES, CorpusError

ROOT = Path(__file__).resolve().parents[1] / "project-examples"
VARIANTS = ("original", "fixed")
ROLES = {"primary", "import", "call", "declaration", "repair"}


def require(condition, message):
    if not condition:
        raise CorpusError(message)


def load_case(folder):
    manifest = folder / "manifest.json"
    require(not manifest.is_symlink(), "symlinked manifest")
    case = json.loads(manifest.read_text(encoding="utf-8"))
    require(type(case["version"]) is int and case["version"] == 1, "unsupported version")
    require(re.fullmatch(r"[a-z0-9]+(?:-[a-z0-9]+)*", case["id"]), "invalid id")
    require(case["language"] in CORPUS_LANGUAGES, "unknown language")
    for key in ("title", "invariant", "rule"):
        require(isinstance(case[key], str) and case[key].strip(), key)
    require(set(case["variants"]) == set(VARIANTS), "expected original and fixed")
    for name in VARIANTS:
        variant = case["variants"][name]
        root = folder / name
        require(root.is_dir() and not root.is_symlink(), f"{name}: invalid root")
        sources = {}
        for path in root.rglob("*"):
            require(not path.is_symlink(), f"{name}: symlink {path}")
            if not path.is_dir():
                require(path.is_file(), f"{name}: invalid file {path}")
                sources[path.relative_to(root).as_posix()] = path.read_text(encoding="utf-8")
        files = variant["files"]
        require(isinstance(files, list) and all(isinstance(p, str) and not PureWindowsPath(p).drive
                and '\\' not in p for p in files), f"{name}: invalid files")
        require(len(files) == len(set(files)), f"{name}: duplicate file")
        require(set(files) == sources.keys(), f"{name}: inventory mismatch {set(files) ^ sources.keys()}")
        require(variant["entry_point"] in sources, f"{name}: missing entry_point")
        require(type(variant["expected_findings"]) is int and
                variant["expected_findings"] == int(name == "original"), f"{name}: expected_findings")
        require(isinstance(variant["stdout"], str), f"{name}: stdout")
        variant["sources"] = sources
    primary = 0
    for item in case["evidence"]:
        name, path, role = item["variant"], item["path"], item["role"]
        require(name in VARIANTS and role in ROLES, f"{name}/{path}: invalid variant or role")
        sources = case["variants"][name]["sources"]
        require(path in sources, f"{name}/{path}: missing evidence file")
        start, end = item["start"], item["end"]
        require(type(start) is type(end) is int and 1 <= start <= end <= len(sources[path].splitlines()),
                f"{name}/{path}: invalid evidence range {start}..{end}")
        if role == "primary":
            require(name == "original", f"{name}/{path}: unexpected primary")
            primary += 1
    require(primary == 1, "expected one original primary location")
    return case


def load_projects(root=ROOT):
    root = Path(root).resolve()
    projects = {}
    ids = set()
    for folder in sorted(root.glob("*/*/*")):
        if not folder.is_dir():
            continue
        family, defect, case_dir = folder.relative_to(root).parts
        try:
            require(folder.resolve() == folder.absolute(), "symlinked case path")
            case = load_case(folder)
            require(case["id"] not in ids, f"duplicate id {case['id']}")
        except (OSError, TypeError, ValueError, KeyError) as error:
            raise CorpusError(f"{folder}: {error}") from error
        ids.add(case["id"])
        case["directory"] = f"project-examples/{family}/{defect}/{case_dir}"
        projects.setdefault((family, defect), []).append(case)
    return projects
