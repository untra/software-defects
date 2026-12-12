import json
from pathlib import Path
import shutil
import tempfile
import unittest

from project_corpus import CorpusError, ROOT, load_projects


class ProjectValidation(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.root = Path(tmp.name)
        self.case = self.root / "shared-state/cross-boundary-state-exposure/batch-count"
        shutil.copytree(ROOT / self.case.relative_to(self.root), self.case)
        self.manifest = self.case / "manifest.json"

    def test_neighboring_cases_resolve_their_own_helpers(self):
        neighbor = self.case.with_name("neighbor")
        shutil.copytree(self.case, neighbor)
        manifest = neighbor / "manifest.json"
        data = json.loads(manifest.read_text())
        data["id"] = "neighbor"
        manifest.write_text(json.dumps(data))
        path = "counts/count.go"
        helper = neighbor / "original" / path
        helper.write_text(helper.read_text().replace("total", "subtotal"))
        cases = load_projects(self.root)[("shared-state", "cross-boundary-state-exposure")]
        for folder, case in zip((self.case, neighbor), cases, strict=True):
            self.assertEqual(case["variants"]["original"]["sources"][path],
                             (folder / "original" / path).read_text())

    def test_duplicate_id(self):
        shutil.copytree(self.case, self.case.with_name("other"))
        with self.assertRaisesRegex(CorpusError, "duplicate id"):
            load_projects(self.root)

    def test_unlisted_and_linked_files(self):
        extra = self.case / "original/unlisted.go"
        extra.touch()
        with self.assertRaisesRegex(CorpusError, "inventory mismatch"):
            load_projects(self.root)
        extra.unlink()
        extra.symlink_to(self.manifest)
        with self.assertRaisesRegex(CorpusError, "symlink"):
            load_projects(self.root)

    def test_invalid_references(self):
        original = self.manifest.read_text()
        for field, value, error in [
            ("entry_point", "missing.go", "entry_point"),
            ("files", ["../manifest.json"], "inventory mismatch"),
            ("path", "batch/count.go", "missing evidence file"),
            ("end", 10000, "range"),
        ]:
            with self.subTest(field=field):
                case = json.loads(original)
                target = case["variants"]["original"] if field in ("files", "entry_point") else case["evidence"][0]
                target[field] = value
                self.manifest.write_text(json.dumps(case))
                with self.assertRaisesRegex(CorpusError, error):
                    load_projects(self.root)
