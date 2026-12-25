> La versión de referencia es la inglesa ([usage.md](usage.md)); esta traducción la sigue.

# Usar RV AvAuth en un caso

Esta página recorre un encargo de principio a fin: registrar la evidencia con la herramienta de ingreso, analizar los
archivos de audio y vídeo con RV AvAuth, leer las salidas, verificarlo todo y decidir qué comprobar después. Las seis
tareas habituales en resumen, cada botón y los códigos de salida: [quick-guide.es.md](quick-guide.es.md). Los detalles
de los comandos están en [usage-cli.md](usage-cli.md) (generado desde el binario); la ventana se describe en
[usage-gui.es.md](usage-gui.es.md); qué significa cada comprobación está en [theory.md](theory.md).

```mermaid
sequenceDiagram
    autonumber
    actor X as Examiner
    participant H as rv-hashinv (intake)
    participant A as rv-avauth (analysis)
    participant W as worker process
    participant C as Case folder
    X->>H: scan --case-dir CASE --case ID -i E:\export -r
    H->>C: case.json, registry.json (E0001…), case-log.jsonl
    X->>A: analyze --case-dir CASE [--reference ref.MOV]
    A->>C: verify case log + registry, run_started
    loop every registered item
        A->>A: hash (read 1), compare with the registry
        A->>W: media analysis (time and memory limits)
        W->>W: re-hash (read 2), bounded parse, signals
        W-->>A: findings, structure.json, metadata.json
    end
    A->>C: runs/rv-avauth/RUN-ID/{logs,reports}, run_finished
    X->>A: verify-case CASE · verify-log runs/rv-avauth/RUN-ID/logs
```

Una ruta en una carpeta compartida de red la escribió quien creó el caso, así que ninguna herramienta la abre por sí
sola. `verify-case` la nombra y solo la abre con `--allow-network-paths`. Una ejecución que toma su evidencia del
registro se detiene y dice de qué elemento se trata: agregue ese archivo, o su carpeta, a las entradas. `verify-log`
sin `--tsa-ca` imprime `truncation not excluded`, porque cualquiera puede crear un sello de tiempo.

## 1. Antes de empezar

- Trabaje sobre una **copia verificada** (imagen o exportación con bloqueador de escritura), nunca sobre el soporte
  original. RV AvAuth abre los archivos en solo lectura y compara sus fechas de modificación antes y después, pero no
  puede proteger un soporte en el que escribe otro programa.
- Ejecute `rv-avauth self-test` una vez por equipo y por versión (prueba de respuesta conocida de cada algoritmo de
  hash).
- Si se alega un dispositivo o una aplicación (por ejemplo "grabado con la aplicación de cámara del teléfono"),
  obtenga un **archivo de referencia** del mismo modelo, versión de la aplicación y ajustes de grabación, hecho por
  usted o con procedencia documentada. Guárdelo con las notas del caso: su SHA-256 se registra en cada informe que lo
  usó.

## 2. Ingreso: registrar la evidencia

La herramienta de ingreso (rv-hashinv) crea la carpeta del caso y da a cada archivo un id de evidencia. RV AvAuth nunca
escribe el registro.

```powershell
rv-hashinv scan --case-dir D:\cases\CASE-2026-014 --case CASE-2026-014 --jurisdiction co `
    -i E:\export -r --hash sha256,md5
```

Sin carpeta de caso, RV AvAuth también funciona solo con `--out DIR` (sin comparación con el registro).

## 3. Analizar

```powershell
# Every registered item, Spanish and English reports, with a reference from the claimed phone
rv-avauth analyze --case-dir D:\cases\CASE-2026-014 --lang es,en --reference D:\refs\IMG_0040.MOV

# Some items only
rv-avauth analyze --case-dir D:\cases\CASE-2026-014 --evidence E0003,E0007

# Standalone, a folder, machine-readable progress
rv-avauth analyze -i E:\audio -r --out D:\work\avauth --progress jsonl > events.jsonl

# Long recordings on slow storage: more time and memory per worker
rv-avauth analyze -i E:\video -r --worker-timeout 900 --worker-memory 2048
```

En la GUI: agregue los archivos o rellene **Carpeta del caso**, elija los algoritmos de hash y el idioma de los
informes, opcionalmente fije **5. Análisis multimedia → Archivo de referencia**, pulse **Iniciar revisión** y luego
**Abrir informe**.

La línea de resumen muestra el id de la ejecución, los conteos por severidad y dónde están los informes y los logs. El
código de salida 0 significa ningún hallazgo alto; 3 significa al menos uno (por ejemplo un archivo cuyo análisis no
pudo terminar, o uno que difiere del registro).

## 4. Leer las salidas

| Archivo | Léalo para |
| --- | --- |
| `reports/<RUN-ID>/statistics.<lang>.html` | La ejecución: elementos, hallazgos por severidad y código, elementos por contenedor, duplicados, verificación del caso, sello de tiempo |
| `items/<NNNNN>-<name>/technical.<lang>.html` / `.pdf` | Un archivo en profundidad: hashes, hallazgos (muestra / no prueba), análisis multimedia (vista del contenedor, flujos, horas, duraciones, codificadores, dispositivo alegado, etiquetas, anomalías, árbol de estructura, tabla de referencia), archivos escritos, entradas de auditoría, limitaciones |
| `items/…/summary.<lang>.html` | El mismo archivo en lenguaje sencillo para el cliente |
| `items/…/custody.<es|fr|en>.html` | Formulario de cadena de custodia (Colombia o Francia, más inglés) |
| `items/…/structure.json` | El modelo analizado completo, con desplazamientos en bytes (ábralo junto a un visor hexadecimal) |
| `items/…/metadata.json` | Cada etiqueta, cadena de codificador, campo de dispositivo y hora leídos |
| `items/…/reference-comparison.json` | Ambas huellas y la comparación aspecto por aspecto (`--reference`) |
| `logs/<RUN-ID>/audit.jsonl` | Cada acción, encadenada por hash; `hashes.csv` es el registro de hashes |

## 5. De un hallazgo a la siguiente comprobación

| Hallazgo | Siguiente comprobación | No concluir |
| --- | --- | --- |
| `EDITING_SOFTWARE_TRACE`, `ONLINE_CONVERTER_TRACE` | Preguntar cómo se obtuvo el archivo; buscar el archivo de primera generación en el dispositivo; comparar con una referencia | Que el contenido fuera editado |
| `TRANSCODER_TRACE` (FFmpeg/Lavf) | Qué aplicación o servicio entregó el archivo (muchos incluyen FFmpeg) | Que alguien usara FFmpeg a propósito |
| `ENCODER_CONFLICTS_WITH_DEVICE_CLAIM` | Obtener el original del dispositivo; comparar con una referencia del dispositivo alegado | Que la afirmación sobre el dispositivo sea falsa |
| `MEDIA_TIMES_INCONSISTENT`, `MEDIA_MODIFIED_AFTER_CREATION`, `TAG_TIME_DIFFERS_FROM_HEADER` | Reloj y zona horaria del dispositivo; el software que guardó el archivo por última vez | Qué fecha es la verdadera |
| `DURATION_MISMATCH`, `TRUNCATED_STREAM` | Si la grabación o la copia se interrumpió; reproducir el final del archivo | Dónde se quitó contenido |
| `TRAILING_DATA` | Extraer y examinar los bytes de más (desplazamiento en el hallazgo y en `structure.json`) | Qué son los bytes o quién los añadió |
| `FRAME_SYNC_GAPS`, `STREAM_PARAMETERS_CHANGE`, `OGG_*` | Escuchar en torno a los desplazamientos; examinar con una segunda herramienta | Que se empalmaran dos grabaciones |
| `REFERENCE_DIFFERS` | Que la referencia corresponda de verdad al modelo, la versión de la aplicación y los ajustes | Que la evidencia no venga del dispositivo |
| `PARSER_FAILED` | Volver a ejecutar con `--worker-timeout` / `--worker-memory` más altos; examinar a mano | Que el archivo sea malicioso o manipulado |
| `EVIDENCE_HASH_MISMATCH_WITH_CASE` | Qué copia se registró; integridad del almacenamiento | Quién cambió el archivo |

La ausencia de hallazgos **no** es prueba de autenticidad: lea las limitaciones impresas en cada informe (sin ENF, sin
análisis de contenido ni de hablante, los metadatos pueden falsificarse o eliminarse, cobertura limitada de
contenedores).

## 6. Verificar

```powershell
rv-avauth verify-log D:\cases\CASE-2026-014\runs\rv-avauth\<RUN-ID>\logs        # chain, timestamps, outputs
rv-avauth verify-case D:\cases\CASE-2026-014 --rehash                            # whole case, re-hash evidence
python tests\verify_chain.py D:\cases\CASE-2026-014\runs\rv-avauth\<RUN-ID>\logs   # independent verifier
```

## 7. RV Hub y scripts

`rv-avauth describe --json` (oculto en la lista de comandos) imprime qué es la herramienta y cómo lanzarla (esquema
`rakvor.describe/1`): rol `analysis`, verbo principal `analyze`, las extensiones y firmas de contenido que acepta
(MP4/MOV/M4A/3GP, WAV, Ogg, MP3), los ejecutables y los códigos de salida. RV Hub lo lee para sugerir la herramienta
para un archivo e inicia la GUI sobre un caso como `rv-avauth-gui.exe --case-dir <CASE> [FILES...]`.

| Campo | Valor |
| --- | --- |
| `role` | `analysis`: verifica cada elemento contra el registro del caso |
| `main_verb` | `analyze`: el comando que hace el trabajo principal |
| `accepts` | extensiones multimedia y las firmas ISO BMFF, RIFF/WAVE, RF64, Ogg e ID3 |

## 8. Solución de problemas

| Código de salida / síntoma | Significado | Qué hacer |
| --- | --- | --- |
| 1 | Archivo de entrada o de referencia no encontrado, salida no escribible, registro del caso bloqueado, contraseña del certificado incorrecta | Lea la línea de error y el log de auditoría |
| 2 | Error de uso (opción desconocida, tres algoritmos de hash, idioma desconocido, id de caso o id de evidencia erróneos) | `rv-avauth analyze --help` |
| 3 | Terminado con un hallazgo alto, o una carpeta de caso rota (no se escribe nada) | Abra el informe estadístico; para un caso roto ejecute `verify-case` |
| 130 | Cancelado con Ctrl+C | Los informes parciales y `run_cancelled` están en el log |
| `PARSER_FAILED` motivo `timeout` | El proceso auxiliar alcanzó `--worker-timeout` | Suba el límite; los archivos MP3/Ogg muy largos se recorren trama por trama |
| `PARSER_FAILED` motivo `memory_limit` | El proceso auxiliar alcanzó `--worker-memory` | Suba el límite |
| `timestamp: pending` | La TSA no estaba accesible | `rv-avauth timestamp <LOG>` más tarde |
| Un segundo proceso `rv-avauth.exe` durante una ejecución | El proceso auxiliar aislado de análisis multimedia | Es lo esperado |
