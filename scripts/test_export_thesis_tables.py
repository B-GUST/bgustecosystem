#!/usr/bin/env python3
"""Unit tests for scripts/export_thesis_tables.py (stdlib unittest only).

Run with:
    python3 -m unittest discover -s scripts -v
"""

import importlib.util
import pathlib
import shutil
import unittest

HERE = pathlib.Path(__file__).resolve().parent
MODULE_PATH = HERE / "export_thesis_tables.py"

spec = importlib.util.spec_from_file_location("export_thesis_tables", MODULE_PATH)
export = importlib.util.module_from_spec(spec)
spec.loader.exec_module(export)


class ValueHelpersTest(unittest.TestCase):
    def test_record_key_strips_namespace(self):
        self.assertEqual(export.record_key("mlops_runs:8f2a1c4d9be0"), "8f2a1c4d9be0")
        self.assertEqual(export.record_key("bare"), "bare")

    def test_short_truncates_to_length(self):
        self.assertEqual(export.short("abcdefghij", 8), "abcdefgh")
        self.assertEqual(export.short("", 8), "")
        self.assertEqual(export.short(None, 8), "")

    def test_as_percent_scales_ratios_only(self):
        self.assertEqual(export.as_percent(0.94), 94.0)
        self.assertEqual(export.as_percent(1.0), 100.0)
        self.assertEqual(export.as_percent(87.5), 87.5)
        self.assertEqual(export.as_percent(None), "")

    def test_tex_escape_is_single_pass(self):
        self.assertEqual(export.tex_escape("a_b & 100%"), r"a\_b \& 100\%")
        self.assertEqual(export.tex_escape("C:\\path"), r"C:\textbackslash{}path")

    def test_sql_string_escapes_quotes(self):
        self.assertEqual(export.sql_string("it's"), "'it\\'s'")


class TableBuildersTest(unittest.TestCase):
    def test_runs_summary_columns_and_short_ids(self):
        columns, rows = export.build_runs_summary(export.DEMO_RUNS, export.DEMO_METRICS)
        self.assertEqual(
            columns,
            [
                "experiment",
                "run_id",
                "quantization",
                "teacher",
                "perplexity",
                "tokens_per_sec",
                "ttft_ms",
                "repetition_ratio",
                "corpus_sha256",
                "git_sha",
            ],
        )
        self.assertEqual(len(rows), 3)
        self.assertEqual(rows[0][1], "8f2a1c4d")
        self.assertEqual(rows[0][8], "d2f4a1b8c9e0")
        self.assertEqual(rows[0][9], "96e609c1")

    def test_evals_summary_exposes_o1_state_memory(self):
        columns, rows = export.build_evals_summary(export.DEMO_EVALS)
        self.assertIn("state_memory_constant", columns)
        self.assertIn("pass_rate_%", columns)
        self.assertEqual(rows[0][columns.index("pass_rate_%")], "94")
        self.assertEqual(rows[0][columns.index("state_memory_constant")], "3271424")

    def test_model_versions_columns(self):
        columns, rows = export.build_model_versions(export.DEMO_MODEL_VERSIONS)
        self.assertEqual(columns, ["run_id", "alias", "local_path", "minio_uri"])
        self.assertEqual(len(rows), 3)


class RenderTest(unittest.TestCase):
    def setUp(self):
        self.out_dir = pathlib.Path("/tmp/test_thesis_export_unittest")

    def tearDown(self):
        shutil.rmtree(self.out_dir, ignore_errors=True)

    def _tables(self):
        return {
            "runs_summary": export.build_runs_summary(export.DEMO_RUNS, export.DEMO_METRICS),
            "evals_summary": export.build_evals_summary(export.DEMO_EVALS),
            "model_versions": export.build_model_versions(export.DEMO_MODEL_VERSIONS),
        }

    def test_demo_writes_all_formats(self):
        code = export.main(["--demo", "--out-dir", str(self.out_dir), "--formats", "csv,md,tex"])
        self.assertEqual(code, 0)
        for name in ("runs_summary", "evals_summary", "model_versions"):
            for fmt in ("csv", "md", "tex"):
                self.assertTrue((self.out_dir / ("%s.%s" % (name, fmt))).is_file(), "%s.%s" % (name, fmt))

    def test_experiment_filter_narrows_output(self):
        code = export.main(
            ["--demo", "--experiment", "revmamba2-q8", "--out-dir", str(self.out_dir), "--formats", "csv"]
        )
        self.assertEqual(code, 0)
        text = (self.out_dir / "runs_summary.csv").read_text(encoding="utf-8")
        self.assertEqual(len(text.strip().splitlines()), 2)
        self.assertIn("revmamba2-q8", text)
        self.assertNotIn("revmamba2-q4", text)

    def test_csv_header_is_exact(self):
        export.render_tables(self._tables(), self.out_dir, ["csv"])
        header = (self.out_dir / "model_versions.csv").read_text(encoding="utf-8").splitlines()[0]
        self.assertEqual(header, "run_id,alias,local_path,minio_uri")

    def test_md_has_separator_row(self):
        export.render_tables(self._tables(), self.out_dir, ["md"])
        lines = (self.out_dir / "evals_summary.md").read_text(encoding="utf-8").splitlines()
        self.assertTrue(lines[2].startswith("| "))
        self.assertIn("---", lines[3])

    def test_tex_uses_booktabs(self):
        export.render_tables(self._tables(), self.out_dir, ["tex"])
        text = (self.out_dir / "runs_summary.tex").read_text(encoding="utf-8")
        for token in ("\\toprule", "\\midrule", "\\bottomrule", "\\begin{tabular}", "\\end{table}"):
            self.assertIn(token, text)

    def test_invalid_format_is_rejected(self):
        with self.assertRaises(SystemExit):
            export.main(["--demo", "--out-dir", str(self.out_dir), "--formats", "csv,docx"])


if __name__ == "__main__":
    unittest.main()
