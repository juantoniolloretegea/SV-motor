# Capa Python de verificación y doble vara

## Objeto

Declarar el rol, la arquitectura y los límites de la capa Python de verificación del Sistema Vectorial SV.

## Posición en el motor

El runner de Python produce un JSON canónico local. Un comprobador independiente escrito en Rust compara dos salidas presentadas por el llamante. La ejecución de programas `.svp` y el enlace con la IR v0.2 pertenecen al frente de Lenguaje. El cotejo local sólo demuestra acuerdo en los campos examinados.

## Tres usos legítimos

**1. Verificación cruzada.** Un programador puede ejecutar el runner Python, obtener JSON y contrastarlo con una salida futura del backend Rust mediante un adaptador explícito.

**2. Doble vara local.** Dos implementaciones del mismo álgebra pueden compararse campo a campo cuando comparten expediente y contrato de salida.

**3. Universalidad.** Python + JSON hace el SV accesible a otros ecosistemas sin modificar la especificación algebraica ni comprometer la ejecución Rust.

## Separación entre Python y `.svp`/Rust

| Propiedad | Verificación local de Motor | `.svp` + Rust (objetivo de integración) |
|---|---|---|
| Rol | Cotejar salidas | Ejecutar en producción |
| Compilación | Cargo al instalar desde fuentes | Conforme al contrato de Lenguaje |
| Runtime | Python ≥ 3.10 y comprobador instalado | Sin runtime externo |
| JSON output | Canónico local del runner | A definir por puente formal |
| Velocidad | Secundaria | Primaria |

## Esquema JSON canónico local

El runner Python produce un esquema estable y trazable para el frente motor. No debe declararse todavía identidad de esquema con la IR v0.2 del Lenguaje SV mientras el adaptador formal siga abierto.

Ejemplo reproducible con `run_custom([0, "U", 1, 0, 0, 0, 0, 0, 0], {1: {0, 1}, 2: {0}})`. La versión procede del paquete de esta captura. La posición 2 es resoluble y el agente conserva el 1 de la posición 3.

```json
{
  "sv_version": "0.1.8",
  "engine": "python",
  "domain": "CUSTOM",
  "programa": {
    "observables": {},
    "horizonte": {
      "1": [0, 1],
      "2": [0]
    },
    "C_frame_input": [0, "U", 1, 0, 0, 0, 0, 0, 0]
  },
  "traza": {
    "C_frame": [0, "U", 1, 0, 0, 0, 0, 0, 0],
    "gamma_h_labels": {
      "2": "resoluble"
    },
    "C_gob": [0, "U", 0, 0, 0, 0, 0, 0, 0],
    "A_agente": [0, "U", 1, 0, 0, 0, 0, 0, 0],
    "U_irr": [],
    "gobernable": true
  },
  "dictamen": {
    "k3": "NO_APTO",
    "politica": "PROPONER_FORK"
  }
}
```

La U se preserva como cadena `"U"` en el JSON. Nunca se colapsa a 0 o 1.

## Invariantes de diseño

- Sin dependencias externas en el runner.
- Sin estado global.
- `to_dict()` devuelve copia profunda.
- El comparador excluye `engine`, `sv_version` y metadatos de implementación.
- El puente formal con la IR v0.2 del Lenguaje SV sigue abierto y queda registrado como deuda viva.

## Contrato de comparación local

Los dos documentos deben ser objetos JSON. El comprobador detecta claves duplicadas en el texto, incluso dentro de objetos anidados. Un diccionario ya construido no permite reconstruir claves perdidas antes de llamar a la interfaz.

| Campos obligatorios | Control por salida |
|---|---|
| `traza.C_frame`, `traza.C_gob`, `traza.A_agente` | Vectores ordenados de la misma longitud n = b² con b ≥ 3. El formato de salida exige enteros 0 y 1 o la cadena `"U"`. Los booleanos y los números con parte decimal quedan fuera de ese formato. |
| `traza.gamma_h_labels` | Mapa con posiciones decimales desde 1 hasta n y etiquetas `resoluble`, `fronteriza` o `irreducible`. |
| `traza.U_irr`, `traza.gobernable` | Lista de posiciones enteras válidas sin duplicados y un booleano, respectivamente. |
| `dictamen.k3`, `dictamen.politica` | Uno de `APTO`, `NO_APTO` o `INDETERMINADO` y una cadena de política con contenido. |

La entrada de `run_custom` admite los alias de texto `"0"` y `"1"`. La traza usa los enteros normalizados que recibe el cálculo. La exigencia de tipo se aplica al intercambio de salidas. Se conserva la admisión del núcleo de cálculo.

`campos_auditados` cuenta pares válidos, aunque sus valores difieran. Un campo obligatorio ausente, nulo o mal formado impide el acuerdo incluso si la carencia es idéntica en ambas salidas. Cada incidencia identifica el campo y el lado afectado. Dos objetos vacíos producen cero pares y un cotejo fallido. Cuando ambas salidas incluyen `dictamen.obligaciones`, se coteja también esa lista de objetos. Si sólo una la aporta, quedan ocho campos y el resultado no se extiende a las obligaciones.

Se conserva el caso DV6 de acuerdo algebraico entre etiquetas de dominio distintas. Los nombres de motor y dominio son informativos. El signo `?` señala una etiqueta desconocida. Quien pretenda demostrar equivalencia entre implementaciones debe comprobar por separado el origen, el programa, el horizonte y el expediente. Dos salidas coincidentes pueden compartir un error de cálculo.

## Construcción y comprobación

Para instalar desde fuentes se necesitan Python ≥ 3.10, Rust estable ≥ 1.85, Cargo y el enlazador de la plataforma. La instalación editable compila el comprobador junto al paquete. Una rueda compatible ya lo incorpora. El adaptador utiliza su ruta local y entrada estándar. Si el ejecutable falta o se interrumpe, la interfaz señala un error de ejecución y no expide un resultado de conformidad.

```sh
python -m pip install -e ".[dev]"
cargo test --locked --manifest-path rust/comparador/Cargo.toml
python -m pytest -q --cov=sv_motor --cov-fail-under=90
python laboratorio/etapa_5_verificacion_python/ejecutar_laboratorio_verificacion.py
```

[Pruebas del contrato](../../rust/comparador/src/tests.rs) · [Registro de evolución técnica](../calidad/REGISTRO_EVOLUCION_TECNICA_PROYECTO.csv)

© 2026 Juan Antonio Lloret Egea. Algunos derechos reservados. | ORCID: 0000-0002-6634-3351 | Instituto Tecnológico Virtual de la Inteligencia Artificial para el Español™ (ITVIA) | IA eñ™ – La Biblia de la IA™ | ISSN 2695-6411 | Licencia Creative Commons Atribución-NoComercial-SinDerivadas 4.0 Internacional (CC BY-NC-ND 4.0).

https://creativecommons.org/licenses/by-nc-nd/4.0/legalcode.es
