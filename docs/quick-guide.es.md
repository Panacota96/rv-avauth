> La versión de referencia es la inglesa ([quick-guide.md](quick-guide.md)); esta traducción la sigue.

# Guía rápida

RV AvAuth busca señales de que un archivo de audio o vídeo (MP4/MOV/M4A/3GP, WAV, Ogg/Opus, MP3) fue editado,
recodificado o reempaquetado después de grabarse. Abre cada archivo en solo lectura, calcula su hash, examina su
contenedor en un proceso auxiliar aislado (estructura, huellas de codificadores, horas, duraciones y, opcionalmente,
una comparación con un archivo de referencia) y escribe por archivo una revisión técnica, un resumen para el cliente y
un formulario de custodia, además de un informe estadístico y un log de auditoría encadenado por hash. Reporta
**señales, no veredictos**: cada hallazgo dice lo que muestra y lo que no prueba. Un archivo sin hallazgos no queda
probado como auténtico, y un hallazgo no prueba una edición; no se hace análisis ENF, de contenido ni de hablante.
Esta página cubre las seis tareas habituales. La guía completa es [usage.es.md](usage.es.md), y cada opción está en
[usage-cli.md](usage-cli.md).

```mermaid
flowchart LR
    E[/"Recordings<br/>file, folder or list"/] --> A["1 · analyze"]
    C[("Case folder<br/>registry of rv-hashinv")] --> CA["2 · analyze --case-dir"]
    E --> R["3 · analyze --reference"]
    A --> O[("logs + reports")]
    CA --> O
    R --> O
    O --> VL["4 · verify-log"]
    C --> VC["5 · verify-case"]
    O -. "offline run" .-> TS["6 · timestamp"]
    TS --> VL
```

## Dos formas de usarlo

| Modo | Programa | Cuándo usarlo |
| --- | --- | --- |
| Aplicación de escritorio (GUI) | `rv-avauth-gui.exe` (menú Inicio: *RV AvAuth*) | Windows 10/11. Agrega los archivos o una carpeta de caso, elige los ajustes, pulsa **Iniciar revisión** y luego **Abrir informe**. |
| Línea de comandos (CLI) | `rv-avauth.exe` | Scripts, lotes y los comandos de verificación (`verify-log`, `verify-case`, `timestamp`). |

Ambos usan el mismo motor. Con los mismos archivos y ajustes dan los mismos hashes y los mismos hallazgos.

## Aplicación de escritorio: qué hace cada botón

No se escribe nada en disco hasta que pulsa **Iniciar revisión**. Cada cambio que hace antes se guarda en memoria y se
escribe en el log de auditoría de la ejecución como una entrada `ui_*` cuando la ejecución empieza.

| Botón o casilla | Qué hace | Qué escribe |
| --- | --- | --- |
| **Agregar archivos…** y **Agregar carpeta…** (sección *1. Evidencia*, o arrastre archivos a la ventana) | Agregan grabaciones o carpetas enteras a la lista. | `ui_input_added` |
| **Agregar ruta** (o Enter en el campo de ruta) | Agrega una ruta escrita o pegada. | `ui_input_added` |
| **x** (junto a una entrada) | Quita esa entrada de la lista. | `ui_input_removed` |
| **Incluir subcarpetas** | Activada por defecto: las carpetas se leen con sus subcarpetas. | `ui_recursive_changed` |
| **Examinar…** junto a **Carpeta del caso** | Elige una carpeta de caso compartida (registro escrito por rv-hashinv). Cada elemento se verifica entonces contra el registro; sin ningún archivo agregado, se examina cada elemento registrado. La carpeta de salida pasa a ser `<case>/runs/rv-avauth/<RUN-ID>`. | `ui_case_dir_changed` |
| Casillas de algoritmos de hash (sección *2. Algoritmos de hash (elija 1 o 2)*) | Uno o dos de md5, sha1, sha256, sha512, sha3-256, blake3 (por defecto sha256). | `ui_hash_selection_changed` |
| **Idioma de los informes**, **Examinar…** junto a **Carpeta de salida**, **Perito**, **ID del caso** (sección *3. Informes*) | English, Español, Français o los tres; dónde se escribe la ejecución (por defecto `rakvor-out`); el nombre del perito (por defecto: su usuario de Windows); un id de caso opcional. | `ui_language_changed`; la carpeta de salida en `environment.json`, el perito en cada entrada de auditoría, el id del caso en los informes |
| **Formato de custodia** (sección *4. Confianza*) | Colombia o Francia (más inglés). | `ui_jurisdiction_changed` |
| **Sello de tiempo confiable** (casilla y dirección) | Activado por defecto. Pide a la autoridad RFC 3161 de esa dirección que selle el log de auditoría. | `ui_timestamp_changed` |
| **Examinar…** junto a **Certificado de firma (.p12/.pfx)** | Elige su certificado. Cada PDF se firma con él. Escriba la **Contraseña del certificado** en el campo de abajo. La contraseña solo se guarda en memoria y nunca se registra. | `ui_signing_certificate_changed` (solo la ruta) |
| **Examinar…** junto a **Archivo de referencia** (sección *5. Análisis multimedia*) | Un archivo que se sabe que viene del dispositivo o la aplicación alegados (mismo modelo, versión de la aplicación y ajustes); cada elemento multimedia se compara con él. | `ui_reference_changed` |
| **Límite de tiempo por archivo** | 60, 120 (por defecto), 600 o 1800 s para el proceso auxiliar aislado. | `ui_worker_timeout_changed` |
| **Iniciar revisión** | Inicia la ejecución con los ajustes mostrados. | `ui_start_clicked`, y luego toda la ejecución (vea [Dónde van las salidas](#dónde-van-las-salidas)) |
| **Cancelar** | Se detiene tras el archivo en curso y escribe informes parciales. | `item_cancelled`, `run_cancelled` |
| **Abrir informe** | Abre el informe estadístico (`statistics.<LANG>.html`) de la ejecución terminada. | Nada |
| **Abrir carpeta de logs** | Abre la carpeta de logs de la ejecución. | Nada |

El selector **Idioma de la interfaz** (arriba a la derecha) se registra como `ui_interface_language_changed`. Cuando
RV Hub abre la aplicación sobre una carpeta de caso, el log empieza con `ui_case_dir_from_launcher`.

## Tarea 1: Analizar grabaciones

1. Compruebe la compilación una vez en este PC: `rv-avauth self-test` debe imprimir `PASS` para cada algoritmo
   (código de salida 0).
2. Trabaje sobre una copia verificada de la evidencia (imagen o exportación con bloqueador de escritura), nunca sobre
   el soporte original.
3. Ejecute el análisis. Quite `--no-timestamp` cuando el PC pueda alcanzar la TSA: la ejecución obtiene también el
   sello de tiempo (`timestamp: ok …`).

   ```powershell
   rv-avauth analyze -i evidence --hash sha256,md5 --lang es --actor "Ana Ruiz" --no-timestamp
   ```

4. Lea el resumen. Sobre una copia de la muestra (`examples\sample\evidence`, 22 grabaciones sintéticas) en
   `evidence`, sin conexión (`--no-timestamp`), el comando anterior imprime:

   ```text
   DONE  run 20261201T053327Z-8b471c
     items: 22  bytes: 122355  errors: 0  elapsed: 3.6 s
     findings: high 0, medium 21, low 11, info 33
     timestamp: off
     report: rakvor-out\reports\20261201T053327Z-8b471c\statistics.es.html
     logs:   rakvor-out\logs\20261201T053327Z-8b471c
   ```

5. Abra el archivo `report:` y luego, por elemento, `technical.<LANG>.html` (para el perito) o `summary.<LANG>.html`
   (para el cliente), en `rakvor-out\reports\<RUN-ID>\items\<NNNNN>-<name>\`.

**Qué escribe:** en `--out` (por defecto `rakvor-out` en la carpeta actual): `logs\<RUN-ID>\` (log de auditoría,
`hashes.csv`, `environment.json`) y `reports\<RUN-ID>\` (informe estadístico; por elemento una revisión técnica, un
resumen, un formulario de custodia, `structure.json` y `metadata.json`). La evidencia solo se lee.

**Cómo leer el resultado:** el código de salida 0 significa que no se levantó ningún hallazgo de severidad alta; los
hallazgos medios y bajos de la muestra (huellas de edición, truncamientos, empalmes, horas) son señales que hay que
comprobar, no pruebas. El código de salida 3 significa al menos un hallazgo alto: un archivo cuyo análisis no pudo
terminar (`PARSER_FAILED`), evidencia que cambió durante la ejecución o que difiere del registro del caso. Cada
hallazgo dice lo que muestra y lo que no prueba;
[usage.es.md](usage.es.md#5-de-un-hallazgo-a-la-siguiente-comprobación) dice qué comprobar después.

Opciones de analyze:

| Opción | Qué fija |
| --- | --- |
| `--input` (`-i`) | Un archivo o una carpeta (repítala para varios). |
| `--input-list` | Un archivo de texto con una ruta por línea. |
| `--recursive` (`-r`) | Lee también las subcarpetas. |
| `--hash` (`-H`) | Uno o dos de md5, sha1, sha256, sha512, sha3-256, blake3 (por defecto sha256). |
| `--out` (`-o`) | Carpeta de salida (por defecto `rakvor-out`); con `--case-dir` la ejecución va dentro del caso. |
| `--lang` (`-l`) | Idioma(s) de los informes: en, es, fr (separados por comas) o all. |
| `--actor` (`-a`) | Nombre del perito en el log de auditoría y en los informes. |
| `--case` (`-c`) | Id del caso impreso en los informes (y comprobado contra `case.json` con `--case-dir`). |
| `--progress` (`-p`) | bar, jsonl (un evento JSON por línea) o none. |
| `--jurisdiction` (`-j`) | Formato de custodia: co (Colombia) o fr (Francia). |
| `--tsa-url` | Autoridad RFC 3161 (por defecto `http://timestamp.digicert.com`). |
| `--no-timestamp` | Sin solicitud de sello de tiempo (laboratorios sin conexión). |
| `--sign-cert` | Su certificado `.p12`/`.pfx`: cada PDF se firma con él. |
| `--sign-pass-env` | La variable de entorno que contiene su contraseña (por defecto `RV_SIGN_PASSWORD`). |
| `--case-dir`, `--evidence` | Trabajar en una carpeta de caso (Tarea 2). |
| `--reference`, `--worker-timeout`, `--worker-memory` | Comparar con un archivo de referencia; límites del proceso auxiliar (Tarea 3). |

## Tarea 2: Analizar la evidencia de una carpeta de caso

1. Registre primero la evidencia con rv-hashinv (la herramienta de ingreso): crea la carpeta del caso y da a cada
   archivo un id de evidencia (E0001, E0002, …). RV AvAuth nunca escribe el registro.
2. Analice cada elemento registrado, o solo algunos con `--evidence`:

   ```powershell
   rv-avauth analyze --case-dir case --lang es --no-timestamp
   ```

3. Lea la última línea del resumen. Tras `rv-hashinv scan --case-dir case --case CASE-2026-014 -i evidence -r`
   sobre la misma copia:

   ```text
   DONE  run 20261201T053339Z-b4e220
     items: 22  bytes: 122355  errors: 0  elapsed: 2.6 s
     findings: high 0, medium 21, low 11, info 33
     timestamp: off
     report: case\runs\rv-avauth\20261201T053339Z-b4e220\reports\statistics.es.html
     logs:   case\runs\rv-avauth\20261201T053339Z-b4e220\logs
     case:   CASE-2026-014 (analysis) registered 0 (new 0), verified 22, mismatched 0, not in registry 0
   ```

4. Más tarde, para volver a analizar algunos elementos registrados, dé sus ids (aquí E0003 `camera-edited.mov` y
   E0004 `camera-original.mov`): `rv-avauth analyze --case-dir case --evidence E0003,E0004 --no-timestamp` imprime
   `items: 2` y `verified 2`.

**Qué escribe:** la ejecución va dentro de la carpeta del caso, en `case\runs\rv-avauth\<RUN-ID>\` (logs e informes),
y sus entradas `run_started` y `run_finished` se añaden a `case-log.jsonl`. El registro solo se lee.

**Cómo leer el resultado:** `verified 22` significa que cada archivo analizado es idéntico bit a bit a su copia
registrada. Un archivo cuyo hash difiere recibe el hallazgo alto `EVIDENCE_HASH_MISMATCH_WITH_CASE` (el análisis se
hace igualmente); un archivo que no está en el registro recibe `EVIDENCE_NOT_IN_CASE_REGISTRY` (medio). El código de
salida 2 significa el id de otro caso (`--case`) o un id de evidencia desconocido; el código de salida 3 antes de
escribir nada significa que la carpeta del caso no supera la verificación.

## Tarea 3: Comparar con un archivo de referencia

1. Obtenga un archivo de referencia del dispositivo o la aplicación alegados: mismo modelo, versión de la aplicación
   y ajustes de grabación, hecho por usted o con procedencia documentada.
2. Analice los archivos cuestionados con `--reference`; para grabaciones largas en un almacenamiento lento, suba los
   límites del proceso auxiliar con `--worker-timeout` (segundos) y `--worker-memory` (MiB):

   ```powershell
   rv-avauth analyze -i evidence\camera-edited.mov -i evidence\camera-original.mov --reference camera-reference.mov --worker-timeout 600 --worker-memory 2048 --no-timestamp
   ```

3. Lea el resumen y luego la tabla de referencia de cada revisión técnica. En la muestra, `camera-original.mov`
   recibe `REFERENCE_CONSISTENT` (info) y `camera-edited.mov` recibe `REFERENCE_DIFFERS` (medio), junto a sus
   hallazgos de edición, de codificador y de horas:

   ```text
   DONE  run 20261201T053348Z-0f137b
     items: 2  bytes: 17855  errors: 0  elapsed: 0.3 s
     findings: high 0, medium 4, low 2, info 9
     timestamp: off
     report: rakvor-out\reports\20261201T053348Z-0f137b\statistics.en.html
     logs:   rakvor-out\logs\20261201T053348Z-0f137b
   ```

**Qué escribe:** como en la Tarea 1, más `reference-comparison.json` por elemento; el SHA-256 de la referencia se
registra en cada informe que la usó.

**Cómo leer el resultado:** `REFERENCE_DIFFERS` muestra que la estructura (contenedor, marcas, disposición, códecs,
cadenas de codificador, etiquetas, escalas de tiempo) difiere de la referencia; no prueba que el archivo no venga del
dispositivo: compruebe primero que la referencia corresponde de verdad al modelo, la versión de la aplicación y los
ajustes. `REFERENCE_CONSISTENT` no prueba la autenticidad. Un proceso auxiliar que alcanza su límite da
`PARSER_FAILED` (alto, código de salida 3) con el motivo `timeout` o `memory_limit`.

## Tarea 4: Verificar el log de auditoría de una ejecución

1. Indique a `verify-log` la carpeta de logs de la ejecución (o el `audit.jsonl` que contiene):

   ```powershell
   rv-avauth verify-log rakvor-out\logs\20261201T053327Z-8b471c
   ```

2. Lea la salida (la ejecución de la Tarea 1):

   ```text
   OK  156 entries, chain intact: rakvor-out\logs\20261201T053327Z-8b471c\audit.jsonl
       truncation not detectable without a timestamp or case record
       outputs: 287 verified of 287 recorded (md5, sha256)
   ```

3. Si la ejecución tiene sello de tiempo, añada `--tsa-ca <TSA roots.pem>` para comprobar también la cadena de
   certificados de la TSA contra los certificados raíz de la propia TSA.

**Qué escribe:** nada. Solo lee.

**Cómo leer el resultado:** `OK` (código de salida 0) significa que ninguna entrada fue editada, borrada o
reordenada, que cada sello de tiempo coincide, y que cada informe, `structure.json`, `metadata.json`, `hashes.csv` y
`environment.json` conservan los hashes que registró el log. La línea `truncation` dice qué garantiza la longitud del
log: sin sello de tiempo ni registro en un caso (ejecución sin conexión y fuera de un caso) no se puede probar que el
final del log esté completo; séllelo (Tarea 6) o trabaje en una carpeta de caso. `BROKEN` (código de salida 3) lista
un problema por línea. El código de salida 1 significa que el log o el archivo `--tsa-ca` no se puede leer. La
revocación del certificado de la TSA nunca se comprueba.

## Tarea 5: Verificar un caso completo

1. Ejecute `verify-case` sobre la carpeta que contiene `case.json`; añada `--rehash` cuando la evidencia registrada sea
   accesible (vuelve a leer cada elemento):

   ```powershell
   rv-avauth verify-case case --rehash
   ```

2. Lea la salida (tras la Tarea 2: la ejecución de ingreso de rv-hashinv y las dos ejecuciones de rv-avauth):

   ```text
   OK  case CASE-2026-014: 8 case-log entries, 22 registered items, 3 runs verified: case
       outputs: 565 verified of 565 recorded by the runs' audit logs
       re-hashed 22 of 22 registered items: 22 match the registry
   ```

**Qué escribe:** nada. Solo lee.

**Cómo leer el resultado:** `OK` (código de salida 0) significa que el registro del caso, el registro de evidencia, el
log de auditoría de cada ejecución (de todas las herramientas Rakvor) y cada salida registrada están íntegros, y (con
`--rehash`) que cada elemento accesible sigue coincidiendo con el registro. Las advertencias (una ejecución aún en
curso, un elemento no accesible) se imprimen pero no hacen fallar la comprobación. `BROKEN` (código de salida 3) lista
cada comprobación fallida. El código de salida 1 significa que la carpeta no es una carpeta de caso (no hay
`case.json`).

## Tarea 6: Añadir el sello de tiempo tras trabajar sin conexión

1. Sin conexión, ejecute el análisis como siempre, o con `--no-timestamp` (o `RV_NO_TIMESTAMP=1`) para que no se
   envíe ninguna solicitud. Sin `--no-timestamp`, el resumen muestra `timestamp: pending`.

   ```powershell
   rv-avauth analyze -i evidence\voice-note.opus --no-timestamp
   ```

2. Cuando vuelva la red, selle la carpeta de logs de la ejecución:

   ```powershell
   rv-avauth timestamp rakvor-out\logs\20261201T164423Z-03db31
   ```

3. Lea el resultado: `OK  timestamp 2026-12-01T16:44:31Z by http://timestamp.digicert.com covers entry #13`. Use
   `--tsa-url` para elegir otra autoridad, y `--actor` para nombrar al perito en la nueva entrada de auditoría.
4. Ejecute la Tarea 4 sobre la misma carpeta. Ahora muestra la línea del sello de tiempo y `TSA signature valid`:

   ```text
   OK  14 entries, chain intact: rakvor-out\logs\20261201T164423Z-03db31\audit.jsonl
       timestamp 2026-12-01T16:44:31Z by http://timestamp.digicert.com covers entry #13: TSA signature valid (signer: CN=DigiCert SHA256 RSA4096 Timestamp Responder 2026 1,O=DigiCert\, Inc.,C=US); chain not checked (pass --tsa-ca <CA bundle> to validate it)
       truncation: entries up to #13 are anchored by the RFC 3161 timestamp (timestamp-00013.json); 1 entry after it (timestamp_obtained) cannot be proven complete
       outputs: 18 verified of 19 recorded (sha256), 1 skipped
       not re-hashed: logs/timestamp-00013.tsr (RFC 3161 token: checked by the timestamp verification)
   ```

**Qué escribe:** `timestamp-<SEQ>.tsr` (el token RFC 3161) y `timestamp-<SEQ>.json` en la carpeta de logs, y la entrada
`timestamp_obtained` en `audit.jsonl`.

**Cómo leer el resultado:** el código de salida 0 significa que el sello de tiempo se obtuvo y se registró. El código
de salida 1 significa que no se pudo alcanzar la autoridad; no cambió nada, así que inténtelo más tarde. El código de
salida 3 significa que el log falta o está roto; no se añade ningún sello de tiempo a un log roto. Un sello de tiempo
obtenido más tarde prueba cuándo existía el log en ese momento, no cuándo se hicieron las grabaciones. Solo es
cualificado según eIDAS si la dirección de la TSA es la de un prestador cualificado de servicios de confianza (QTSP)
incluido en una lista de confianza de la UE; la dirección por defecto (DigiCert) no lo es (*to be verified*: por
verificar con un abogado para cada presentación).

## Otros comandos

| Comando | Qué hace |
| --- | --- |
| `rv-avauth self-test` | Comprueba cada algoritmo de hash contra valores de prueba publicados. |
| `rv-avauth update-check` | Le dice si hay una versión más reciente publicada. Solo avisa: no se descarga nada. `RV_NO_UPDATE_CHECK=1` lo desactiva. |
| `rv-avauth describe --json` | Imprime la descripción de la herramienta para RV Hub. No lee ni escribe nada. |

## Códigos de salida

| Código | Significado | Lo devuelve |
| --- | --- | --- |
| 0 | `analyze`: ningún hallazgo de severidad alta; comandos de verificación: todo lo comprobado está íntegro. | todos los comandos |
| 1 | Error de ejecución: entrada o referencia no encontrada, salida no escribible, registro del caso bloqueado, certificado de firma ilegible o contraseña incorrecta, TSA inalcanzable (solo `timestamp`; `analyze` muestra `timestamp: pending` y continúa), no es una carpeta de caso (`verify-case`), un autotest fallido, o una comprobación de versión que no se pudo hacer. | `analyze`, `verify-log`, `verify-case`, `timestamp`, `self-test`, `update-check` |
| 2 | Error de uso: opción desconocida, más de dos algoritmos, idioma no admitido; con `--case-dir`, una carpeta de otro caso o un id de evidencia desconocido. | todos los comandos (opción desconocida); `analyze` |
| 3 | `analyze`: al menos un hallazgo de severidad alta, o la carpeta del caso no supera la verificación (no se escribe nada); un log roto, una comprobación del caso fallida, o (para `update-check`) una versión más reciente. | `analyze`, `verify-log`, `verify-case`, `timestamp`, `update-check` |
| 130 | Cancelado con Ctrl+C: los informes parciales y la cancelación están en el log de auditoría. | `analyze` |

## Dónde van las salidas

```mermaid
flowchart TB
    OUT["--out (default rakvor-out)<br/>or CASE/runs/rv-avauth/RUN-ID"] --> L["logs/<br/>audit.jsonl · audit.log · hashes.csv<br/>environment.json · timestamp-SEQ.tsr/.json"]
    OUT --> R["reports/<br/>statistics.json/.LANG.html/.LANG.pdf"]
    R --> I["items/NNNNN-name/<br/>technical · summary · custody<br/>structure.json · metadata.json · reference-comparison.json"]
    C["--case-dir CASE"] --> CJ["case-log.jsonl<br/>run_started · run_finished"]
    C -. "read only" .-> REG["evidence/registry.json"]
```

Sin carpeta de caso la ejecución va en `--out`: `logs\<RUN-ID>\` y `reports\<RUN-ID>\`. Con `--case-dir` ambas van en
`<CASE>\runs\rv-avauth\<RUN-ID>\`. Conserve la carpeta de logs con los informes: es la prueba de lo que se leyó y se
hizo.
