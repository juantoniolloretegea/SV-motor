//! ES: Controles de omisión, sustitución y conservación del contrato de cotejo.
//! EN: Omission, substitution and compatibility tests for the comparison contract.
use super::{compare, json, Value, REQUIRED};

fn baseline(n: usize) -> Value {
    let v = vec![0; n];
    json!({
        "traza": {
            "C_frame": v, "gamma_h_labels": {}, "C_gob": v, "A_agente": v,
            "U_irr": [], "gobernable": true
        },
        "dictamen": {"k3": "APTO", "politica": "CERRAR_FRAME"}
    })
}

fn check(left: &Value, right: &Value) -> Value {
    compare(&[left.to_string(), right.to_string()])
}

#[test]
fn empty_or_unreadable_inputs_have_no_evidence() {
    for s in ["{}", "null", "[]", "false", "{", ""] {
        let r = compare(&[s.into(), s.into()]);
        assert_eq!(r["verificado"], false);
        assert_eq!(r["campos_auditados"], 0);
        assert_eq!(r["engine_rust"], "?");
    }
}

#[test]
fn omissions_and_nulls_on_either_or_both_sides() {
    let good = baseline(9);
    for f in REQUIRED {
        let path = f.path();
        let (section, name) = path.split_once('.').unwrap();
        for cause in ["AUSENTE", "NULO"] {
            let mut bad = good.clone();
            if cause == "AUSENTE" {
                bad[section].as_object_mut().unwrap().remove(name).unwrap();
            } else {
                bad[section][name] = Value::Null;
            }
            for (a, b) in [(&bad, &bad), (&good, &bad), (&bad, &good)] {
                let r = check(a, b);
                assert_eq!(r["verificado"], false);
                assert_eq!(r["campos_auditados"], 7);
                let d = &r["discrepancias"][0];
                assert_eq!(d["campo"], path);
                if a == &bad {
                    assert_eq!(d["python"], cause);
                }
                if b == &bad {
                    assert_eq!(d["rust"], cause);
                }
            }
        }
    }
}

#[test]
fn vector_types_and_position_are_significant() {
    let good = baseline(9);
    for key in ["C_frame", "C_gob", "A_agente"] {
        for x in [
            json!(false),
            json!(true),
            json!(0.0),
            json!(1.0),
            json!("0"),
            json!("u"),
            json!(null),
            json!(-1),
            json!({}),
        ] {
            let mut bad = good.clone();
            bad["traza"][key][0] = x;
            assert_eq!(check(&bad, &bad)["verificado"], false);
            assert_eq!(check(&good, &bad)["verificado"], false);
        }
        let mut a = good.clone();
        let mut b = good.clone();
        a["traza"][key][0] = json!(1);
        b["traza"][key][1] = json!(1);
        let r = check(&a, &b);
        assert_eq!(r["verificado"], false);
        assert_eq!(r["campos_auditados"], 8);
    }
}

#[test]
fn compare_only_square_vectors_of_matching_length() {
    for n in [0, 1, 4, 8, 10, 15] {
        assert_eq!(check(&baseline(n), &baseline(n))["verificado"], false);
    }
    let mut broken = baseline(9);
    broken["traza"]["C_gob"] = json!(vec![0; 16]);
    assert_eq!(check(&broken, &broken)["verificado"], false);
    for n in [9, 16, 25] {
        let mut a = baseline(n);
        a["domain"] = json!("DEV");
        let mut b = a.clone();
        b["domain"] = json!("CUSTOM");
        b["engine"] = json!("otro");
        let r = check(&a, &b);
        assert_eq!(r["verificado"], true);
        assert_eq!(r["campos_auditados"], 8);
        assert_eq!(r["engine_python"], "?");
        assert_eq!(r["engine_rust"], "otro");
    }
}

#[test]
fn validate_positions_labels_and_verdict_shapes() {
    let mut specimen = baseline(9);
    specimen["traza"]["C_frame"][0] = json!("U");
    specimen["traza"]["gamma_h_labels"] = json!({"1":"irreducible"});
    specimen["traza"]["U_irr"] = json!([1]);
    specimen["traza"]["gobernable"] = json!(false);
    specimen["dictamen"]["k3"] = json!("INDETERMINADO");
    assert_eq!(check(&specimen, &specimen)["verificado"], true);
    for (path, x) in [
        ("/traza/U_irr", json!([1, 1])),
        ("/traza/U_irr", json!([0])),
        ("/traza/U_irr", json!([10])),
        ("/traza/U_irr", json!([true])),
        ("/traza/gamma_h_labels", json!({"01":"resoluble"})),
        ("/traza/gamma_h_labels", json!({"1":"?"})),
        ("/traza/gamma_h_labels", json!({"10":"fronteriza"})),
        ("/traza/gobernable", json!(0)),
        ("/dictamen/k3", json!("APTA")),
        ("/dictamen/politica", json!(" ")),
        ("/dictamen", json!([])),
        ("/traza", json!(false)),
    ] {
        let mut bad = specimen.clone();
        *bad.pointer_mut(path).unwrap() = x;
        assert_eq!(check(&bad, &bad)["verificado"], false);
    }
}

#[test]
fn duplicate_names_are_rejected_before_projection() {
    let good = baseline(9).to_string();
    for key in ["traza", "k3", "gobernable"] {
        let token = format!("\"{key}\":");
        let repeated = good.replacen(&token, &format!("{token}null,{token}"), 1);
        let r = compare(&[repeated, good.clone()]);
        assert_eq!(r["campos_auditados"], 0);
        assert_eq!(r["discrepancias"][0]["python"], "JSON_INVALIDO");
    }
}

#[test]
fn optional_obligations_require_two_producers() {
    let mut a = baseline(9);
    let mut b = a.clone();
    a["dictamen"]["obligaciones"] = json!([{"p":1}]);
    assert_eq!(check(&a, &b)["campos_auditados"], 8);
    assert_eq!(check(&a, &b)["verificado"], true);
    b["dictamen"]["obligaciones"] = json!([]);
    assert_eq!(check(&a, &b)["campos_auditados"], 9);
    assert_eq!(check(&a, &b)["verificado"], false);
    assert_eq!(check(&a, &a)["verificado"], true);
    b["dictamen"]["obligaciones"] = json!(null);
    assert_eq!(check(&b, &b)["verificado"], false);
}

// SPDX-License-Identifier: CC-BY-NC-ND-4.0
// © 2026 Juan Antonio Lloret Egea. Algunos derechos reservados. | ORCID: 0000-0002-6634-3351 | Instituto Tecnológico Virtual de la Inteligencia Artificial para el Español™ (ITVIA) | IA eñ™ – La Biblia de la IA™ | ISSN 2695-6411 | Licencia Creative Commons Atribución-NoComercial-SinDerivadas 4.0 Internacional (CC BY-NC-ND 4.0).
// https://creativecommons.org/licenses/by-nc-nd/4.0/legalcode.es
