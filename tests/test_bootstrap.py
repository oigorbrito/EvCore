import importlib.util
import json
import sys
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
spec = importlib.util.spec_from_file_location("bootstrap", ROOT / "scripts" / "bootstrap.py")
b = importlib.util.module_from_spec(spec)
sys.modules[spec.name] = b
spec.loader.exec_module(b)


class BootstrapTests(unittest.TestCase):
    def test_create_license_stub_contains_spdx_and_author(self):
        stub = b.create_license_stub("MIT", "Example Maintainer", 2026)
        self.assertIn("SPDX-License-Identifier: MIT", stub)
        self.assertIn("Copyright (c) 2026 Example Maintainer", stub)

    def test_update_readme_replaces_template_placeholders(self):
        with tempfile.TemporaryDirectory() as tmpdir:
            tmp_readme = Path(tmpdir) / "README.md"
            tmp_readme.write_text(
                "# Evidence-Driven Repository Template\n\n## Project purpose\n\n**STATUS: UNDEFINED**\n\nDescribe the project here before implementation is considered established.\n",
                encoding="utf-8",
            )

            original_readme = b.README_FILE
            try:
                b.README_FILE = tmp_readme
                b.update_readme("my-service", "Minimal HTTP service.")
            finally:
                b.README_FILE = original_readme

            updated = tmp_readme.read_text(encoding="utf-8")
            self.assertTrue(updated.startswith("# my-service\n"))
            self.assertIn("Minimal HTTP service.", updated)
            self.assertNotIn("**STATUS: UNDEFINED**", updated)

    def test_update_project_state_updates_notes(self):
        with tempfile.TemporaryDirectory() as tmpdir:
            tmp_state = Path(tmpdir) / "project-state.json"
            tmp_state.write_text((ROOT / "policy" / "project-state.json").read_text(encoding="utf-8"), encoding="utf-8")

            original_state = b.STATE_FILE
            try:
                b.STATE_FILE = tmp_state
                b.update_project_state("my-service", "Maintainer", "Minimal HTTP service.")
            finally:
                b.STATE_FILE = original_state

            data = json.loads(tmp_state.read_text(encoding="utf-8"))
            self.assertEqual(data["notes"], "my-service: Minimal HTTP service.")


if __name__ == "__main__":
    unittest.main()
