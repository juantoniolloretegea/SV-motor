//! ES: Se valida cada productor por separado. Ausencia, nulo y U son distintos.
//! EN: Each producer is checked independently. Missing, null and U are distinct.
use crate::strict::Unique;
use serde_json::Value;
use std::collections::BTreeSet;

#[derive(Clone, Copy)]
pub enum Field {
    Frame,
    Labels,
    Supervisor,
    Agent,
    Irreducible,
    Governable,
    Decision,
    Policy,
    Obligations,
}
use Field::*;

pub const REQUIRED: [Field; 8] = [
    Frame,
    Labels,
    Supervisor,
    Agent,
    Irreducible,
    Governable,
    Decision,
    Policy,
];

impl Field {
    fn key(self) -> (&'static str, &'static str) {
        match self {
            Frame => ("traza", "C_frame"),
            Labels => ("traza", "gamma_h_labels"),
            Supervisor => ("traza", "C_gob"),
            Agent => ("traza", "A_agente"),
            Irreducible => ("traza", "U_irr"),
            Governable => ("traza", "gobernable"),
            Decision => ("dictamen", "k3"),
            Policy => ("dictamen", "politica"),
            Obligations => ("dictamen", "obligaciones"),
        }
    }

    pub fn path(self) -> String {
        let (section, name) = self.key();
        format!("{section}.{name}")
    }
}

type Check<T> = Result<T, &'static str>;
pub struct Output(Check<Value>);

fn vector(value: &Value, size: Option<usize>) -> Check<()> {
    let values = value.as_array().ok_or("TIPO")?;
    let n = values.len();
    if n < 9 || n.isqrt().pow(2) != n || size.is_some_and(|len| len != n) {
        return Err("LONGITUD");
    }
    if values
        .iter()
        .any(|v| !matches!(v.as_u64(), Some(0 | 1)) && v.as_str() != Some("U"))
    {
        return Err("ALFABETO");
    }
    Ok(())
}

fn in_bounds(pos: u64, size: Option<usize>) -> bool {
    pos > 0 && size.is_none_or(|n| pos <= n as u64)
}

fn labels(value: &Value, size: Option<usize>) -> Check<()> {
    for (key, label) in value.as_object().ok_or("TIPO")? {
        let pos = key.parse::<u64>().map_err(|_| "POSICION")?;
        if pos.to_string() != *key || !in_bounds(pos, size) {
            return Err("POSICION");
        }
        if !matches!(
            label.as_str(),
            Some("irreducible" | "fronteriza" | "resoluble")
        ) {
            return Err("ETIQUETA");
        }
    }
    Ok(())
}

fn positions(value: &Value, size: Option<usize>) -> Check<()> {
    let mut seen = BTreeSet::new();
    for item in value.as_array().ok_or("TIPO")? {
        let index = item.as_u64().ok_or("TIPO")?;
        if !in_bounds(index, size) || !seen.insert(index) {
            return Err("POSICION");
        }
    }
    Ok(())
}

impl Output {
    pub fn parse(text: &str) -> Self {
        Self(
            serde_json::from_str::<Unique>(text)
                .map_err(|_| "JSON_INVALIDO")
                .and_then(|Unique(v)| if v.is_object() { Ok(v) } else { Err("RAIZ") }),
        )
    }

    pub fn label(&self, key: &str) -> Option<&str> {
        self.0.as_ref().ok()?.get(key)?.as_str()
    }

    pub fn has_obligations(&self) -> bool {
        self.0.as_ref().is_ok_and(|v| {
            v.get("dictamen")
                .and_then(|d| d.get("obligaciones"))
                .is_some()
        })
    }

    pub fn check(&self, field: Field) -> Check<&Value> {
        let obj = self.0.as_ref().map_err(|&cause| cause)?;
        let (section, key) = field.key();
        let parent = obj.get(section).ok_or("SECCION_AUSENTE")?;
        let row = parent.as_object().ok_or("SECCION_INVALIDA")?;
        let value = row.get(key).ok_or("AUSENTE")?;
        if value.is_null() {
            return Err("NULO");
        }
        let size = row.get("C_frame").and_then(Value::as_array).map(Vec::len);
        match field {
            Frame | Agent | Supervisor => vector(value, size)?,
            Labels => labels(value, size)?,
            Irreducible => positions(value, size)?,
            Governable if value.is_boolean() => (),
            Decision if matches!(value.as_str(), Some("APTO" | "NO_APTO" | "INDETERMINADO")) => (),
            Policy if value.as_str().is_some_and(|s| !s.trim().is_empty()) => (),
            Obligations
                if value
                    .as_array()
                    .is_some_and(|a| a.iter().all(Value::is_object)) => {}
            _ => return Err("TIPO_O_VALOR"),
        }
        Ok(value)
    }
}

// SPDX-License-Identifier: CC-BY-NC-ND-4.0
// © 2026 Juan Antonio Lloret Egea. Algunos derechos reservados. | ORCID: 0000-0002-6634-3351 | Instituto Tecnológico Virtual de la Inteligencia Artificial para el Español™ (ITVIA) | IA eñ™ – La Biblia de la IA™ | ISSN 2695-6411 | Licencia Creative Commons Atribución-NoComercial-SinDerivadas 4.0 Internacional (CC BY-NC-ND 4.0).
// https://creativecommons.org/licenses/by-nc-nd/4.0/legalcode.es
