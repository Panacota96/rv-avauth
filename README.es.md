> La versión de referencia es la inglesa ([README.md](README.md)); esta traducción la sigue.

<p align="center"><img src="assets/brand/rv-mark.png" width="96" alt="Logo RV de Rakvor"></p>

# RV AvAuth

[English](README.md) · **Español** · [Français](README.fr.md)

<!-- forge:description -->
**Señales de autenticidad de audio y vídeo.** Comprueba la estructura del contenedor (MP4/MOV, OGG/Opus, WAV, MP3) y las huellas de codificadores; el análisis ENF llegará más adelante.
<!-- /forge:description -->

[![CI](https://github.com/Panacota96/rv-avauth/actions/workflows/ci.yml/badge.svg)](https://github.com/Panacota96/rv-avauth/actions/workflows/ci.yml)
![License](https://img.shields.io/badge/license-PolyForm%20Noncommercial%201.0.0-6B00FF)
![Windows 10/11](https://img.shields.io/badge/Windows-10%20%7C%2011-0078D6)

![Ventana principal tras analizar las muestras sintéticas](docs/images/gui-main.png)

```mermaid
flowchart LR
    A[/"File, folder<br/>or list"/] --> B["Hash<br/>1–2 algorithms, one read"]
    B --> C["Worker process<br/>re-hash · bounded parse<br/>MP4/MOV · WAV · Ogg · MP3"]
    C --> D["Signals<br/>structure · encoders · times<br/>durations · reference"]
    D --> E[["Reports<br/>statistics + per item"]]
    B -.-> L[("Audit log<br/>hash-chained")]
    C -.-> L
    D -.-> L
    E -.-> L
```

## Contenido

- [Qué obtiene](#qué-obtiene)
- [Instalar](#instalar)
- [Inicio rápido](#inicio-rápido)
- [Salidas](#salidas)
- [Documentación](#documentación)
- [Estructura del proyecto](#estructura-del-proyecto)
- [Contribuir, seguridad, licencia](#contribuir-seguridad-licencia)
- [Licencia](#licencia)

## Qué obtiene

| | |
| --- | --- |
| **Dos formas de usarlo** | `rv-avauth` (línea de comandos) y `rv-avauth-gui` (aplicación de escritorio para Windows 10/11). Mismo motor, mismos resultados. |
| **Contenedores** | MP4 / MOV / M4A / 3GP (árbol de cajas ISO BMFF, marcas, mvhd/tkhd/mdhd, hdlr, stsd, udta/meta/ilst/keys), WAV (RIFF/RF64, fmt, data, LIST/INFO, bext), Ogg (páginas, CRC-32, gránulos, cabeceras y proveedor Opus/Vorbis), MP3 (ID3v1/v2, Xing/Info/LAME, cada trama). |
| **Señales, no veredictos** | 37 hallazgos multimedia: contenedor que no coincide con la extensión, tamaños que no cuadran, datos finales sobrantes, truncamiento, rupturas de CRC/secuencia/gránulos Ogg, saltos de sincronía, cambios de parámetros, huellas de edición/transcodificación/conversores en línea frente al dispositivo alegado, horas incoherentes, duraciones que no coinciden, metadatos ausentes; cada uno con *lo que muestra* y *lo que no prueba*. Sin análisis ENF, de contenido ni de hablante en esta versión. |
| **Comparación con referencia** | `--reference FILE`: 11 aspectos estructurales comparados con un archivo que se sabe que viene del dispositivo o la aplicación alegados. |
| **Seguro ante archivos hostiles** | Analizadores en Rust puro (`#![forbid(unsafe_code)]`, cada lectura limitada por el tamaño real del archivo), un proceso auxiliar por archivo con límites de tiempo y memoria; un fallo cuesta un elemento (`PARSER_FAILED`), nunca la ejecución. |
| **Auditable** | Cada acción va a `logs/<RUN-ID>/audit.jsonl` (encadenado por hash); cada archivo escrito (informes, `structure.json`, `metadata.json`) tiene su hash y `verify-log` lo vuelve a comprobar. |
| **Informes** | Estadísticas por ejecución; por archivo una revisión técnica (vista del contenedor, flujos, horas, duraciones, codificadores, etiquetas, anomalías, árbol de estructura) y un resumen para el cliente, en HTML, PDF y JSON, en inglés, español o francés; formularios de custodia (Colombia / Francia). |
| **Carpeta del caso** | `--case-dir`: cada elemento se verifica contra el registro de la herramienta de ingreso (rv-hashinv) antes de analizarlo; `verify-case` comprueba toda la carpeta. Vea [docs/case-folder.md](docs/case-folder.md). |

## Instalar

**Windows 10/11**: descárguelo de la página [Releases](https://github.com/Panacota96/rv-avauth/releases):

- `rv-avauth-<version>-windows-x64-setup.exe`: instalador (acceso directo en el menú Inicio, añade la CLI al PATH), o
- `rv-avauth-<version>-windows-x64.zip`: portable, descomprima y ejecute; no se instala nada.

Compruebe la descarga antes de usarla (vea [SECURITY.md](SECURITY.md#verifying-a-release)).

**Desde el código fuente** (cualquier SO, Rust 1.88+; rustup instala la cadena de herramientas fijada en
`rust-toolchain.toml`):

```bash
cargo build --release
# binaries: target/release/rv-avauth and target/release/rv-avauth-gui
```

## Inicio rápido

```powershell
# Check the build first: every algorithm against published test vectors
rv-avauth self-test

# Analyse a folder of recordings with SHA-256 + MD5, reports in Spanish, for case CASE-2026-014
rv-avauth analyze -i D:\evidence -r --hash sha256,md5 --lang es --case CASE-2026-014 --actor "Ana Ruiz"

# French case: custody form in French + English, every PDF signed with your certificate
$env:RV_SIGN_PASSWORD = Read-Host -AsSecureString | ConvertFrom-SecureString -AsPlainText
rv-avauth analyze -i D:\evidence -r --jurisdiction fr --sign-cert C:\certs\examiner.p12 --lang fr

# Compare with a file known to come from the claimed phone (same model, app version, settings)
rv-avauth analyze -i D:\evidence\IMG_0042.MOV --reference D:\refs\IMG_0040.MOV

# Más tarde, comprobar si el log de la ejecución se modificó después de escribirse (también verifica el
# sello de tiempo RFC 3161 y la firma de la TSA; agregue --tsa-ca <raíces de la TSA.pem> para validar la
# cadena del certificado de la TSA)
rv-avauth verify-log rakvor-out\logs\<RUN-ID>

# The run was offline? Add the trusted timestamp once the network is back
rv-avauth timestamp rakvor-out\logs\<RUN-ID>
```

Las seis tareas habituales, paso a paso, y cada botón de la aplicación de escritorio:
[docs/quick-guide.es.md](docs/quick-guide.es.md). Cada opción, ejemplo y código de salida:
[docs/usage-cli.md](docs/usage-cli.md) (generado desde `--help`, en inglés). La aplicación de escritorio:
[docs/usage-gui.es.md](docs/usage-gui.es.md). Una muestra lista para usar: [examples/](examples/README.md).

## Salidas

```mermaid
flowchart TB
    OUT["&lt;OUT&gt;/"] --> LOGS["logs/&lt;RUN-ID&gt;/"]
    OUT --> REP["reports/&lt;RUN-ID&gt;/"]
    LOGS --> L1["audit.jsonl — chained actions"]
    LOGS --> L2["audit.log — same, readable"]
    LOGS --> L3["hashes.csv — hash register"]
    LOGS --> L4["environment.json — versions, OS, host"]
    REP --> R1["statistics.json / .LANG.html / .LANG.pdf"]
    REP --> IT["items/NNNNN-name/"]
    IT --> T["technical.json / .LANG.html / .LANG.pdf"]
    IT --> S["summary.json / .LANG.html / .LANG.pdf"]
    IT --> K["custody.json / custody.es|fr + .en .html/.pdf"]
    IT --> M["structure.json · metadata.json · reference-comparison.json"]
    LOGS --> L5["timestamp-N.tsr — RFC 3161 token"]
```

| Código de salida | Significado |
| :-: | --- |
| 0 | Terminado, ningún hallazgo de severidad alta |
| 1 | Error de ejecución |
| 2 | Error de uso (p. ej. tres algoritmos de hash) |
| 3 | Terminado con hallazgos de severidad alta / cadena de auditoría rota |
| 130 | Cancelado (se escriben informes parciales) |

## Documentación

| Página | Para |
| --- | --- |
| [docs/quick-guide.es.md](docs/quick-guide.es.md) | Las seis tareas habituales (analizar archivos, analizar una carpeta de caso, comparar con una referencia, verify-log, verify-case, timestamp), cada botón de la GUI, códigos de salida |
| [docs/usage.es.md](docs/usage.es.md) | Recorrido completo de un caso: ingreso, análisis, `verify-case`, leer cada salida, solución de problemas |
| [docs/installation.es.md](docs/installation.es.md) | Instalar y verificar una versión (SHA256SUMS, procedencia, Authenticode), compilar desde el código fuente para auditores |
| [docs/theory.md](docs/theory.md) | Por qué funciona cada paso: parte en lenguaje sencillo para clientes y tribunales, parte pericial con algoritmos y valores reales (en inglés) |
| [docs/admissibility.md](docs/admissibility.md) | Requisitos de Colombia, Francia/UE, ISO/IEC y EE. UU./Reino Unido frente a la herramienta, lista de brechas, lista de control del perito (en inglés) |
| [docs/usage-cli.md](docs/usage-cli.md) | Cada comando y opción (generado desde `--help`, en inglés) |
| [docs/usage-gui.es.md](docs/usage-gui.es.md) | Usar la aplicación de escritorio |
| [docs/architecture.md](docs/architecture.md) | Cómo encajan el motor, la CLI y la GUI (en inglés) |
| [docs/forensic-audit.md](docs/forensic-audit.md) | Rastro de auditoría, cadena de hash, manejo de la evidencia, correspondencia con ISO/IEC 27037 (en inglés) |
| [docs/reports.md](docs/reports.md) | Tipos de informe, campos, esquemas JSON, idiomas (en inglés) |
| [docs/contracts.md](docs/contracts.md) | Los formatos que comparten todas las herramientas Rakvor: quién escribe cada archivo, quién lo lee y las reglas para ambos (en inglés) |
| [docs/case-folder.md](docs/case-folder.md) | Carpeta de caso compartida: registro de evidencia, registro del caso, herramientas de ingreso frente a análisis, `verify-case` (en inglés) |
| [docs/development.md](docs/development.md) | Compilar, probar, CI/CD y publicar (en inglés) |
| [docs/release-process.md](docs/release-process.md) | Paquetes de Windows, firma de código y versiones de GitHub, paso a paso (en inglés) |
| [docs/adr/](docs/adr/) | Decisiones de arquitectura: [0001 por qué Rust](docs/adr/0001-language.md), [0002 alcance y supuestos de la v0.1](docs/adr/0002-scope.md) |

El README, la guía rápida, la guía de uso, la guía de la aplicación de escritorio y la guía de instalación existen
también en español (`.es.md`) y en francés (`.fr.md`); las páginas en inglés son la referencia.

## Estructura del proyecto

```text
rv-avauth/
├── src/
│   ├── media/     rv-avauth-media: bounded container parsers, encoder table, signals, reference
│   ├── core/      engine library: input, hashing, media analysis + worker, audit log, reports (never prints)
│   ├── cli/       rv-avauth command line (clap)
│   └── gui/       rv-avauth-gui desktop app (egui); state.rs holds all testable rules
├── templates/     HTML report templates + CSS (Jinja2/minijinja compatible)
├── i18n/          report wording: en.json, es.json, fr.json
├── schemas/       JSON Schemas of the three report kinds
├── docs/          documentation (Mermaid diagrams render on GitHub)
├── scripts/       docs checks (translations keep the shape of the English pages)
├── tests/         sample generator (make_samples.py), Python verifiers of the audit chain and reports
├── examples/      synthetic sample evidence + reference + expected findings and hashes + run scripts
├── packaging/     Windows installer (Inno Setup)
└── .github/       CI and release workflows
```

## Contribuir, seguridad, licencia

- Cómo contribuir: [CONTRIBUTING.md](CONTRIBUTING.md) · Cambios: [CHANGELOG.md](CHANGELOG.md)
- Reportar una vulnerabilidad de forma privada: [SECURITY.md](SECURITY.md)
- Licencia: ver [Licencia](#licencia). Avisos de terceros: [NOTICE](NOTICE).

## Licencia

Código disponible, uso no comercial: [PolyForm Noncommercial 1.0.0](LICENSE). Cualquiera puede usar, estudiar,
modificar y compartir RV AvAuth con fines no comerciales. Se exige el crédito en todo uso: "RV AvAuth by Rakvor", y
conservar la línea `Required Notice:` de [LICENSE](LICENSE). El uso comercial (venderla, servicios pagos, uso en el
trabajo remunerado de una empresa con fines de lucro) requiere una licencia escrita de Rakvor: ver
[COMMERCIAL.md](COMMERCIAL.md). Rakvor conserva todos los derechos comerciales como titular de los derechos de autor.
Los textos de licencia de Rakvor ([COMMERCIAL.md](COMMERCIAL.md), [NOTICE](NOTICE), esta sección) son borradores,
pendientes de verificación por un abogado (*to be verified*; Colombia, Francia), y no constituyen asesoría legal. Los
componentes de terceros conservan sus propias licencias: [NOTICE](NOTICE).
