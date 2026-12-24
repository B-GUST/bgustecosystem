#!/usr/bin/env python3
"""Unit tests for scripts/export_thesis_tables.py (stdlib unittest only).

Run with:
    python3 -m unittest discover -s scripts -v
"""

import importlib.util
import json
import pathlib
import shutil
import unittest
from unittest import mock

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

    def test_corpus_name_keeps_basename_only(self):
        self.assertEqual(export.corpus_name("$BGUST_ROOT/data/eval_corpus.jsonl"), "eval_corpus.jsonl")
        self.assertEqual(export.corpus_name("C:\\data\\code_corpus.jsonl"), "code_corpus.jsonl")
        self.assertEqual(export.corpus_name(None), "")

    def test_number_value_returns_none_for_missing(self):
        self.assertEqual(export.number_value("8.42"), 8.42)
        self.assertEqual(export.number_value(3), 3.0)
        self.assertIsNone(export.number_value(None))
        self.assertIsNone(export.number_value(""))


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


class PerplexitySummaryTest(unittest.TestCase):
    def test_columns_short_run_id_and_corpus_basename(self):
        columns, rows = export.build_perplexity_summary(export.DEMO_PERPLEXITY)
        self.assertEqual(
            columns,
            [
                "experiment",
                "run_id",
                "backend",
                "corpus",
                "evaluated_tokens",
                "mean_nll",
                "perplexity",
                "bits_per_byte",
                "tokens_per_sec",
                "state_memory_constant",
            ],
        )
        self.assertEqual(len(rows), 4)
        first = dict(zip(columns, rows[0]))
        self.assertEqual(first["experiment"], "revmamba2-q4")
        self.assertEqual(first["run_id"], "8f2a1c4d")
        self.assertEqual(first["backend"], "cuda-resident")
        self.assertEqual(first["corpus"], "eval_corpus.jsonl")
        self.assertEqual(first["evaluated_tokens"], "65536")
        self.assertEqual(first["mean_nll"], "2.1306")
        self.assertEqual(first["perplexity"], "8.42")
        self.assertEqual(first["bits_per_byte"], "0.4735")
        self.assertEqual(first["tokens_per_sec"], "139.8")
        self.assertEqual(first["state_memory_constant"], "3271424")

    def test_rows_sorted_by_experiment_then_ascending_perplexity(self):
        columns, rows = export.build_perplexity_summary(export.DEMO_PERPLEXITY)
        experiment = columns.index("experiment")
        perplexity = columns.index("perplexity")
        self.assertEqual([row[experiment] for row in rows], ["revmamba2-q4", "revmamba2-q4", "revmamba2-q4", "revmamba2-q8"])
        self.assertEqual([row[perplexity] for row in rows[:3]], ["8.42", "9.9", "11.87"])
        self.assertEqual(rows[3][perplexity], "6.05")

    def test_missing_optional_fields_render_empty_cells(self):
        columns, rows = export.build_perplexity_summary([{"run_id": "mlops_runs:abc12345def"}])
        self.assertEqual(len(rows), 1)
        self.assertEqual(rows[0][columns.index("run_id")], "abc12345")
        self.assertEqual(rows[0][columns.index("corpus")], "")
        self.assertEqual(rows[0][columns.index("perplexity")], "")


class ExperimentLeaderboardTest(unittest.TestCase):
    def test_joins_three_tables_and_ranks_by_perplexity(self):
        columns, rows = export.build_experiment_leaderboard(
            export.DEMO_RUNS, export.DEMO_EVALS, export.DEMO_PERPLEXITY
        )
        self.assertEqual(columns[0], "rank")
        self.assertIn("pass_rate_%", columns)
        self.assertIn("state_memory_constant", columns)
        self.assertEqual(len(rows), 3)
        self.assertEqual([row[0] for row in rows], ["1", "2", "3"])
        self.assertEqual(
            [row[columns.index("perplexity")] for row in rows],
            ["6.05", "8.42", "11.87"],
        )
        self.assertEqual(
            [row[columns.index("run_id")] for row in rows],
            ["aa42e7f1", "8f2a1c4d", "1c7b30e5"],
        )
        best = dict(zip(columns, rows[1]))
        self.assertEqual(best["experiment"], "revmamba2-q4")
        self.assertEqual(best["quantization"], "Q4_0")
        self.assertEqual(best["teacher"], "Qwen2.5-Coder-0.5B-Instruct")
        self.assertEqual(best["backend"], "cuda-resident")
        self.assertEqual(best["corpus"], "eval_corpus.jsonl")
        self.assertEqual(best["evaluated_tokens"], "65536")
        self.assertEqual(best["mean_nll"], "2.1306")
        self.assertEqual(best["bits_per_byte"], "0.4735")
        self.assertEqual(best["tokens_per_sec"], "139.8")
        self.assertEqual(best["pass_rate_%"], "94")
        self.assertEqual(best["weighted_score"], "0.91")
        self.assertEqual(best["state_memory_constant"], "3271424")

    def test_lowest_perplexity_record_wins_per_run(self):
        columns, rows = export.build_experiment_leaderboard(
            export.DEMO_RUNS, export.DEMO_EVALS, export.DEMO_PERPLEXITY
        )
        by_run = {row[columns.index("run_id")]: dict(zip(columns, row)) for row in rows}
        # run 8f2a1c4d has two corpora (8.42 and 9.9): only the 8.42 one is kept.
        self.assertEqual(by_run["8f2a1c4d"]["perplexity"], "8.42")
        self.assertEqual(by_run["8f2a1c4d"]["corpus"], "eval_corpus.jsonl")

    def test_inner_join_drops_runs_missing_any_table(self):
        evals = [row for row in export.DEMO_EVALS if export.record_key(row["run_id"]) != "8f2a1c4d9be0"]
        columns, rows = export.build_experiment_leaderboard(export.DEMO_RUNS, evals, export.DEMO_PERPLEXITY)
        run_ids = [row[columns.index("run_id")] for row in rows]
        self.assertEqual(sorted(run_ids), ["1c7b30e5", "aa42e7f1"])
        orphan = [{"run_id": "mlops_runs:deadbeef0000", "experiment": "ghost", "perplexity": 1.0}]
        columns, rows = export.build_experiment_leaderboard(export.DEMO_RUNS, evals, export.DEMO_PERPLEXITY + orphan)
        self.assertNotIn("deadbeef", [row[columns.index("run_id")] for row in rows])

    def test_ties_break_on_descending_pass_rate(self):
        runs = [
            {"id": "mlops_runs:aaa11111111", "experiment": "exp", "quantization": "Q4", "teacher": "t1"},
            {"id": "mlops_runs:bbb22222222", "experiment": "exp", "quantization": "Q8", "teacher": "t2"},
        ]
        evals = [
            {"run_id": "mlops_runs:aaa11111111", "pass_rate": 0.5},
            {"run_id": "mlops_runs:bbb22222222", "pass_rate": 0.9},
        ]
        perplexity = [
            {"run_id": "mlops_runs:aaa11111111", "perplexity": 5.0},
            {"run_id": "mlops_runs:bbb22222222", "perplexity": 5.0},
        ]
        columns, rows = export.build_experiment_leaderboard(runs, evals, perplexity)
        self.assertEqual([row[columns.index("run_id")] for row in rows], ["bbb22222", "aaa11111"])

    def test_highest_pass_rate_eval_row_wins_per_run(self):
        runs = [{"id": "mlops_runs:aaa11111111", "experiment": "exp"}]
        evals = [
            {"run_id": "mlops_runs:aaa11111111", "suite": "low", "pass_rate": 0.10, "weighted_score": 0.1},
            {"run_id": "mlops_runs:aaa11111111", "suite": "high", "pass_rate": 0.95, "weighted_score": 0.9},
        ]
        perplexity = [{"run_id": "mlops_runs:aaa11111111", "perplexity": 5.0}]
        columns, rows = export.build_experiment_leaderboard(runs, evals, perplexity)
        self.assertEqual(len(rows), 1)
        self.assertEqual(rows[0][columns.index("pass_rate_%")], "95")
        self.assertEqual(rows[0][columns.index("weighted_score")], "0.9")

    def test_missing_perplexity_sorts_last(self):
        runs = [
            {"id": "mlops_runs:aaa11111111", "experiment": "exp"},
            {"id": "mlops_runs:bbb22222222", "experiment": "exp"},
        ]
        evals = [
            {"run_id": "mlops_runs:aaa11111111", "pass_rate": 0.9},
            {"run_id": "mlops_runs:bbb22222222", "pass_rate": 0.1},
        ]
        perplexity = [
            {"run_id": "mlops_runs:aaa11111111", "perplexity": None},
            {"run_id": "mlops_runs:bbb22222222", "perplexity": 2.0},
        ]
        columns, rows = export.build_experiment_leaderboard(runs, evals, perplexity)
        self.assertEqual([row[columns.index("run_id")] for row in rows], ["bbb22222", "aaa11111"])


class SurrealFetchTest(unittest.TestCase):
    class _FakeResponse:
        def __init__(self, payload):
            self._payload = payload

        def __enter__(self):
            return self

        def __exit__(self, *exc_info):
            return False

        def read(self):
            return json.dumps(self._payload).encode("utf-8")

    def test_surreal_query_tolerates_missing_table(self):
        payload = [{"status": "ERR", "detail": "The table 'mlops_perplexity' does not exist"}]
        with mock.patch.object(export.urllib.request, "urlopen", return_value=self._FakeResponse(payload)):
            rows = export.surreal_query("http://127.0.0.1:8000", "ns", "db", "u", "p", "SELECT * FROM mlops_perplexity;", 5.0)
        self.assertEqual(rows, [])

    def test_surreal_query_raises_on_real_errors(self):
        payload = [{"status": "ERR", "detail": "parse error at line 1"}]
        with mock.patch.object(export.urllib.request, "urlopen", return_value=self._FakeResponse(payload)):
            with self.assertRaises(ValueError):
                export.surreal_query("http://127.0.0.1:8000", "ns", "db", "u", "p", "SELECT * FROM mlops_runs;", 5.0)

    def test_fetch_tables_queries_perplexity_and_returns_five_tables(self):
        queries = []

        def fake_query(url, ns, db, user, password, query, timeout):
            queries.append(query)
            if "mlops_perplexity" in query:
                return []
            if "mlops_runs" in query:
                return list(export.DEMO_RUNS)
            if "mlops_metrics" in query:
                return list(export.DEMO_METRICS)
            if "mlops_model_versions" in query:
                return list(export.DEMO_MODEL_VERSIONS)
            return list(export.DEMO_EVALS)

        with mock.patch.object(export, "surreal_query", side_effect=fake_query):
            fetched = export.fetch_tables(("http://x", "ns", "db", "u", "p", 5.0), "revmamba2-q8")
        runs, metrics, evals, versions, perplexity = fetched
        self.assertEqual(len(runs), 3)
        self.assertEqual(perplexity, [])
        self.assertIn("SELECT * FROM mlops_perplexity WHERE experiment = 'revmamba2-q8';", queries)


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
            "perplexity_summary": export.build_perplexity_summary(export.DEMO_PERPLEXITY),
            "experiment_leaderboard": export.build_experiment_leaderboard(
                export.DEMO_RUNS, export.DEMO_EVALS, export.DEMO_PERPLEXITY
            ),
        }

    def _names(self):
        return ("runs_summary", "evals_summary", "model_versions", "perplexity_summary", "experiment_leaderboard")

    def test_demo_writes_all_formats(self):
        code = export.main(["--demo", "--out-dir", str(self.out_dir), "--formats", "csv,md,tex"])
        self.assertEqual(code, 0)
        for name in self._names():
            for fmt in ("csv", "md", "tex"):
                self.assertTrue((self.out_dir / ("%s.%s" % (name, fmt))).is_file(), "%s.%s" % (name, fmt))
        self.assertEqual(len(list(self.out_dir.iterdir())), 15)

    def test_experiment_filter_narrows_output(self):
        code = export.main(
            ["--demo", "--experiment", "revmamba2-q8", "--out-dir", str(self.out_dir), "--formats", "csv"]
        )
        self.assertEqual(code, 0)
        text = (self.out_dir / "runs_summary.csv").read_text(encoding="utf-8")
        self.assertEqual(len(text.strip().splitlines()), 2)
        self.assertIn("revmamba2-q8", text)
        self.assertNotIn("revmamba2-q4", text)

    def test_experiment_filter_narrows_perplexity_and_leaderboard(self):
        code = export.main(
            ["--demo", "--experiment", "revmamba2-q8", "--out-dir", str(self.out_dir), "--formats", "csv"]
        )
        self.assertEqual(code, 0)
        perplexity = (self.out_dir / "perplexity_summary.csv").read_text(encoding="utf-8").strip().splitlines()
        self.assertEqual(len(perplexity), 2)
        self.assertIn("revmamba2-q8", perplexity[1])
        self.assertNotIn("revmamba2-q4", "\n".join(perplexity))
        board = (self.out_dir / "experiment_leaderboard.csv").read_text(encoding="utf-8").strip().splitlines()
        self.assertEqual(len(board), 2)
        self.assertTrue(board[1].startswith("1,revmamba2-q8,aa42e7f1"))
        self.assertNotIn("revmamba2-q4", "\n".join(board))

    def test_csv_header_is_exact(self):
        export.render_tables(self._tables(), self.out_dir, ["csv"])
        header = (self.out_dir / "model_versions.csv").read_text(encoding="utf-8").splitlines()[0]
        self.assertEqual(header, "run_id,alias,local_path,minio_uri")

    def test_csv_headers_for_new_tables(self):
        export.render_tables(self._tables(), self.out_dir, ["csv"])
        headers = {
            name: (self.out_dir / ("%s.csv" % name)).read_text(encoding="utf-8").splitlines()[0]
            for name in ("perplexity_summary", "experiment_leaderboard")
        }
        self.assertEqual(
            headers["perplexity_summary"],
            "experiment,run_id,backend,corpus,evaluated_tokens,mean_nll,perplexity,"
            "bits_per_byte,tokens_per_sec,state_memory_constant",
        )
        self.assertEqual(
            headers["experiment_leaderboard"],
            "rank,experiment,run_id,quantization,teacher,backend,corpus,evaluated_tokens,"
            "mean_nll,perplexity,bits_per_byte,tokens_per_sec,pass_rate_%,weighted_score,"
            "state_memory_constant",
        )

    def test_md_has_separator_row(self):
        export.render_tables(self._tables(), self.out_dir, ["md"])
        for name in self._names():
            lines = (self.out_dir / ("%s.md" % name)).read_text(encoding="utf-8").splitlines()
            self.assertTrue(lines[2].startswith("| "), name)
            self.assertIn("---", lines[3], name)

    def test_tex_uses_booktabs(self):
        export.render_tables(self._tables(), self.out_dir, ["tex"])
        for name in self._names():
            text = (self.out_dir / ("%s.tex" % name)).read_text(encoding="utf-8")
            for token in ("\\toprule", "\\midrule", "\\bottomrule", "\\begin{tabular}", "\\end{table}"):
                self.assertIn(token, text, "%s.tex missing %s" % (name, token))

    def test_tex_escapes_percent_in_leaderboard_header(self):
        export.render_tables(self._tables(), self.out_dir, ["tex"])
        text = (self.out_dir / "experiment_leaderboard.tex").read_text(encoding="utf-8")
        self.assertIn("pass\\_rate\\_\\%", text)
        self.assertNotIn("pass_rate_%", text)

    def test_invalid_format_is_rejected(self):
        with self.assertRaises(SystemExit):
            export.main(["--demo", "--out-dir", str(self.out_dir), "--formats", "csv,docx"])


if __name__ == "__main__":
    unittest.main()
