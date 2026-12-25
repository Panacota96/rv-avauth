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
| **Sello de tiempo confiable**: **Solicitarlo (envía solo un hash al servidor de abajo)** (casilla) y **Dirección de la TSA** | Activado por defecto. Pide a la autoridad RFC 3161 de esa dirección que selle el log de auditoría. | `ui_timestamp_changed` |
| **Examinar…** junto a **Certificado de firma (.p12/.pfx)** | Elige su certificado. Cada PDF se firma con él. Escriba la **Contraseña del certificado** en el campo de abajo. La contraseña solo se guarda en memoria y nunca se registra. | `ui_signing_certificate_changed` (solo la ruta) |
| **Examinar…** junto a **Archivo de referencia** (sección *5. Análisis multimedia*) | Un archivo que se sabe que viene del dispositivo o la aplicación alegados (mismo modelo, versión de la aplicación y ajustes); cada elemento multimedia se compara con él. | `ui_reference_changed` |
| **Límite de tiempo por archivo** | 60, 120 (por defecto), 600 o 1800 s para el proceso auxiliar aislado. | `ui_worker_timeout_changed` |
| **Iniciar revisión** | Inicia la ejecución con los ajustes mostrados. | `ui_start_clicked`, y luego toda la ejecución (vea [Dónde van las salidas](#dónde-van-las-salidas)) |
| **Cancelar** | Se detiene tras el archivo en curso y escribe informes parciales. | `item_cancelled`, `run_cancelled` |
| **Abrir informe** | Abre el informe estadístico (`statistics.<LANG>.html`) de la ejecución terminada. | Nada |
| **Abrir carpeta de logs** | Abre la carpeta de logs de la ejecución. | Nada |

El selector **Idioma de la interfaz** (arriba a la derecha) se registra como `ui_interface_language_changed`. Cuando
RV Hub abre la aplicación sobre una carpeta de caso, el log empieza con `ui_case_dir_from_launcher`.

## Ayuda en la aplicación

**Cómo usar** abre la ayuda. Seleccione **Cerrar** o pulse Escape para volver al formulario. Seleccione **Abrir la guía** para abrir la guía rápida instalada.

<!-- help:begin (generated from i18n help data: do not edit by hand) -->

### RV AvAuth

Busca señales de que una grabación de audio o video (MP4/MOV/M4A/3GP, WAV, Ogg/Opus, MP3) fue editada, recodificada o reempaquetada después de grabarse. Se calcula la huella de cada archivo y luego se examina el contenedor de cada archivo multimedia en modo de solo lectura, en un proceso de trabajo aislado, con una comparación opcional con un archivo de referencia. No se hace análisis ENF, de contenido ni de hablante. En una carpeta del caso, cada archivo también se compara con el registro del caso, que esta aplicación solo lee.

1. Agregue archivos o carpetas con los selectores de Windows, escriba una ruta y pulse Intro o Agregar ruta, o arrastre archivos a la ventana.
2. Para trabajar en un caso, complete Carpeta del caso. Rellene ID del caso para crear un caso. Si el caso ya existe y deja vacía la lista de entradas, se analizan las rutas del registro.
3. Seleccione uno o dos algoritmos hash y revise Idioma de los informes, Carpeta de salida, Perito e ID del caso.
4. Elija el Formato de custodia y configure el Sello de tiempo confiable. Para solicitar la firma de los PDF, seleccione un archivo PKCS#12 e introduzca su contraseña si la tiene.
5. Si lo desea, elija un archivo de referencia del dispositivo o la aplicación declarados, y el límite de tiempo por archivo.
6. Haga clic en Iniciar revisión. Siga el progreso y consulte Resultados por archivo, el informe de estadísticas y las advertencias. Cancelar solicita la detención y la aplicación genera informes parciales si completa la escritura de los resultados.

| Campo (como se ve) | Qué significa | ¿Obligatorio? | Qué escribir | No es válido si |
| --- | --- | --- | --- | --- |
| **Idioma de la interfaz** | Cambia el idioma de la ventana y de la ayuda, con independencia del idioma de los informes. | Opcional (por defecto: English) | Elija English, Español o Français. | - |
| **1. Evidencia** | Archivos y carpetas que se van a analizar. Si usa una carpeta de caso y deja vacía la lista, se toman las rutas del registro. | Obligatorio | Agregue archivos o carpetas a la lista, o indique una carpeta de caso. | Sin una carpeta del caso, una lista vacía desactiva Iniciar revisión. Si el registro del caso está vacío, agregue al menos una entrada. Una ruta inaccesible o no admitida provoca un error al recopilar las entradas. |
| **Agregar archivos…** | Agrega los archivos elegidos a la lista de evidencias. | Botón | En Windows, elija uno o varios archivos en el selector. | - |
| **Agregar carpeta…** | Agrega la carpeta elegida a la lista de evidencias. | Botón | En Windows, elija una carpeta en el selector. | - |
| **…o escriba / pegue una ruta y presione Enter** | Permite escribir o pegar una ruta de archivo o carpeta. | Opcional (por defecto: Vacío) | Introduzca una ruta y pulse Intro o haga clic en Agregar ruta. | - |
| **Agregar ruta** | Incorpora a la lista de evidencias la ruta escrita. | Botón | Haga clic después de introducir una ruta. Si el campo está vacío, el botón no tiene efecto. | - |
| **x** | Quita una entrada de la lista sin borrar el archivo ni la carpeta. | Botón | Haga clic en la x junto a la entrada. | - |
| **Incluir subcarpetas** | Incluye las carpetas internas al recopilar archivos de una carpeta de entrada. | Opcional (por defecto: Marcada) | Marque la casilla para incluir subcarpetas. Desmárquela para incluir solo los archivos del primer nivel. | - |
| **Carpeta del caso** | Vincula la ejecución a un caso y fija la ubicación de salida. Cada archivo se compara con el registro del caso. RV Hub puede completar este campo. | Opcional (por defecto: Vacío) | Escriba una ruta y salga del campo para aplicarla, o use Examinar en Windows. Para un caso nuevo indique también el ID del caso. | Un caso nuevo requiere un ID. Se rechaza un caso existente si su registro de auditoría o su registro de evidencias no son válidos, o si el ID indicado no coincide. |
| **Examinar…** | Abre el selector de carpeta del caso. | Botón | En Windows, seleccione una carpeta. | - |
| **2. Algoritmos de hash (elija 1 o 2)** | Define las huellas que se calculan para cada archivo. En un caso se puede agregar o sustituir un algoritmo para cotejar las huellas con el registro. | Obligatorio | Seleccione uno o dos. Al inicio está seleccionado sha256. | La última casilla marcada no se puede desmarcar. Si hay dos marcadas, las demás quedan desactivadas. |
| **md5** | Calcula la huella md5 de cada archivo. | Opcional (por defecto: Desmarcada) | Marque o desmarque la casilla respetando el límite de uno o dos algoritmos. | - |
| **sha1** | Calcula la huella sha1 de cada archivo. | Opcional (por defecto: Desmarcada) | Marque o desmarque la casilla respetando el límite de uno o dos algoritmos. | - |
| **sha256** | Calcula la huella sha256 de cada archivo. | Opcional (por defecto: Marcada) | Marque o desmarque la casilla respetando el límite de uno o dos algoritmos. | - |
| **sha512** | Calcula la huella sha512 de cada archivo. | Opcional (por defecto: Desmarcada) | Marque o desmarque la casilla respetando el límite de uno o dos algoritmos. | - |
| **sha3-256** | Calcula la huella sha3-256 de cada archivo. | Opcional (por defecto: Desmarcada) | Marque o desmarque la casilla respetando el límite de uno o dos algoritmos. | - |
| **blake3** | Calcula la huella blake3 de cada archivo. | Opcional (por defecto: Desmarcada) | Marque o desmarque la casilla respetando el límite de uno o dos algoritmos. | - |
| **Idioma de los informes** | Define los idiomas de las estadísticas, las revisiones técnicas y los resúmenes. El formulario de cadena de custodia sigue la jurisdicción. | Opcional (por defecto: El idioma de la interfaz) | Elija English, Español, Français o Los tres (EN + ES + FR). | - |
| **Carpeta de salida** | Determina dónde se guardan los registros y los informes. La aplicación completa y bloquea este campo cuando se indica una carpeta de caso. | Obligatorio | Si trabaja sin un caso, escriba o elija una carpeta en la que pueda escribir. El valor inicial es rakvor-out. | Sin una carpeta del caso, una ruta vacía desactiva Iniciar revisión. Una carpeta dentro de una carpeta de evidencia se rechaza antes de escribir nada. La ejecución falla si no se puede escribir en esa carpeta. |
| **Examinar…** | Abre el selector de carpeta de salida para una ejecución independiente. | Botón | En Windows, elija una carpeta. El botón se oculta cuando se indica una carpeta de caso. | - |
| **Perito** | Identifica al perito en el registro de auditoría y en los informes. | Opcional (por defecto: Usuario del sistema operativo) | Escriba un nombre. Si deja el campo vacío, se usa el usuario del sistema operativo. | - |
| **ID del caso** | Añade la referencia del caso a los informes. En un caso nuevo se guarda en case.json. | Opcional (por defecto: Vacío (solo necesario para crear un caso)) | Introduzca un ID al crear un caso. Un caso existente aporta su ID guardado y rechaza uno distinto. | Se rechaza un caso nuevo sin ID. Se rechaza un caso existente si el ID introducido difiere del guardado. |
| **Formato de custodia** | Selecciona el formulario de cadena de custodia. Colombia lo genera en español e inglés, y Francia en francés e inglés. En un caso existente se usa la jurisdicción guardada. | Opcional (por defecto: Colombia (Fiscalía)) | Elija Colombia (Fiscalía) o Francia (scellé). | - |
| **Sello de tiempo confiable** | Contacta el servidor de la dirección de la TSA y solicita un sello de tiempo RFC 3161 para la última huella de la cadena de auditoría (solo se envía un hash), después de los informes de cada elemento y antes del informe de estadísticas. | Opcional (por defecto: Marcada) | Marque la casilla para solicitar el sello o desmárquela para omitir la solicitud. | - |
| **Dirección de la TSA** | Indica a qué dirección se envía la solicitud de sellado. Si la solicitud falla, el sello queda pendiente y la ejecución puede continuar. | Opcional (por defecto: http://timestamp.digicert.com) | Introduzca la dirección HTTP o HTTPS de una autoridad de sellado de tiempo. Con el sellado activado, una dirección vacía desactiva Iniciar revisión; un esquema no admitido deja el sello pendiente. El campo se puede editar cuando el sellado está activado. | - |
| **Certificado de firma (.p12/.pfx)** | Indica qué archivo PKCS#12 se usa para firmar los PDF generados. El archivo debe contener una clave privada RSA. | Opcional (por defecto: Vacío (PDF sin firma)) | Escriba la ruta al archivo o use Examinar en Windows. La aplicación rechaza una ruta que no apunta a un archivo. | - |
| **Examinar…** | Abre el selector del archivo de firma PKCS#12. | Botón | En Windows, seleccione un archivo .p12 o .pfx. | - |
| **Contraseña del certificado** | Permite abrir el archivo PKCS#12. La contraseña se mantiene en memoria y nunca se registra. | Opcional (por defecto: Vacío) | Introduzca la contraseña del archivo si tiene una. La ejecución falla si el archivo no se puede abrir. | - |
| **Archivo de referencia** | Un archivo que se sabe que proviene del dispositivo o la aplicación declarados (mismo modelo, versión de la aplicación y ajustes). La comparación requiere que se puedan analizar ambos archivos y reconocer sus contenedores. REFERENCE_CONSISTENT y REFERENCE_DIFFERS son señales, no pruebas. Al comprobar la referencia se registra su ruta. Su SHA-256 no está disponible si falla el cálculo de la huella o la lectura de la referencia. | Opcional (por defecto: Vacío (sin comparación)) | Escriba la ruta y salga del campo, o use Examinar en Windows. Déjelo vacío para no hacer la comparación. | Iniciar revisión se rechaza si la ruta no apunta a un archivo. Si no se puede analizar la evidencia o no se reconoce su contenedor, no se comprueba la referencia. En los demás casos, una referencia ilegible o no admitida genera REFERENCE_UNREADABLE y se omite la comparación. |
| **Examinar…** | Abre el selector del archivo de referencia. | Botón | En Windows, seleccione un archivo mp4, m4a, m4v, mov, 3gp, wav, ogg, opus o mp3. | - |
| **Límite de tiempo por archivo** | Define cuánto tiempo puede dedicar el proceso de trabajo aislado a un archivo multimedia. Si alcanza el límite, el proceso se detiene, el archivo recibe el hallazgo PARSER_FAILED (alto) y la ejecución continúa con el siguiente archivo. | Opcional (por defecto: 120 s) | Elija 60 s, 120 s, 600 s o 1800 s. Auméntelo para grabaciones largas o almacenamiento lento. | - |
| **Iniciar revisión** | Inicia el análisis. Durante la ejecución se bloquean las entradas de evidencia y los ajustes de la ejecución. | Botón | Haga clic cuando haya indicado una carpeta de caso o haya agregado al menos una entrada de evidencia y escrito una carpeta de salida. Al pulsar se hacen otras validaciones. | - |
| **Cancelar** | Solicita la detención antes del siguiente archivo, o entre bloques mientras se calcula la huella de un archivo. Un análisis multimedia ya iniciado termina primero. Si finaliza la etapa de escritura de resultados, la aplicación genera informes parciales con los resultados disponibles. | Botón | Haga clic durante la ejecución. | - |
| **ID de evidencia** | Muestra, para cada archivo vinculado al caso, su ID de evidencia y el resultado de la comparación con el registro: verificado, no coincide o no está en el registro del caso. | Opcional (por defecto: Desplegada) | Haga clic en el encabezado para desplegar o plegar la lista cuando haya resultados del caso. | - |
| **Resultados por archivo** | Enumera cada archivo analizado: número, nombre, estado y hasta cuatro códigos de hallazgo, seguidos del número de códigos adicionales. El estado sigue el hallazgo más grave: alto da Problema detectado, medio o bajo da Requiere atención, informativo o ninguno da Sin problemas. Un estado es una señal, no un veredicto. | Opcional (por defecto: Desplegada) | Haga clic en el encabezado para desplegar o plegar la lista cuando haya resultados. | - |
| **Abrir informe** | Abre el informe HTML de estadísticas en el idioma de informe seleccionado (inglés si se eligen los tres). | Botón | Haga clic cuando se muestren los resultados de una ejecución finalizada o cancelada. | - |
| **Abrir carpeta de logs** | Abre la carpeta de registros de la ejecución. | Botón | Haga clic cuando se muestren los resultados de una ejecución finalizada o cancelada. | - |
| **Advertencias** | Enumera las advertencias de la ejecución, incluida una solicitud de sello de tiempo fallida. | Opcional (por defecto: Desplegada) | Haga clic en el encabezado para plegar o desplegar la lista cuando haya advertencias. | - |

Qué escribe y muestra:

- Sin un caso, &lt;OUT&gt;/logs/&lt;RUN-ID&gt;/ contiene audit.jsonl, audit.log, hashes.csv y environment.json. &lt;OUT&gt;/reports/&lt;RUN-ID&gt;/ contiene statistics.json y statistics.&lt;LANG&gt;.html y statistics.&lt;LANG&gt;.pdf. Cada elemento procesado tiene una subcarpeta items/&lt;INDEX&gt;-&lt;FILENAME&gt;/ con technical.json, summary.json, custody.json y los archivos .&lt;LANG&gt;.html y .&lt;LANG&gt;.pdf correspondientes. Las estadísticas, las revisiones técnicas y los resúmenes usan los idiomas seleccionados para los informes. Los formularios de custodia usan los idiomas de la jurisdicción.
- Para un archivo multimedia cuyo contenedor se reconoce, la subcarpeta del elemento contiene también structure.json y metadata.json, y reference-comparison.json cuando se analiza al menos una referencia y se reconoce su contenedor. Las entradas de audit.jsonl se encadenan mediante huellas y registran las huellas de environment.json, hashes.csv, los informes por elemento, los informes estadísticos y los archivos JSON multimedia cuya huella se pudo calcular. La copia legible audit.log no se verifica.
- Con un caso, estos archivos se guardan en logs/ y reports/ dentro de &lt;CASE&gt;/runs/rv-avauth/&lt;RUN-ID&gt;/. La ejecución añade run_started y run_finished a case-log.jsonl. Al crear un caso se escribe case.json. El registro evidence/registry.json solo se lee.
- Si el sellado de tiempo RFC 3161 se realiza correctamente, se escriben timestamp-&lt;SEQ&gt;.tsr y timestamp-&lt;SEQ&gt;.json en la carpeta de logs. El número de secuencia se rellena con ceros hasta tener al menos cinco dígitos. Si la solicitud falla, la aplicación registra el sello como pendiente y muestra una advertencia.
- La ventana muestra el progreso, los tiempos, los recuentos de archivos y errores, los hallazgos por gravedad, los resultados por archivo, los ID de evidencia del caso cuando están disponibles y las advertencias. Las acciones de ayuda se guardan con las demás acciones de la interfaz en el preámbulo de auditoría de la siguiente ejecución.

La aplicación lee los archivos de evidencia sin modificarlos. Los hallazgos son señales, no veredictos: describen lo que muestran el contenedor, los bytes leídos y las huellas comparadas. Un archivo sin hallazgos no queda probado como auténtico, y un hallazgo no prueba una edición. Si la verificación de auditoría es correcta, no se detectaron entradas editadas, borradas ni reordenadas. Detectar un truncamiento o una reescritura completa requiere un anclaje externo.
<!-- help:end -->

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
| `--out` (`-o`) | Carpeta de salida (por defecto `rakvor-out`); con `--case-dir` la ejecución va dentro del caso. Una carpeta dentro de una carpeta de evidencia se rechaza antes de escribir nada. |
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
       final case-log entry: #4 9f2c…
       note: a case whose logs were all rewritten, or cut at the end with their run folders, cannot be told from an original: compare the final hash with a copy kept elsewhere
   ```

**Qué escribe:** nada. Solo lee.

**Cómo leer el resultado:** `OK` (código de salida 0) significa que el registro del caso, el registro de evidencia, el
log de auditoría de cada ejecución (de todas las herramientas Rakvor) y cada salida registrada están íntegros, y (con
`--rehash`) que cada elemento accesible sigue coincidiendo con el registro. Las advertencias (una ejecución aún en
curso, un elemento no accesible) se imprimen pero no hacen fallar la comprobación. También es un problema una carpeta de ejecución que el log del caso no anuncia, o una ejecución terminada
cuyo final falta allí. Los elementos registrados en una ruta de red se nombran, no se abren, salvo que añada
`--allow-network-paths`: esa ruta la escribió quien creó el caso. Añada
`--tsa-ca <archivo de CA>` para comprobar también quién emitió los sellos de tiempo; sin él, es una advertencia. `BROKEN` (código de salida 3) lista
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
salida 3 significa que el log falta o está roto; no se añade ningún sello de tiempo a un log con la cadena rota. Un sello de tiempo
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
