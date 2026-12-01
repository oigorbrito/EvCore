import copy
import json
import tempfile
import unittest
from pathlib import Path
import importlib.util
import sys

ROOT = Path(__file__).resolve().parents[1]
spec = importlib.util.spec_from_file_location("harness", ROOT / "scripts" / "harness.py")
h = importlib.util.module_from_spec(spec)
sys.modules[spec.name] = h
spec.loader.exec_module(h)

class HarnessTests(unittest.TestCase):
    def base_state(self):
        return json.loads((ROOT / "policy" / "project-state.json").read_text(encoding="utf-8"))

    def test_bootstrap_does_not_treat_product_stage_as_maturity(self):
        s = self.base_state()
        s["product_stage"] = "MVP"
        s["osps_target_level"] = 1
        fs = h.findings(s, ROOT)
        self.assertTrue(any(x.control == "PRODUCT-STAGE" and x.status == h.INFO for x in fs))

    def test_release_activates_release_conditioned_checks(self):
        s = self.base_state()
        s["release"]["made"] = True
        with tempfile.TemporaryDirectory() as tmpdir:
            tmp = Path(tmpdir)
            (tmp / "README.md").write_text("# Demo\n\n**STATUS: NOT_RELEASED**\n", encoding="utf-8")
            (tmp / "docs").mkdir()
            (tmp / "docs" / "RELEASE.md").write_text("# Release\n\nTBD\n", encoding="utf-8")
            fs = h.findings(s, tmp)
        self.assertTrue(any(x.control == "OSPS-DO-01.01" and x.status == h.GAP for x in fs))

    def test_level_two_reassessment_is_signal_not_auto_promotion(self):
        s = self.base_state()
        s["maintainers_count"] = 2
        s["consistent_users"] = "small"
        s["osps_target_level"] = 1
        fs = h.findings(s, ROOT)
        self.assertTrue(any(x.control == "OSPS-MATURITY" and x.status == h.REASSESS for x in fs))
        self.assertEqual(s["osps_target_level"], 1)

    def test_external_controls_remain_unknown(self):
        s = self.base_state()
        fs = h.findings(s, ROOT)
        self.assertTrue(any(x.control == "OSPS-AC-03.01" and x.status == h.UNKNOWN for x in fs))

    def test_multistack_test_detection(self):
        with tempfile.TemporaryDirectory() as tmpdir:
            tmp = Path(tmpdir)
            (tmp / "tests").mkdir()
            (tmp / "tests" / "AppTests.cs").write_text("// test", encoding="utf-8")
            (tmp / "tests" / "test_harness.py").write_text("# harness", encoding="utf-8")
            (tmp / "spec").mkdir()
            (tmp / "spec" / "user_spec.rb").write_text("# spec", encoding="utf-8")
            (tmp / "src").mkdir()
            (tmp / "src" / "app.test.ts").write_text("// colocated", encoding="utf-8")
            (tmp / "src" / "main.ts").write_text("// source", encoding="utf-8")
            found = h.project_test_files(tmp)
            names = {p.name for p in found}
            self.assertIn("AppTests.cs", names)
            self.assertIn("user_spec.rb", names)
            self.assertIn("app.test.ts", names)
            self.assertNotIn("main.ts", names)
            self.assertNotIn("test_harness.py", names)

    def test_agnostic_source_detection(self):
        with tempfile.TemporaryDirectory() as tmpdir:
            tmp = Path(tmpdir)
            self.assertFalse(h.source_files_present(tmp))
            (tmp / "cmd").mkdir()
            (tmp / "cmd" / "main.go").write_text("package main", encoding="utf-8")
            self.assertTrue(h.source_files_present(tmp))

    def test_level_three_testing_doc_check(self):
        s = self.base_state()
        s["osps_target_level"] = 3
        fs = h.findings(s, ROOT)
        self.assertTrue(any(x.control == "OSPS-QA-06.02" and x.status == h.PASS for x in fs))

if __name__ == "__main__":
    unittest.main()
