"""Exercise the same gate invoked on the measured core report."""

from pathlib import Path
import unittest

from coverage_gate import verify


class GateTests(unittest.TestCase):
    def setUp(self):
        self.path = Path("crates/example/src/lib.rs")
        self.sources = {self.path}
        self.floors = {str(self.path): {"lines": [3, 4], "branches": [2, 2]}}
        self.measured = {
            "lines": {"count": 8, "covered": 6},
            "branches": {"count": 6, "covered": 6},
        }
        self.report = {"data": [{"files": [{
            "filename": str(self.path.resolve()),
            "summary": self.measured,
        }]}]}

    def test_only_a_declared_absent_branch_counter_permits_a_line_only_report(self):
        self.measured["branches"] = {"covered": 0, "count": 0}
        self.floors[str(self.path)]["branches"] = None
        verify(self.report, self.floors, self.sources)
        self.measured["branches"]["count"] = 1
        with self.assertRaises(ValueError):
            verify(self.report, self.floors, self.sources)

    def test_equal_or_better_coverage_passes_without_rounding(self):
        verify(self.report, self.floors, self.sources)
        self.measured["lines"]["covered"] = 8
        verify(self.report, self.floors, self.sources)

    def test_either_metric_failing_is_fatal_even_with_a_wrong_percent_field(self):
        for metric in ("lines", "branches"):
            with self.subTest(metric=metric):
                self.setUp()
                self.measured[metric]["percent"] = 100
                self.measured[metric]["covered"] -= 1
                with self.assertRaises(ValueError):
                    verify(self.report, self.floors, self.sources)

    def test_missing_unpinned_or_duplicated_sources_fail(self):
        with self.assertRaises(ValueError):
            verify(self.report, self.floors, self.sources | {Path("new.rs")})
        with self.assertRaises(ValueError):
            verify(self.report, self.floors, set())
        files = self.report["data"][0]["files"]
        files *= 2
        with self.assertRaises(ValueError):
            verify(self.report, self.floors, self.sources)
        files.clear()
        with self.assertRaises(ValueError):
            verify(self.report, self.floors, self.sources)

    def test_empty_or_impossible_counts_do_not_pass(self):
        for covered, total in [(0, 0), (9, 8), (-1, 8), (None, 8), (True, 1)]:
            with self.subTest(covered=covered, total=total):
                self.measured["branches"] = {"covered": covered, "count": total}
                with self.assertRaises(ValueError):
                    verify(self.report, self.floors, self.sources)


class ScopeTests(unittest.TestCase):
    def test_measurements_have_separate_sources_and_baseline(self):
        from coverage_gate import sources
        tracked = sources("research")
        self.assertIn(Path("research/src/build.rs"), tracked)
        self.assertNotIn(Path("research/src/studio.rs"), tracked)
        self.assertNotIn(Path("research/src/sync.rs"), tracked)
        self.assertTrue(sources("core").isdisjoint(tracked))
        with self.assertRaises(ValueError):
            sources("typo")
