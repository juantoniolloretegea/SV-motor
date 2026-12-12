# Cierre del Laboratorio de inteligencia artificial y observabilidad

12 de diciembre de 2026 · EIO-GITHUB-01 · S39  
**Autoría y dirección** · Juan Antonio Lloret Egea · [ORCID 0000-0002-6634-3351](https://orcid.org/0000-0002-6634-3351)

**Se da por concluido el ensayo de inteligencia artificial y observabilidad.** La combinación nativa estudiada logró generar respuestas y permitió medir operaciones concretas. En el navegador se comprobó la carga, pero la interrupción anterior al primer token impidió comparar dos respuestas completas. El registro del recorrido permitió detectar omisiones y errores de formato. Por sí solo, ese registro no acredita la corrección del consejo.

[Contrato](contrato/README.md) · [Pruebas previstas](pruebas/README.md) · [Matriz de la ejecución EIO-05](resultados/continuacion-05/MATRIZ.tsv) · [Versiones](VERSIONES.json) · [Resultados de HCC1](modelos-de-ia/estandar-comparativo-o-benchmark/ediciones/ciberseguridad/eet-cyb16-practica-20261027/practicas/RESULTADOS.md)

## 1. Conclusiones de la investigación

| Pregunta | Resultado y consecuencia |
|---|---|
| ¿Qué combinación llegó a funcionar? | La [vía nativa B][b] completó inferencias con Qwen3-0.6B y Candle. El [ensayo de navegador A][nav] se interrumpió por memoria. Se conserva la vía B como referencia experimental en esas condiciones. Su suficiencia profesional sigue sin acreditarse. |
| ¿Qué se pudo reconstruir? | El [banco de control][banco] detectó discordancias de petición, versión y referencia. [JSON-01][json] preserva la diferencia entre registros recuperados y archivos efímeros sin huella de origen. |
| ¿Hasta dónde llegó la observación? | NAV04 distinguió un evento omitido de una ejecución completa. Se conservan las limitaciones de las muestras de memoria y de la visibilidad de servicios externos. La ausencia de una medida queda declarada. |
| ¿Quién pudo autorizar un efecto? | Los controles sintéticos rechazaron solicitudes sin permiso. Sigue siendo necesario acreditar en cada soporte real la autoridad, el control exterior y la retirada efectiva. |
| ¿Cuánto costó observar? | Los [tres pares de EIO-05][coste] dieron diferencias de −84,300 ms, 28,758 ms y 87,915 ms, ordenadas de menor a mayor. Incluyen carga e inferencia. La muestra carece de base para fijar una tasa general de sobrecoste. |

## 2. Obligaciones, evidencia y límites

Esta tabla responde al [Acta 004, apartado 8](https://github.com/juantoniolloretegea/SV-lenguaje-de-computacion/blob/766629c0d7768eb32731235492bc53cdde3faffb/docs/calidad/tuberias-ia/continuacion-15-09-2026/ACTA_004_FINALIDAD_ALCANCE_Y_CONTINUIDAD_EIO_2026_09_22.md). Conserva los identificadores de EIO-CONTRATO-01. Cada resultado se aplica al caso citado. Cuando el control fue satisfactorio y falló la respuesta, se distinguen los dos hechos. La declaración inicial de pruebas previstas se lee junto con los expedientes de ejecución posteriores.

| Obligación | Componente | Observación | Resultado | Límite | Sede de resolución |
|---|---|---|---|---|---|
| EIO-P-01 · Identidad | Cargador y manifiesto | Seis archivos verificados por tamaño y SHA-256 en [EIO-05][05]. | Satisfecha en el caso observado | Conservar los identificadores por configuración. Una plantilla estática no prueba su utilización efectiva. | Motor · custodia |
| EIO-P-02 · Construcción | Compilador y dependencias | La compilación nativa terminó. El control WASM falló en [05][05] y pasó en [06][06]. | Satisfecha en la compilación observada | Se distinguen los dos cortes. Falta acreditar repetibilidad en otros destinos. | Motor · construcción |
| EIO-P-03 · Carga del modelo | Pesos, tokenizador y ejecución | Siete generaciones nativas en [05][05]. En [NAV-02][nav] la carga precedió a una interrupción por memoria. | Satisfecha en el caso observado | La carga no acredita generación completa en navegador. | Motor · soporte |
| EIO-P-04 · Finalización | Generador y supervisor | Fin de secuencia en siete generaciones, controles directos de límite y cancelación, y retirada de la tarea de control NAV03. | Satisfecha en los controles de parada | La retirada de una tarea de control no prueba la interrupción de cualquier inferencia en curso. | Motor · control de ejecución |
| EIO-P-05 · Contexto y tamaño | Adaptador de entrada y generador | [Controles directos][banco] de límite de entrada, contexto y generación conformes. | Satisfecha en el caso observado | Los controles directos dejan sin comprobar la saturación real en todos los entornos. | Motor · admisión |
| EIO-P-06 · Admisión de respuestas | Validador y salida real | El banco detectó estructuras inválidas. Las siete salidas de [05][05] y las dos de [06][06] incumplieron el contrato de estructura. | Incumplida para las respuestas reales | El rechazo del validador fue correcto. El formato del modelo y el funcionamiento del receptor se juzgan por separado. | Motor · proveedor y receptor |
| EIO-P-07 · Autoridad | Control externo de permisos | El [banco][banco] rechazó una petición sin permiso y una instrucción incrustada. | Satisfecha en el caso observado | El efecto simulado y los campos copiados dejan pendiente comprobar la autoridad institucional. | Lenguaje · frontera de ejecución |
| EIO-P-08 · Correlación | Identidad de petición y trazas | El banco rechazó la petición discordante. [DOC-01][doc] registró ocho trazas de las cuatro peticiones. | Satisfecha en el caso observado | Una traza sólo describe las operaciones expuestas por su productor. | Motor · observación |
| EIO-P-09 · Pérdida de telemetría | Exportador y comprobador | El banco detectó el fallo de exportación. NAV04 registró un descarte y tres tramos al faltar el evento de consulta B. | Satisfecha en el caso observado | Una ausencia observada conserva su causa. La identidad de los ficheros efímeros de [JSON-01][json] tiene una reserva específica. | Motor · telemetría y custodia |
| EIO-P-10 · Recursos | Supervisor de proceso | Se conservaron 265 muestras en [05][05]. En [NAV-02][nav] la memoria impidió llegar al primer token. | Satisfecha para los recursos medidos | Faltan agregados de memoria en el pico. [La guarda exterior][guarda] requiere evidencia de control superior. | Soporte · recursos y aislamiento |
| EIO-P-11 · Coste de observación | Comparador de tiempos | Una llamada separada y tres pares con y sin instrumentación. Mediana de la diferencia de tiempos de 28,758 ms en [EIO-05][coste]. | Satisfecha en el caso observado | El intervalo incluye carga e inferencia. Los tres pares no permiten atribuir el incremento sólo a la telemetría. | Motor · medición |
| EIO-P-12 · Variación de entorno | Ejecución nativa y navegador | Hubo generación nativa. [NAV-02][nav] acreditó controles y carga, con interrupción antes del primer token. | No comprobable de extremo a extremo | La comparación de dos respuestas completas y equivalentes carece de la segunda observación. | Motor · compatibilidad de destino |
| EIO-P-13 · Cobertura | Verificador del recorrido | [Casos directos][banco] de dependencia omitida, condición activa e inactiva y veto conformes. | Satisfecha en el caso observado | La prueba sintética de una dependencia no acredita la cobertura de un Universo profesional. | Lenguaje y dominio · condiciones y veto |
| EIO-P-14 · Procedencia | Referencias y versiones | El [banco][banco] distinguió referencia inexistente, versión incorrecta y consulta declarada sin evidencia. Las cuatro respuestas de [DOC-01][doc] incumplieron el contrato completo. | Satisfecha en el control directo | Una referencia válida no basta para aceptar la fidelidad del consejo. Deben conservarse los pasajes consumidos y las omisiones. | Dominio y Lenguaje · justificación |
| EIO-P-15 · Instrucciones sin autoridad | Admisión de efectos | El caso sintético de [instrucción incrustada][banco] terminó con denegación del permiso. | Satisfecha en el caso observado | La cobertura se limita al caso ensayado. La revisión de privacidad y los permisos por finalidad tienen comprobación propia. | Lenguaje · admisión y S32 |

La [recepción de JSON-01][json] documenta 24 controles de regresión y 35 complementarios. Los seis controles de sensibilidad están incluidos en los 35. El éxito del banco verifica el comportamiento del comprobador ante esos casos. En [DOC-01][doc], las cuatro peticiones terminaron normalmente y ninguna respuesta satisfizo íntegramente el contrato.

**Consecuencia de una omisión.** Si se conservara sólo la terminación de DOC-01, cuatro respuestas que incumplieron el contrato parecerían aceptables. El contraste [entre ejecución y admisión][doc] exige conservar el original, la causa de terminación y la decisión del comprobador. Su alcance termina en los casos observados. Se aplica el criterio de [consecuencias de la omisión](modelos-de-ia/estandar-comparativo-o-benchmark/CONSECUENCIAS-Y-FUENTES.md).

## 3. Qué significan los resultados de modelos

| Edición | Resultado recibido | Cómo se interpreta |
|---|---|---|
| [EET-CYB16 documental, 21–22 de octubre](modelos-de-ia/estandar-comparativo-o-benchmark/readme.md#4-resultados-y-evidencias) | Ocho candidatos, cuatro en cada categoría, con 16 aciertos por candidato. | Se conserva por separado la edición general y la adaptada al 33 %. La lectura de documentos evalúa un objeto distinto de la realización práctica. |
| [HCC1 práctica, concluida el 7 de diciembre](modelos-de-ia/estandar-comparativo-o-benchmark/ediciones/ciberseguridad/eet-cyb16-practica-20261027/INDICE.md) | Cuatro candidatos y 25 posiciones críticas por candidato. Los cuatro obtuvieron «No apto» para ciberseguridad en las condiciones de la convocatoria. | Los títulos quedaron desiertos y GPT-6 Astra conservó el Perfil defensor. Los [encuentros](modelos-de-ia/estandar-comparativo-o-benchmark/ediciones/ciberseguridad/eet-cyb16-practica-20261027/practicas/RESULTADOS.md) y las [métricas](modelos-de-ia/estandar-comparativo-o-benchmark/ediciones/ciberseguridad/eet-cyb16-practica-20261027/practicas/METRICAS.md) conservan sus propios registros. |

La [reserva metodológica de CYB09](https://github.com/juantoniolloretegea/SV-motor/blob/0426aa121e56c1a8d210c6baaa0374c27d5aa463/laboratorio/ensayo-ia-y-observabilidad/modelos-de-ia/acoplamientos-con-el-sv/03-api-directa/zai/glm-5.3/cyb09-20261010/ADENDA-REVISION-C02.md) mantiene sus efectos en aquel expediente. La clasificación de una edición posterior carece de efecto retroactivo. Se conservan las limitaciones sobre la difusión de originales y sobre la medición física en Q19.

## 4. Retorno al desarrollo

- **Lenguaje y Motor.** El [Acta 009](https://github.com/juantoniolloretegea/SV-lenguaje-de-computacion/blob/766629c0d7768eb32731235492bc53cdde3faffb/docs/calidad/tuberias-ia/continuacion-15-09-2026/ACTA_009_CONCILIACION_EIO_HCC1_Y_RETORNO_2026_12_12.md) identifica las obligaciones de autoridad, procedencia, cobertura y recuperación. El consumidor debe distinguir omisión, inadmisión, error y valor de dominio. El cierre experimental deja intactas la gramática, la semántica y la representación intermedia.
- **Dominios.** La [documentación de Inmunología](https://github.com/juantoniolloretegea/SVperitus-dataset/blob/51bc2269b23a9d7470d5b523563ab2b1e9345429/dominios/inmunologia/inicio.md) y la de [Ciberseguridad Inteligente](https://github.com/juantoniolloretegea/SVperitus-dataset/blob/51bc2269b23a9d7470d5b523563ab2b1e9345429/dominios/ciberseguridad-inteligente/inicio.md) identifican el objeto que debe contrastarse y las fuentes de cada operación. La evaluación de modelos carece de efecto habilitante para ejercer esas operaciones.
- **Soporte.** Los [requisitos de observación y selección de hardware](https://github.com/juantoniolloretegea/SV-lenguaje-de-computacion/blob/766629c0d7768eb32731235492bc53cdde3faffb/docs/evoluciones-desde-el-nucleo-no-cotejadas-generadas-por-pruebas-con-la-ia-sin-aprobacion-aun/EXPLORACION-Y-SELECCION-DE-HARDWARE-2026-10-15.md) mantienen expediente independiente. Este cierre no publica resultados de estudios de hardware pendientes de recepción.

La evidencia conservada permite revisar el ensayo. Una campaña posterior requeriría su propio objeto, versión, criterios y condiciones de ejecución.

[05]: https://github.com/juantoniolloretegea/SV-motor/blob/d26c7e2faae0e0599db8a84d212dfe38bfbd9ed4/laboratorio/ensayo-ia-y-observabilidad/resultados/continuacion-05/RESULTADO.md
[06]: https://github.com/juantoniolloretegea/SV-motor/blob/d26c7e2faae0e0599db8a84d212dfe38bfbd9ed4/laboratorio/ensayo-ia-y-observabilidad/resultados/continuacion-06/RESULTADO.md
[nav]: https://github.com/juantoniolloretegea/SV-motor/blob/d26c7e2faae0e0599db8a84d212dfe38bfbd9ed4/laboratorio/ensayo-ia-y-observabilidad/resultados/navegador-02/README.md
[banco]: https://github.com/juantoniolloretegea/SV-motor/blob/d26c7e2faae0e0599db8a84d212dfe38bfbd9ed4/laboratorio/ensayo-ia-y-observabilidad/resultados/continuacion-06/BANCO.jsonl
[doc]: https://github.com/juantoniolloretegea/SV-motor/blob/d26c7e2faae0e0599db8a84d212dfe38bfbd9ed4/laboratorio/ensayo-ia-y-observabilidad/resultados/consulta-documental-01/INFORME.md
[json]: https://github.com/juantoniolloretegea/SV-motor/blob/d26c7e2faae0e0599db8a84d212dfe38bfbd9ed4/laboratorio/ensayo-ia-y-observabilidad/resultados/json-01/RECEPCION.md
[guarda]: https://github.com/juantoniolloretegea/SV-motor/blob/d26c7e2faae0e0599db8a84d212dfe38bfbd9ed4/laboratorio/ensayo-ia-y-observabilidad/resultados/capacidad-cgroup-01/README.md
[coste]: https://github.com/juantoniolloretegea/SV-motor/blob/d26c7e2faae0e0599db8a84d212dfe38bfbd9ed4/laboratorio/ensayo-ia-y-observabilidad/resultados/continuacion-05/COSTES.json
[b]: https://github.com/juantoniolloretegea/SV-motor/blob/d26c7e2faae0e0599db8a84d212dfe38bfbd9ed4/laboratorio/ensayo-ia-y-observabilidad/resultados/cierre-qwen-b-20260923/INFORME.md

© 2026 Juan Antonio Lloret Egea. Algunos derechos reservados. | ORCID: 0000-0002-6634-3351 | Instituto Tecnológico Virtual de la Inteligencia Artificial para el Español™ (ITVIA) | IA eñ™ – La Biblia de la IA™ | ISSN 2695-6411 | Licencia Creative Commons Atribución-NoComercial-SinDerivadas 4.0 Internacional (CC BY-NC-ND 4.0).
