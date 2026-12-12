"""Interfaz histórica de cotejo. El comprobador local de Rust valida y compara.

A comparison reports agreement on the specified fields only. It cannot
establish producer identity or certify the correctness of a calculation.
"""
from dataclasses import dataclass, field
import json
from pathlib import Path
import subprocess
import sys
from typing import Any, Dict, List


@dataclass
class ComparisonResult:
    """
    Resultado de la comparación entre dos salidas JSON canónicas.

    verificado: True si los ocho campos son válidos y no hay discrepancias.
    discrepancias: lista de campos que difieren, con valor Python y valor Rust.
    campos_auditados: número de campos comparados.
    """
    verificado:       bool
    discrepancias:    List[Dict[str, Any]] = field(default_factory=list)
    campos_auditados: int = 0
    engine_python:    str = "?"
    engine_rust:      str = "?"
    domain:           str = ""

    def to_dict(self) -> Dict[str, Any]:
        return {
            "verificado":       self.verificado,
            "campos_auditados": self.campos_auditados,
            "engine_python":    self.engine_python,
            "engine_rust":      self.engine_rust,
            "domain":           self.domain,
            "discrepancias":    self.discrepancias,
            "dictamen_comparacion": (
                "DOBLE_VARA_PASS" if self.verificado else "DOBLE_VARA_FAIL"
            ),
        }

    def to_json(self, indent: int = 2) -> str:
        return json.dumps(self.to_dict(), ensure_ascii=False, indent=indent)


def compare(
    json_python: str | Dict[str, Any],
    json_rust: str | Dict[str, Any],
) -> ComparisonResult:
    """Envío por entrada estándar. Se conservan las claves repetidas del JSON textual."""
    texts = [
        item if isinstance(item, str) else json.dumps(item, ensure_ascii=True)
        for item in (json_python, json_rust)
    ]
    name = "sv_compare.exe" if sys.platform == "win32" else "sv_compare"
    binary = Path(__file__).resolve().with_name(name)
    # ES: Sin shell ni búsqueda en PATH. Un error de ejecución no es un dictamen.
    # EN: No shell or PATH lookup. Execution failure is not a verdict.
    try:
        proc = subprocess.run(
            [str(binary)],
            input=json.dumps(texts, ensure_ascii=True).encode("ascii"),
            stdout=subprocess.PIPE,
            stderr=subprocess.PIPE,
            check=True,
            creationflags=getattr(subprocess, "CREATE_NO_WINDOW", 0),
        )
    except (OSError, subprocess.CalledProcessError) as exc:
        raise RuntimeError(
            "Comprobador local de Rust no disponible o interrumpido. "
            "Compruebe la instalación de sv-motor (desde fuentes, pip install -e .)."
        ) from exc
    return ComparisonResult(**json.loads(proc.stdout))


def compare_files(path_python: str, path_rust: str) -> ComparisonResult:
    """Compara dos archivos JSON UTF-8 sin reinterpretar sus campos."""
    return compare(
        Path(path_python).read_text(encoding="utf-8"),
        Path(path_rust).read_text(encoding="utf-8"),
    )


def verify_reproducible(
    json_run1: str | Dict[str, Any],
    json_run2: str | Dict[str, Any],
) -> ComparisonResult:
    """
    Verifica que dos ejecuciones del runner Python producen resultados idénticos.
    Útil para confirmar la propiedad de reproducibilidad antes de comparar con Rust.
    """
    return compare(json_run1, json_run2)

# SPDX-License-Identifier: CC-BY-NC-ND-4.0
# © 2026 Juan Antonio Lloret Egea. Algunos derechos reservados. | ORCID: 0000-0002-6634-3351 | Instituto Tecnológico Virtual de la Inteligencia Artificial para el Español™ (ITVIA) | IA eñ™ – La Biblia de la IA™ | ISSN 2695-6411 | Licencia Creative Commons Atribución-NoComercial-SinDerivadas 4.0 Internacional (CC BY-NC-ND 4.0).
# https://creativecommons.org/licenses/by-nc-nd/4.0/legalcode.es
