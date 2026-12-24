> La versión de referencia es la inglesa ([usage-gui.md](usage-gui.md)); esta traducción la sigue.

# Usar la aplicación de escritorio (Windows 10/11)

Inicie **RV AvAuth** desde el menú Inicio (instalador) o haga doble clic en `rv-avauth-gui.exe` (zip portable). No hace
falta instalar ningún otro software; la aplicación también funciona en máquinas virtuales sin controlador gráfico
(renderizado por software). Qué hace cada botón y qué escribe, tarea por tarea: [quick-guide.es.md](quick-guide.es.md).

![Ventana principal tras analizar las muestras sintéticas con un archivo de referencia](images/gui-main.png)

La captura se genera sin pantalla a partir de una ejecución real del núcleo sobre `examples/sample/evidence` con
`examples/sample/reference/camera-reference.mov`:
`cargo run -p rv-avauth-gui --example gui_screenshot -- docs/images/gui-main.png en`.

## Cómo usar la ayuda de la aplicación

Seleccione **Cómo usar** a la derecha de la barra superior. El panel describe el propósito, los pasos,
los campos, los botones y las rutas de salida de la pantalla de revisión. Los campos obligatorios llevan
un ` *`. Pase el puntero sobre un campo o botón para ver qué hace. Seleccione **Cerrar** o pulse Escape
para volver al formulario.

**Abrir la guía** abre la [guía rápida](quick-guide.es.md) instalada en el idioma de la interfaz si el
archivo está presente. La apertura de la ayuda, la apertura de la guía y el cierre de la ayuda quedan
pendientes para el log de auditoría de la siguiente ejecución
(`ui_help_opened`, `ui_help_guide_opened`, `ui_help_closed`).

```mermaid
flowchart LR
    B["Cómo usar (barra superior)"] --> P["Ayuda de la pantalla de revisión"]
    P --> S["Propósito y pasos"]
    P --> F["Campos y botones"]
    P --> O["Logs e informes"]
    P --> G["Abrir la guía"]
    D["Datos de ayuda traducidos"] --> P
    D --> Q["Tabla de campos de la guía rápida"]
    D --> T["Texto al pasar el puntero y marcas de obligatorio"]
```

El recorrido de carpetas omite los enlaces simbólicos, las uniones (junctions) y los archivos especiales. La advertencia y el informe estadístico muestran la cantidad. La aplicación enumera hasta tres ejemplos y `audit.jsonl` registra cada entrada omitida. Durante una ejecución, la ventana ignora los archivos y carpetas que se suelten en ella y muestra un aviso. Si el proceso de trabajo se detiene de forma inesperada, la aplicación marca la ejecución como fallida. Su carpeta está incompleta.

## Flujo de trabajo

```mermaid
flowchart TD
    A["1 · Evidence<br/>Add files… / Add folder… / drag & drop / type a path"] --> B
    B["2 · Hash algorithms<br/>tick 1 or 2 (a third box is disabled)"] --> C
    C["3 · Reports<br/>language · output folder · examiner · case ID"] --> M
    M["5 · Media analysis<br/>reference file · time limit per file"] --> D
    D["Start review"] --> E{"Running"}
    E -->|progress bar, elapsed, remaining| E
    E -->|Cancel| F["Partial reports + run_cancelled in the log"]
    E -->|done| G["Open report · Open log folder"]
```

## La ventana

| Zona | Qué hace |
| --- | --- |
| **1. Evidencia** | *Agregar archivos…* y *Agregar carpeta…* abren los selectores de Windows. También puede arrastrar archivos o carpetas a la ventana (o al icono de `rv-avauth-gui.exe` antes de iniciarla), o pegar una ruta y pulsar Enter. *Incluir subcarpetas* está activada por defecto. Quite una entrada con **x**. |
| **2. Algoritmos de hash** | Marque uno o dos. Con dos marcados, los demás se desactivan; no puede desmarcar el último. |
| **3. Informes** | Idioma (English, Español, Français, o los tres; el de la interfaz hasta que elija otro), carpeta de salida (nunca dentro de una carpeta de evidencia), nombre del perito (por defecto su usuario de Windows), id del caso opcional. |
| **4. Confianza** | *Formato de custodia* (Colombia / Francia), *Sello de tiempo confiable*: *Solicitarlo (envía solo un hash al servidor de abajo)*, activado por defecto; *Dirección de la TSA* se puede editar, y **Examinar…** junto a *Certificado de firma (.p12/.pfx)* para elegir su certificado, con su *Contraseña del certificado* (solo en memoria, nunca se registra), para que cada PDF quede firmado. |
| **5. Análisis multimedia** | *Archivo de referencia*: archivo opcional que se sabe que viene del dispositivo o la aplicación alegados (mismo modelo, versión de la aplicación y ajustes); cada elemento multimedia se compara con él (`REFERENCE_CONSISTENT` / `REFERENCE_DIFFERS`), y su SHA-256 se registra. *Límite de tiempo por archivo*: 60, 120 (por defecto), 600 o 1800 s para el proceso auxiliar aislado (la CLI ofrece además `--worker-memory`). Se analizan MP4/MOV/M4A/3GP, WAV, Ogg/Opus y MP3; sin análisis ENF, de contenido ni de hablante. |
| **Idioma de la interfaz** | Selector arriba a la derecha: English, Español, Français. Cambia cada etiqueta al instante; es independiente del idioma de los informes. |
| **Iniciar revisión / Cancelar** | Iniciar se activa cuando se ha agregado evidencia. Durante una ejecución los ajustes se bloquean y el botón pasa a ser *Cancelar*. Cerrar la ventana durante una ejecución también la cancela: la ventana sigue abierta hasta completar los informes parciales y el registro de auditoría (una solicitud de sello de tiempo pendiente puede tardar hasta 15 segundos, y un archivo en un almacenamiento que no responde, más). Si la propia ejecución falla o no se puede completar el registro del caso, se muestra el error y hay que cerrar la ventana otra vez. |
| **Progreso** | Barra por bytes procesados, `archivos hechos / total`, tiempo transcurrido (siempre en movimiento) y tiempo restante estimado. Debajo se muestra el archivo que se está leyendo. |
| **Resultado** | Conteos por severidad, cada hallazgo de severidad alta o media con su archivo, el estado del sello de tiempo y la carpeta de logs, *Resultados por archivo* (número, nombre, estado y los primeros códigos de hallazgo de cada archivo), **Abrir informe** (página de estadísticas en su idioma) y **Abrir carpeta de logs**. |

## Carpeta del caso

Rellene **Carpeta del caso** en la sección 1 para trabajar dentro de una carpeta de caso compartida (vea
[case-folder.md](case-folder.md)). Para una carpeta nueva, rellene también **ID del caso** (y la jurisdicción del
formulario de custodia): se escriben una sola vez en `case.json`. Mientras haya una carpeta de caso, la **Carpeta de
salida** muestra `<case>/runs/rv-avauth/<RUN-ID>` y no se puede editar, y puede iniciar sin agregar evidencia (se
examina cada elemento registrado). Tras la ejecución, el panel de resultados lista el **id de evidencia** de cada
elemento (E0001…) y su estado (registrado, verificado, discrepancia, no está en el registro). El cambio se audita como
`ui_case_dir_changed`.

RV Hub abre la aplicación con la carpeta del caso ya rellenada: `rv-avauth-gui.exe --case-dir <CASE> [FILES...]` (o
`--case-dir=<CASE>`). El log de auditoría empieza entonces con `ui_case_dir_from_launcher` (la ruta y `at_utc`); un
`--case-dir` sin carpeta se ignora, se muestra en la ventana y se registra como `ui_launch_argument_ignored`.

## Qué registra la GUI

Sus elecciones forman parte del registro de la evidencia. Antes de que empiece la ejecución, la GUI las escribe en el
log de auditoría:

| Acción | Se registra como |
| --- | --- |
| Agregar / quitar evidencia | `ui_input_added`, `ui_input_removed` |
| Cambiar la selección de hash | `ui_hash_selection_changed` |
| Cambiar el idioma / las subcarpetas | `ui_language_changed`, `ui_recursive_changed` |
| Abierta por RV Hub con `--case-dir` | `ui_case_dir_from_launcher`, `ui_case_dir_changed` (o `ui_launch_argument_ignored`) |
| Cambiar el archivo de referencia | `ui_reference_changed` (ruta, o null cuando se borra) |
| Cambiar el límite de tiempo por archivo | `ui_worker_timeout_changed` (segundos) |
| Pulsar Iniciar | `ui_start_clicked` (ajustes finales, incluidos `reference` y `worker_timeout_s`) |
| Pulsar Cancelar | `item_cancelled`, `run_cancelled` |
| Cerrar la ventana durante una ejecución | `run_cancelled` si aún se procesaban archivos, y después `run_finished` |

Los errores durante la ejecución aparecen en **Advertencias** y en el log como `item_error`. Los mensajes de validación
mostrados *antes* de una ejecución (p. ej. "Agregue al menos un archivo o una carpeta") no se registran, porque aún no
existe ninguna ejecución, y por tanto ningún log.

## Mismos resultados que la línea de comandos

La GUI llama al mismo motor que `rv-avauth analyze`. Una ejecución desde la GUI con la misma evidencia, los mismos
algoritmos y el mismo idioma da hashes y hallazgos idénticos; `environment.json` registra `"frontend": "gui"` y los
ajustes usados.
