//! ES: Cotejo local de dos salidas JSON no fiables, sin autoridad de dominio.
//! EN: Local comparison of two untrusted JSON outputs, without domain authority.
//! stdin: [left_json_text, right_json_text]. stdout: one comparison receipt.
#![forbid(unsafe_code)]
mod strict;
#[cfg(test)]
mod tests;
mod validate;

use serde_json::{json, Value};
use std::io;
use validate::{Field, Output, REQUIRED};

#[derive(Default)]
struct Comparison {
    checked: usize,
    differences: Vec<Value>,
}

impl Comparison {
    fn field(&mut self, field: Field, left: &Output, right: &Output) {
        let a = left.check(field);
        let b = right.check(field);
        let name = field.path();
        match (a, b) {
            (Ok(x), Ok(y)) => {
                self.checked += 1;
                if x != y {
                    let severity =
                        if matches!(field, Field::Decision | Field::Policy | Field::Irreducible) {
                            "ALTA"
                        } else {
                            "MEDIA"
                        };
                    self.differences.push(json!({
                        "campo": name, "python": x, "rust": y, "gravedad": severity
                    }));
                }
            }
            _ => self.differences.push(json!({
                "campo": name, "causa": "ENTRADA_INVALIDA", "gravedad": "ALTA",
                "python": a.err(), "rust": b.err()
            })),
        }
    }
}

fn compare(inputs: &[String; 2]) -> Value {
    let [left, right] = inputs.each_ref().map(|text| Output::parse(text));
    let mut report = Comparison::default();
    for field in REQUIRED {
        report.field(field, &left, &right);
    }
    // ES: Las obligaciones son opcionales y sólo se cotejan si existen en ambas salidas.
    // EN: Obligations are optional. Compare them only when present on both sides.
    if left.has_obligations() && right.has_obligations() {
        report.field(Field::Obligations, &left, &right);
    }
    json!({
        "verificado": report.differences.is_empty() && report.checked >= REQUIRED.len(),
        "campos_auditados": report.checked,
        "discrepancias": report.differences,
        "engine_python": left.label("engine").unwrap_or("?"),
        "engine_rust": right.label("engine").unwrap_or("?"),
        "domain": left.label("domain").or_else(|| right.label("domain")).unwrap_or("?")
    })
}

fn main() -> Result<(), serde_json::Error> {
    let pair: [String; 2] = serde_json::from_reader(io::stdin().lock())?;
    serde_json::to_writer(io::stdout().lock(), &compare(&pair))
}

// SPDX-License-Identifier: CC-BY-NC-ND-4.0
// © 2026 Juan Antonio Lloret Egea. Algunos derechos reservados. | ORCID: 0000-0002-6634-3351 | Instituto Tecnológico Virtual de la Inteligencia Artificial para el Español™ (ITVIA) | IA eñ™ – La Biblia de la IA™ | ISSN 2695-6411 | Licencia Creative Commons Atribución-NoComercial-SinDerivadas 4.0 Internacional (CC BY-NC-ND 4.0).
// https://creativecommons.org/licenses/by-nc-nd/4.0/legalcode.es
