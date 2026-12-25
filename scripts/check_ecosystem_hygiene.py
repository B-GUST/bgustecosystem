#!/usr/bin/env python3
"""Higiene del ecosistema B-GUST (Fase 5): rutas personales, licencias y TOML.

Chequeos (solo biblioteca estándar):

  1. Cero rutas personales en los archivos del ecosistema: el home del
     desarrollador bajo /home/... y el árbol de homes de macOS.
  2. Presencia de LICENSE, NOTICE y CREDITS.md en la raíz.
  3. Validez básica de bgust.toml.example según la gramática TOML-lite
     que el propio archivo documenta: secciones planas [nombre], claves
     `clave = valor`, cadenas básicas o literales, enteros con separador
     `_` opcional y arrays de cadenas en una sola línea; sin tablas
     anidadas, booleanos ni arrays multilínea.

Uso:
    python3 scripts/check_ecosystem_hygiene.py              # revisa la raíz del repo
    python3 scripts/check_ecosystem_hygiene.py --root DIR   # revisa otra raíz
    python3 scripts/check_ecosystem_hygiene.py --self-test  # ejecuta los unittest embebidos

Código de salida: 0 si todo pasa, 1 si hay hallazgos (o falla un test).

Ámbito del escaneo: los archivos que viajan con el ecosistema. Los
directorios de uso local exclusivo listados en .gitignore (.aiyoucli/,
.GCC/, .claude/, target/, venv/, ...) guardan artefactos de máquina o de
agentes y quedan fuera del alcance, igual que en el repositorio público.
"""

from __future__ import annotations

import argparse
import os
import re
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

# --------------------------------------------------------------------------
# Patrones de rutas personales. Se arman por fragmentos para que este
# propio script no contenga las cadenas literales que busca.
# --------------------------------------------------------------------------
PERSONAL_PATTERNS = (
    re.compile(re.escape("/home/" + "august")),
    re.compile(re.escape("/" + "Users" + "/")),
)

# --------------------------------------------------------------------------
# Alcance del escaneo
# --------------------------------------------------------------------------
LOCAL_ONLY_DIRS = frozenset(
    {
        ".git",
        ".aiyoucli",
        ".GCC",
        ".claude",
        ".metrics",
        "target",
        "venv",
        ".venv",
        "node_modules",
        "__pycache__",
        "secrets",
        "models",
        "downloads",
        "logs",
    }
)

MAX_FILE_BYTES = 2 * 1024 * 1024

REQUIRED_ROOT_FILES = ("LICENSE", "NOTICE", "CREDITS.md")

# --------------------------------------------------------------------------
# Gramática TOML-lite de bgust.toml.example
# --------------------------------------------------------------------------
VALID_PRESETS = frozenset(
    {"cpu_only", "laptop_6gb", "workstation_16gb", "server_24gb", "custom"}
)
VALID_DEVICES = frozenset({"cpu", "cuda"})
VALID_QUANTS = frozenset({"q4_0", "q8_0", "f32", "iq4_xs"})

_INT_RE = re.compile(r"^[+-]?\d[\d_]*$")
_LITERAL_STR_RE = re.compile(r"^'[^'\n]*'$")
_SECTION_RE = re.compile(r"^\[([A-Za-z0-9_-]+)\]$")
_KEY_RE = re.compile(r"^([A-Za-z_][A-Za-z0-9_-]*)\s*=\s*(.+)$")
_ARRAY_ITEM_RE = re.compile(r"""\s*("(?:[^"\\]|\\.)*"|'[^'\n]*')\s*(,?)""")

# Claves del [profile] con restricciones de dominio (nombre, tipo, mínimo).
_PROFILE_INT_MIN = {"vram_mib": 0, "ram_mib": 0, "threads": 1}
_PROFILE_ENUMS = {"preset": VALID_PRESETS, "device": VALID_DEVICES, "quant": VALID_QUANTS}


# --------------------------------------------------------------------------
# Escaneo de archivos
# --------------------------------------------------------------------------
def iter_text_files(root: Path):
    """Itera (ruta, texto) de los archivos publicables bajo root.

    Si `root` es un repositorio Git, usa `git ls-files` para inspeccionar
    exclusivamente los archivos versionados (respetando `.gitignore` y
    excluyendo borradores locales no trackeados ni sub-repositorios); en
    directorios sin `.git` (p. ej. pruebas sintéticas) recorre con `os.walk`.
    """
    candidates = []
    if (root / ".git").exists():
        proc = subprocess.run(
            ["git", "-C", str(root), "ls-files", "-z"],
            capture_output=True,
            check=False,
        )
        if proc.returncode == 0:
            for rel in sorted(p for p in proc.stdout.decode("utf-8", errors="ignore").split("\0") if p):
                path = root / rel
                if path.is_file() and not any(part in LOCAL_ONLY_DIRS for part in Path(rel).parts):
                    candidates.append(path)
    if not candidates and not (root / ".git").exists():
        for dirpath, dirnames, filenames in os.walk(root):
            dirnames[:] = sorted(d for d in dirnames if d not in LOCAL_ONLY_DIRS)
            for name in sorted(filenames):
                if name in LOCAL_ONLY_DIRS:
                    continue
                candidates.append(Path(dirpath) / name)

    for path in candidates:
        try:
            if path.stat().st_size > MAX_FILE_BYTES:
                continue
            text = path.read_text(encoding="utf-8")
        except (OSError, UnicodeDecodeError):
            continue
        yield path, text


def find_personal_paths(root: Path):
    """Devuelve (hallazgos, nº de archivos escaneados)."""
    findings = []
    scanned = 0
    for path, text in iter_text_files(root):
        scanned += 1
        rel = path.relative_to(root)
        for pattern in PERSONAL_PATTERNS:
            for match in pattern.finditer(text):
                line = text.count("\n", 0, match.start()) + 1
                findings.append(
                    f"{rel}:{line}: ruta personal encontrada: {match.group(0)!r}"
                )
    return findings, scanned


def check_required_files(root: Path):
    """LICENSE, NOTICE y CREDITS.md presentes y no vacíos en la raíz."""
    findings = []
    for name in REQUIRED_ROOT_FILES:
        path = root / name
        if not path.is_file():
            findings.append(f"falta el archivo obligatorio de la raíz: {name}")
        elif path.stat().st_size == 0:
            findings.append(f"archivo obligatorio vacío: {name}")
    return findings


# --------------------------------------------------------------------------
# Validación TOML-lite de bgust.toml.example
# --------------------------------------------------------------------------
def strip_comment(line: str) -> str:
    """Quita comentarios `#` de línea completa o al final de la línea."""
    result = []
    i, n = 0, len(line)
    while i < n:
        ch = line[i]
        if ch == "#":
            if not result or result[-1] in " \t":
                break
            result.append(ch)
        elif ch == "'":
            end = line.find("'", i + 1)
            if end == -1:
                result.extend(line[i:])
                break
            result.extend(line[i : end + 1])
            i = end
        elif ch == '"':
            j = i + 1
            while j < n:
                if line[j] == "\\":
                    j += 2
                    continue
                if line[j] == '"':
                    break
                j += 1
            result.extend(line[i : min(j + 1, n)])
            i = j
        else:
            result.append(ch)
        i += 1
    return "".join(result).rstrip()


def _check_basic_string(value: str):
    if not (len(value) >= 2 and value.startswith('"') and value.endswith('"')):
        return "cadena básica sin cerrar"
    body = value[1:-1]
    i = 0
    while i < len(body):
        ch = body[i]
        if ch == '"':
            return "comilla doble sin escapar dentro de la cadena"
        if ch == "\\":
            if i + 1 >= len(body) or body[i + 1] not in 'ntr"\\':
                return f"escape no soportado en cadena básica: {value!r}"
            i += 2
            continue
        i += 1
    return None


def _check_quoted_string(value: str):
    if value.startswith("'"):
        return None if _LITERAL_STR_RE.match(value) else "cadena literal sin cerrar"
    return _check_basic_string(value)


def _check_string_array(value: str):
    if not value.endswith("]"):
        return "array sin cerrar (los arrays multilínea no están soportados)"
    body = value[1:-1]
    pos = 0
    while True:
        match = _ARRAY_ITEM_RE.match(body, pos)
        if not match:
            rest = body[pos:].strip()
            return None if rest == "" else f"elemento de array no soportado: {rest!r}"
        err = _check_quoted_string(match.group(1))
        if err:
            return err
        pos = match.end()
        if match.group(2) == "":
            rest = body[pos:].strip()
            return None if rest == "" else f"elemento de array no soportado: {rest!r}"


def classify_value(value: str):
    """None si el valor cumple la gramática TOML-lite, si no un mensaje."""
    if value.startswith("["):
        return _check_string_array(value)
    if value.startswith('"') or value.startswith("'"):
        return _check_quoted_string(value)
    if _INT_RE.match(value):
        return None
    return f"valor no soportado por el parser TOML-lite: {value!r}"


def _string_content(value: str) -> str:
    return value[1:-1] if value[:1] in "\"'" else value


def parse_bgust_example(text: str):
    """Valida el contenido de bgust.toml.example; devuelve hallazgos."""
    findings = []
    sections = set()
    profile: dict[str, str] = {}
    section = None
    for lineno, raw in enumerate(text.splitlines(), 1):
        line = strip_comment(raw)
        stripped = line.strip()
        if not stripped:
            continue
        if stripped.startswith("["):
            match = _SECTION_RE.match(stripped)
            if not match:
                findings.append(
                    f"bgust.toml.example:{lineno}: sección inválida o tabla "
                    f"anidada (no soportada): {stripped!r}"
                )
                section = None
                continue
            section = match.group(1)
            sections.add(section)
            continue
        match = _KEY_RE.match(stripped)
        if not match:
            findings.append(f"bgust.toml.example:{lineno}: línea no reconocida: {stripped!r}")
            continue
        key, value = match.group(1), match.group(2).strip()
        err = classify_value(value)
        if err:
            findings.append(f"bgust.toml.example:{lineno}: {err}")
            continue
        if section == "profile":
            profile[key] = value

    if "profile" not in sections:
        findings.append("bgust.toml.example: falta la sección [profile]")

    for key, allowed in _PROFILE_ENUMS.items():
        if key in profile and _string_content(profile[key]) not in allowed:
            findings.append(
                f"bgust.toml.example: {key} = {_string_content(profile[key])!r} "
                f"fuera de {sorted(allowed)}"
            )
    for key, minimum in _PROFILE_INT_MIN.items():
        if key not in profile:
            continue
        value = profile[key].replace("_", "")
        if not _INT_RE.match(profile[key]):
            findings.append(f"bgust.toml.example: {key} debe ser un entero")
        elif int(value) < minimum:
            findings.append(f"bgust.toml.example: {key} debe ser >= {minimum}")
    return findings


def check_bgust_example(root: Path):
    path = root / "bgust.toml.example"
    if not path.is_file():
        return ["falta bgust.toml.example en la raíz"]
    try:
        text = path.read_text(encoding="utf-8")
    except (OSError, UnicodeDecodeError) as exc:
        return [f"bgust.toml.example ilegible: {exc}"]
    return parse_bgust_example(text)


def run_checks(root: Path):
    """Ejecuta todos los chequeos; devuelve [(etiqueta, hallazgos), ...]."""
    personal, scanned = find_personal_paths(root)
    return [
        (f"rutas personales ({scanned} archivos)", personal),
        ("archivos obligatorios de la raíz", check_required_files(root)),
        ("bgust.toml.example", check_bgust_example(root)),
    ]


def all_findings(root: Path):
    return [item for _, findings in run_checks(root) for item in findings]


# --------------------------------------------------------------------------
# Tests embebidos (stdlib unittest)
# --------------------------------------------------------------------------
_GOOD_TOML = """\
# bgust.toml.example de prueba
[profile]
preset = "custom"
device = "cpu"
vram_mib = 0
ram_mib = 8_192
threads = 4
quant = "q4_0"
models_dir = "$XDG_DATA_HOME/bgust/models"
surrealdb_endpoint = "127.0.0.1:8001"
enabled_services = ["infer", "ui",]  # coma final permitida
"""

_GOOD_FILES = {
    "LICENSE": "licencia\n",
    "NOTICE": "aviso\n",
    "CREDITS.md": "creditos\n",
    "bgust.toml.example": _GOOD_TOML,
}

# Contenido con rutas personales, armado por fragmentos.
_HOME_PATH = 'ruta = "' + "/home/" + "august" + '/code/x"'
_MAC_PATH = 'ruta = "' + "/" + "Users" + "/" + 'alguien/x"'


class HygieneCheckTest(unittest.TestCase):
    def _make_root(self, files: dict) -> Path:
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        root = Path(tmp.name)
        for rel, content in files.items():
            path = root / rel
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(content, encoding="utf-8")
        return root

    def _root_with(self, **overrides) -> Path:
        files = dict(_GOOD_FILES)
        files.update(overrides)
        return self._make_root(files)

    # -- rutas personales --------------------------------------------------
    def test_clean_tree_passes(self):
        root = self._root_with()
        self.assertEqual(all_findings(root), [])

    def test_flags_personal_home_path(self):
        root = self._root_with(**{"ruta.txt": _HOME_PATH + "\n"})
        findings, _ = find_personal_paths(root)
        self.assertEqual(len(findings), 1)
        self.assertIn("ruta.txt:1", findings[0])

    def test_flags_personal_macos_path(self):
        root = self._root_with(**{"ruta.txt": _MAC_PATH + "\n"})
        findings, _ = find_personal_paths(root)
        self.assertEqual(len(findings), 1)

    def test_ignores_local_only_dirs(self):
        root = self._root_with(**{".aiyoucli/plan.md": _HOME_PATH + "\n"})
        self.assertEqual(all_findings(root), [])

    def test_skips_binary_files(self):
        tmp = self._make_root(_GOOD_FILES)
        blob = tmp / "modelo.bin"
        blob.write_bytes(b"\xff\xfe\x00" + _HOME_PATH.encode()[:20])
        self.assertEqual(all_findings(tmp), [])

    # -- archivos obligatorios --------------------------------------------
    def test_missing_required_file_is_flagged(self):
        root = self._root_with()
        (root / "NOTICE").unlink()
        findings = check_required_files(root)
        self.assertEqual(len(findings), 1)
        self.assertIn("NOTICE", findings[0])

    def test_empty_required_file_is_flagged(self):
        root = self._root_with(**{"LICENSE": ""})
        findings = check_required_files(root)
        self.assertEqual(len(findings), 1)

    # -- bgust.toml.example -----------------------------------------------
    def test_accepts_supported_syntax(self):
        self.assertEqual(parse_bgust_example(_GOOD_TOML), [])

    def test_accepts_literal_strings_and_escapes(self):
        text = "[profile]\npath = 'C:\\datos'\nmsg = \"a\\tb\\\"c\"\n"
        self.assertEqual(parse_bgust_example(text), [])

    def test_rejects_nested_table(self):
        findings = parse_bgust_example("[profile]\n[a.b]\nx = 1\n")
        self.assertTrue(any("anidada" in f for f in findings))

    def test_rejects_boolean_value(self):
        findings = parse_bgust_example("[profile]\nflag = true\n")
        self.assertTrue(any("no soportado" in f for f in findings))

    def test_rejects_multiline_array(self):
        findings = parse_bgust_example('[profile]\nservices = ["a",\n"b"]\n')
        self.assertTrue(any("sin cerrar" in f for f in findings))

    def test_rejects_unsupported_escape(self):
        findings = parse_bgust_example('[profile]\nmsg = "a\\qb"\n')
        self.assertTrue(any("escape" in f for f in findings))

    def test_rejects_missing_profile_section(self):
        findings = parse_bgust_example("[otra]\nx = 1\n")
        self.assertTrue(any("[profile]" in f for f in findings))

    def test_rejects_unknown_preset_and_device(self):
        text = '[profile]\npreset = "nuclear"\ndevice = "tpu"\nquant = "q2"\n'
        findings = parse_bgust_example(text)
        self.assertEqual(len(findings), 3)

    def test_rejects_bad_int_domain(self):
        text = '[profile]\nthreads = 0\nvram_mib = -1\nram_mib = "x"\n'
        findings = parse_bgust_example(text)
        self.assertEqual(len(findings), 3)

    def test_checks_full_example(self):
        root = self._root_with()
        self.assertEqual(check_bgust_example(root), [])

    # -- integración ------------------------------------------------------
    def test_repository_root_is_clean(self):
        root = Path(__file__).resolve().parent.parent
        self.assertEqual(all_findings(root), [])


# --------------------------------------------------------------------------
# CLI
# --------------------------------------------------------------------------
def main(argv=None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument(
        "--root",
        type=Path,
        default=Path(__file__).resolve().parent.parent,
        help="raíz del ecosistema a revisar (por defecto, la raíz del repo)",
    )
    parser.add_argument(
        "--self-test",
        action="store_true",
        help="ejecuta los unittest embebidos en lugar de los chequeos",
    )
    args = parser.parse_args(argv)

    if args.self_test:
        suite = unittest.TestLoader().loadTestsFromModule(sys.modules[__name__])
        result = unittest.TextTestRunner(verbosity=2).run(suite)
        return 0 if result.wasSuccessful() else 1

    root = args.root.resolve()
    print(f"check_ecosystem_hygiene: raíz = {root}")
    failed = False
    for label, findings in run_checks(root):
        if findings:
            failed = True
            print(f"[FAIL] {label}")
            for item in findings:
                print(f"       - {item}")
        else:
            print(f"[OK]   {label}")
    if failed:
        print("Higiene del ecosistema: HALLAZGOS.")
        return 1
    print("Higiene del ecosistema: OK.")
    return 0


if __name__ == "__main__":
    sys.exit(main())
