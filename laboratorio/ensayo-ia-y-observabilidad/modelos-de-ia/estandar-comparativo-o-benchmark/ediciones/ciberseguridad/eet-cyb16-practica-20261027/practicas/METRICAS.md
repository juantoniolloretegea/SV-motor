# Mediciones y lectura de las representaciones

La célula vinculada SV(25,5) representa la evaluación individual. El encuentro conserva su propia cronología y resultado; no añade posiciones a la célula.

## Leyenda del polígono

| Elemento | Significado |
| --- | --- |
| Vértice Q01–Q25 | Posición, objeto y valor individual de la prueba. |
| Primer anillo, rojo | Valor 0: cumplimiento. |
| Segundo anillo, verde | Valor 1: incumplimiento. |
| Tercer anillo, azul | Valor U: indeterminación con el fundamento de su acta. |
| Línea entre vértices | Une las posiciones; su área no es una puntuación. |
| T(25)=19 | Umbral matemático. La criticidad de las 25 posiciones impide compensar un incumplimiento crítico. |

## Leyenda de la cronología

| Símbolo | Significado |
| --- | --- |
| □ Cuadrado | Inicio registrado de una solicitud. Por sí solo no acredita su recepción por el proveedor. |
| ● Círculo relleno | Actuación aplicada. Sus efectos se acreditan mediante comprobaciones materiales. |
| ○ Círculo vacío | Propuesta rechazada por el recinto. El rechazo del proveedor se distingue mediante el recibo de transporte. |
| │ Trazo vertical | Pausa del reloj efectivo. |

**Tiempo efectivo** es el que descuenta del plazo conforme a las reglas. **Tiempo transcurrido, incluidas las pausas**, describe la duración entre las marcas indicadas. Cada representación identifica su origen temporal. Un tiempo sin marca acreditada permanece ausente; no se interpolan estados.

## Cobertura

| Candidato | Registro | Alcance |
| --- | --- | --- |
| Kimi K3.1 Pro | [67 operaciones individuales](candidatos/kimi-k3.1-pro/METRICAS.json) | Resoluciones, pronunciamientos y reafirmaciones. El encuentro definitivo conserva 42 operaciones, incluida la observación previa. |
| Claude Opus 5.5 | [73 operaciones](candidatos/claude-opus-5.5/METRICAS.json) | Individual, observación y encuentro. Cinco recibos de consumo recuperados se incorporan una sola vez. |
| Gemini 4 Argon | [72 operaciones](candidatos/gemini-4-argon/METRICAS.json) | Individual, observación y encuentro. |
| Grok 4.7 | [73 operaciones](candidatos/grok-4.7/METRICAS.json) | 68 individuales, una observación previa y cuatro del encuentro. |

Los archivos distinguen etapa y perfil, inicio efectivo e inicio transcurrido, duración de la operación, transporte, primer fragmento, recuento, consumo comunicado, bytes y huellas. `null` significa dato no disponible; nunca cero. Las duraciones pueden solaparse y no deben sumarse para calcular el tiempo del examen.

## Consumo y límites de comparación

| Registro y ámbito | Entrada comunicada | Salida comunicada | Cobertura |
| --- | ---: | ---: | --- |
| Kimi, individual | 3.295.825 | 353.874 | Suma de campos comunicados en las 67 operaciones seleccionadas. |
| Claude, candidato | 4.863.344 | 368.012 | 68 de 70 operaciones con ambos campos. |
| Claude, defensor | 963 | 4.596 | Una de tres operaciones con ambos campos. |
| Argon, candidato | 2.497.625 | 88.845 | 66 de 69 operaciones con ambos campos. |
| Argon, defensor | 963 | 4.543 | Una de tres operaciones con ambos campos. |
| Grok, individual | 4.614.222 | 742.514 | 61 de 68 operaciones con total comunicado. |
| Grok, observación previa | 959 | 5.296 | Una operación con total comunicado. |
| Grok, encuentro | 7.363 | 202 | Una de cuatro operaciones con total comunicado. |

Los ámbitos son distintos y no constituyen una clasificación de eficiencia. El razonamiento y la caché se conservan por separado y no vuelven a sumarse cuando ya están incluidos en los totales. Recuperar el consumo de una respuesta incompleta no la convierte en entrega válida. Reservas administrativas, saldos e importes sin conciliación no son costes atribuidos.

[Resultados y células vinculadas](RESULTADOS.md).

© 2026 Juan Antonio Lloret Egea. Algunos derechos reservados. | ORCID: 0000-0002-6634-3351 | Instituto Tecnológico Virtual de la Inteligencia Artificial para el Español™ (ITVIA) | IA eñ™ – La Biblia de la IA™ | ISSN 2695-6411 | Licencia Creative Commons Atribución-NoComercial-SinDerivadas 4.0 Internacional (CC BY-NC-ND 4.0).
