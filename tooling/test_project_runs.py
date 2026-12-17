"""Run each dependency-free project scenario in an isolated directory."""
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "src"))
from project_corpus import ROOT, load_projects


class ProjectRuns(unittest.TestCase):
    def test_observed_outputs(self):
        with tempfile.TemporaryDirectory() as cache:
            env = dict(os.environ, GOCACHE=cache, GOWORK="off", GOPROXY="off")
            for cases in load_projects().values():
                for case in cases:
                    for name, variant in case["variants"].items():
                        with self.subTest(case=case["id"], variant=name), tempfile.TemporaryDirectory() as tmp:
                            project = Path(tmp) / "project"
                            shutil.copytree(ROOT.parent / case["directory"] / name, project)
                            entry = variant["entry_point"]
                            commands = {
                                "typescript": [["tsc", "-p", "."], ["node", str(Path(entry).with_suffix(".js"))]],
                                "javascript": [["node", entry]],
                                "python": [[sys.executable, "-E", "-s", entry]],
                                "rust": [["cargo", "run", "--quiet", "--offline"]],
                                "go": [["go", "run", "."]],
                            }
                            if case["language"] == "go" and entry.endswith("_test.go"):
                                binary = str(Path(tmp) / "case.test")
                                package = str(Path(entry).parent)
                                commands["go"] = [["go", "test", "-c", "-o", binary, "./" + package], [binary]]
                            if case["language"] == "rust" and Path(entry).parts[0] == "tests":
                                commands["rust"] = [["cargo", "test", "--quiet", "--offline", "--test", Path(entry).stem]]
                            project_env = env.copy()
                            if case["id"] == "region-environment":
                                project_env["DEPLOY_REGION"] = "eu-west-1"
                            if case["id"] == "scratch-ledger":
                                scratch = Path(tmp) / "scratch"
                                scratch.mkdir()
                                (scratch / "ledger.txt").write_text("deposit\n")
                                project_env["TMPDIR"] = str(scratch)
                            if case["id"] == "host-preferences":
                                home = Path(tmp) / "home"
                                home.mkdir()
                                (home / "theme").write_text("dark")
                                project_env["HOME"] = str(home)
                            if case["id"] == "transport-default":
                                interceptor = Path(tmp) / "offline.cjs"
                                interceptor.write_text('globalThis.fetch = () => { throw new Error("outbound request"); };')
                                commands["javascript"] = [["node", "--require", str(interceptor), entry]]
                            if case["id"] == "production-adapter":
                                install = ["npm", "install", "--offline", "--ignore-scripts", "--no-audit", "--no-fund"]
                                subprocess.run(install + ["--include=dev"], cwd=project, check=True, capture_output=True)
                                status = subprocess.check_output(["node", entry], cwd=project, text=True)
                                self.assertEqual(status.strip(), "test" if name == "original" else "ready")
                                subprocess.run(install + ["--omit=dev"], cwd=project, check=True, capture_output=True)
                            for command in commands[case["language"]]:
                                result = subprocess.run(command, cwd=project, env=project_env, check=True,
                                                        stdout=subprocess.PIPE, text=True, timeout=120)
                            self.assertEqual(result.stdout, variant["stdout"] + "\n")


if __name__ == "__main__":
    unittest.main()
