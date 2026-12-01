> La versión de referencia es la inglesa ([installation.md](installation.md)); esta traducción la sigue.

# Instalación y verificación (Windows 10/11)

RV AvAuth se ejecuta **localmente** en el equipo Windows 10 u 11 (x64) del perito. No necesita derechos de
administrador, ni entorno de ejecución (runtime de C estático), ni red, salvo para el sello de tiempo RFC 3161
opcional y la verificación opcional de versiones. Esta página cubre: obtener una versión, **probar que es la
compilación auténtica**, instalarla (zip portable o instalador por usuario), el self-test de la primera ejecución, el
uso sin red, la compilación desde el código fuente para auditores, dónde quedan los archivos y la desinstalación.

Por qué importa la verificación: un tribunal puede preguntar cómo sabe usted que el programa que ejecutó es aquel cuyo
código fuente revisó un experto. Los pasos 2–4 y 6 dan esa respuesta; conserve su salida en el expediente del caso
([admissibility.md](admissibility.md#examiner-checklist-before-filing-a-report), paso 3, en inglés).

```mermaid
flowchart TB
    A["1 · Descargar los archivos de la versión<br/>zip o setup.exe + SHA256SUMS"] --> B["2 · SHA-256 de cada archivo<br/>= SHA256SUMS?"]
    B -->|no| X["Deténgase: no lo use<br/>vuelva a descargar, informe"]
    B -->|sí| C["3 · Procedencia<br/>gh attestation verify"]
    C -->|falla| X
    C -->|ok| D["4 · Authenticode<br/>(cuando la versión está firmada)"]
    D --> E{"5 · Instalar"}
    E -->|portable| F["Desbloquear + extraer el zip"]
    E -->|instalador| G["setup.exe por usuario<br/>sin administrador"]
    F --> H["6 · self-test + ejecución de muestra<br/>resumen esperado, verify-log"]
    G --> H
    H -->|ok| J["Listo para los casos<br/>conserve las salidas"]
    H -->|difiere| X
```

## Requisitos

| Elemento | Requisito |
| --- | --- |
| Sistema operativo | Windows 10 u 11, x64 (`MinVersion=10.0`, `ArchitecturesAllowed=x64compatible` en el instalador). Linux/macOS: compilar desde el código fuente. |
| Derechos | Usuario estándar. El instalador es por usuario (`PrivilegesRequired=lowest`). |
| Disco | Los dos ejecutables y la documentación (unos pocos MB); las salidas necesitan unos 11 archivos de informe por elemento para un idioma (19 con `--lang all`) más los logs. |
| Memoria | Los archivos se leen por bloques de 1 MiB: el uso de memoria no crece con el tamaño de los archivos. |
| Gráficos | Ninguno: la GUI también funciona en máquinas virtuales sin controlador de GPU (renderizado por software). |
| Red | Ninguna, salvo la solicitud opcional de sello de tiempo (ver el [paso 7](#7-uso-sin-red-y-en-equipos-aislados)) y la verificación opcional de versiones (fila siguiente). |
| Verificación de versiones | Opcional, solo aviso: la aplicación de escritorio al arrancar y `rv-avauth update-check` leen la página pública de la última versión en github.com ([Verificación de versiones](#verificación-de-versiones)); `RV_NO_UPDATE_CHECK=1` la desactiva. |

## 1. Descarga

Archivos de la versión en la página GitHub Releases del repositorio (`Panacota96/rv-avauth`):

| Archivo | Qué es |
| --- | --- |
| `rv-avauth-X.Y.Z-windows-x64.zip` | Portable: `rv-avauth.exe`, `rv-avauth-gui.exe`, README, LICENSE, COMMERCIAL.md, NOTICE, CHANGELOG, `docs/`, `examples/` |
| `rv-avauth-X.Y.Z-windows-x64-setup.exe` | Instalador Inno Setup, por usuario |
| `SHA256SUMS` | SHA-256 del zip, del instalador y del SBOM (formato `sha256sum`: `<hash>  ./<archivo>`) |
| `sbom.cdx.json` | Lista de materiales de software CycloneDX (cada dependencia Rust y su versión) |

Póngalos en una carpeta, p. ej. `C:\Rakvor\downloads\rv-avauth-0.1.0\`.

## 2. Verificar la descarga

```powershell
cd C:\Rakvor\downloads\rv-avauth-0.1.0
Get-Content .\SHA256SUMS | ForEach-Object {
    $hash, $name = $_ -split '\s+', 2
    $name = $name.TrimStart('*').Replace('./', '')
    if (Test-Path $name) {
        $actual = (Get-FileHash -Algorithm SHA256 $name).Hash.ToLower()
        if ($actual -eq $hash) { "OK    $name" } else { "FAIL  $name  (got $actual)" }
    } else { "skip  $name (not downloaded)" }
}
```

```bash
sha256sum -c --ignore-missing SHA256SUMS      # Linux, o Git Bash en Windows
```

Cada archivo descargado debe imprimir `OK`. `SHA256SUMS` lo produce el mismo flujo de trabajo y no está atestado él
mismo: el paso 3 es la verificación más fuerte.

## 3. Verificar la procedencia de la compilación

Cada zip e instalador lleva una atestación de procedencia de compilación de GitHub (`actions/attest-build-provenance`):
una declaración firmada de que ese archivo exacto lo compiló el flujo de publicación del repositorio a partir de un
commit dado. En un equipo con acceso a internet y la CLI de GitHub:

```powershell
gh attestation verify .\rv-avauth-0.1.0-windows-x64.zip --repo Panacota96/rv-avauth
gh attestation verify .\rv-avauth-0.1.0-windows-x64-setup.exe --repo Panacota96/rv-avauth
```

La salida nombra el flujo de trabajo (`.github/workflows/release.yml`) y el commit de origen; anote ambos. Para un
laboratorio aislado, verifique en un equipo conectado y lleve los archivos verificados en un soporte protegido contra
escritura (la CLI de GitHub también puede descargar el paquete de atestación y la raíz de confianza para
verificaciones sin red; ver `gh attestation verify --help`). `SHA256SUMS` y el SBOM no están atestados.

## 4. Verificar la firma Authenticode (versiones firmadas)

El flujo de publicación firma `rv-avauth.exe`, `rv-avauth-gui.exe` y el instalador **solo cuando hay un
certificado de firma de código configurado** para el repositorio. Las versiones se firman con el certificado de firma
de código **interno** de Rakvor ("Rakvor Code Signing (internal)", emitido por "Rakvor Internal Code Signing Root
CA"). No es un certificado público: Windows solo confía en él en los equipos donde está instalada la raíz de Rakvor
(los portátiles de Rakvor, ya que la herramienta se usa localmente y no se distribuye). Auditores y clientes
verifican las versiones con los pasos 2–3 y pueden inspeccionar la firma con la huella de la raíz que figura abajo.

Instale la raíz una vez por equipo Rakvor (PowerShell como el usuario que ejecuta la herramienta; el archivo es
`packaging/signing/rakvor-code-signing-root.cer` en el repositorio):

```powershell
# Compruebe primero la huella; debe ser exactamente:
#   SHA-256 DC9BA1A2FCD4F0633C5214B7CCEB25BED8F3F7D9EBAF111590250CBCAA83DF60
(New-Object System.Security.Cryptography.X509Certificates.X509Certificate2 .\rakvor-code-signing-root.cer).GetCertHashString([System.Security.Cryptography.HashAlgorithmName]::SHA256)
Import-Certificate -FilePath .\rakvor-code-signing-root.cer -CertStoreLocation Cert:\CurrentUser\Root
```

Windows muestra un cuadro de confirmación para la nueva raíz; acéptelo solo si la huella coincidió. Sin la raíz,
`Get-AuthenticodeSignature` informa `UnknownError` (cadena hacia una raíz no confiable) y SmartScreen puede advertir
igualmente en la primera ejecución. Verifique:

```powershell
Get-AuthenticodeSignature .\rv-avauth-0.1.0-windows-x64-setup.exe |
    Format-List Status, StatusMessage, SignerCertificate, TimeStamperCertificate
# después de extraer el zip:
Get-AuthenticodeSignature .\rv-avauth.exe, .\rv-avauth-gui.exe | Format-Table Status, Path
```

| Estado | Significado |
| --- | --- |
| `Valid` | Firmado e intacto; el firmante debe ser "Rakvor Code Signing (internal)" |
| `UnknownError` | Firmado, pero la raíz de Rakvor no está instalada en este equipo (instálela como arriba) |
| `NotSigned` | La versión se compiló sin certificado de firma: apóyese en los pasos 2–3; Windows SmartScreen advertirá |
| `HashMismatch` / otro | Deténgase: el archivo fue alterado después de firmarse |

Con el Windows SDK, `signtool verify /pa /v rv-avauth.exe` da la cadena completa.

## 5. Instalar

### 5a. Zip portable

```powershell
# solo después de los pasos 2–4
Unblock-File .\rv-avauth-0.1.0-windows-x64.zip
Expand-Archive .\rv-avauth-0.1.0-windows-x64.zip -DestinationPath C:\Rakvor\tools\rv-avauth-0.1.0
cd C:\Rakvor\tools\rv-avauth-0.1.0
.\rv-avauth.exe --version
```

Conserve una carpeta por versión para poder volver a ejecutar un caso pasado con la versión exacta registrada en su
`environment.json`. Opcional, solo para la sesión actual: `$env:Path += ";C:\Rakvor\tools\rv-avauth-0.1.0"`.

### 5b. Instalador (por usuario, sin administrador)

Haga doble clic en `rv-avauth-X.Y.Z-windows-x64-setup.exe` (asistente en inglés, español o francés). Instala en
`%LOCALAPPDATA%\Programs\Rakvor\RV AvAuth\`, crea un grupo *Rakvor* en el menú Inicio (aplicación + documentación) y
ofrece dos tareas: **Add the rv-avauth command to PATH** (PATH del usuario, marcada en la primera instalación) y un
icono en el escritorio. Abra luego una terminal **nueva** para que el PATH se aplique.

Sin intervención:

```powershell
.\rv-avauth-0.1.0-windows-x64-setup.exe /VERYSILENT /SUPPRESSMSGBOXES /NORESTART /TASKS="addtopath"
```

El instalador copia los ejecutables, README, LICENSE, COMMERCIAL.md, NOTICE, CHANGELOG, `docs\` y la evidencia de
muestra (`examples\sample\evidence\`), no los scripts de la muestra ni `expected_hashes.csv` (esos están en el zip y
en el árbol de código).

<!-- forge:domain -->

### 5c. Bibliotecas nativas

Ninguna. RV AvAuth son dos ejecutables autónomos: el hash, los analizadores de contenedores multimedia (código propio
en Rust puro, sin FFmpeg ni bibliotecas de códecs), el generador de PDF, el cliente RFC 3161 y el firmante CMS están
compilados dentro (crates Rust puras, listadas en el SBOM), y el runtime de C se enlaza estáticamente
(`.cargo/config.toml`). No hay ninguna DLL que verificar ni que mantener junto a los ejecutables. El análisis
multimedia se ejecuta en un proceso hijo del mismo ejecutable (`rv-avauth.exe worker …`); los antivirus pueden
mostrarlo como un segundo proceso `rv-avauth.exe` durante una ejecución.
<!-- /forge:domain -->

## 6. Self-test de la primera ejecución y muestra

```powershell
rv-avauth --version
rv-avauth self-test
```

`self-test` imprime `PASS` para md5, sha1, sha256, sha512, sha3-256 y blake3 (respuestas conocidas para `"abc"`),
código de salida 0. Solo prueba las implementaciones de hash. Luego ejecute la muestra sintética, que ejercita los
analizadores multimedia, el aislamiento del proceso auxiliar, los informes y la cadena de auditoría:

```powershell
# portable zip (script included): self-test, sample scan, verify-log, hashes.csv vs expected_hashes.csv
.\examples\sample\run.ps1 -Bin .\rv-avauth.exe

# installer (no script installed): run it by hand into a temporary folder
$app = "$env:LOCALAPPDATA\Programs\Rakvor\RV AvAuth"
$out = Join-Path $env:TEMP "rv-avauth-check"
rv-avauth analyze -i "$app\examples\sample\evidence" --hash sha256,md5 --out $out --progress none --no-timestamp
$LASTEXITCODE                                  # 0
rv-avauth verify-log (Get-ChildItem "$out\logs" | Select-Object -Last 1).FullName   # OK … chain intact
```

<!-- forge:domain -->
Resumen esperado: **22 elementos, 0 errores, hallazgos high 0, medium 21, low 11, info 33**, código de salida 0 (los
códigos por archivo se listan en `examples\sample\expected_findings.json` y en
[examples/README.md](../examples/README.md)). La columna SHA-256 de `hashes.csv` debe ser igual a
`examples\sample\expected_hashes.csv` (calculado de forma independiente con Python):

| Archivo | Tamaño | SHA-256 |
| --- | --: | --- |
| `bad-fmt.wav` | 8044 | `2a9fdfaaa676bcb23a6287a8d47dbf67054cabbc29e776e68c6a1faea497607c` |
| `broken-box.mp4` | 508 | `8b8222a8797a6a43e5a55e4c354d2bbc80483bf0e53da98cf692fbe41825dad7` |
| `camera-edited.mov` | 8947 | `bd4eea53f0f3f205a7730de196c72d794439d62f775a8a72e0eb92e8752481fc` |
| `camera-original.mov` | 8908 | `254d29eb4597ceb24ef61eb80be8f6003b57775b771ef0d7f6650b4a10e13968` |
| `camera-renamed.mp4` | 8908 | `30c64e55f76721ade9f5f79c6de056f6ba8c8b9a05986ee0a0ec24298f43ff3b` |
| `chained.ogg` | 698 | `d6f24a015f98a75ae21009f955752b25482adfc392028a23b1efb59d349d74e5` |
| `duration-mismatch.mp4` | 8605 | `4592193872ccae97969bfa5d9e413cd37cc5fea72ab0ccad2ccc8aaf8717cd88` |
| `empty.wav` | 0 | `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855` |
| `memo-converted.mp3` | 8860 | `652bcc31f2d8d7cf1b14a395f5c902faf8e8c346ee75c1d203023f829d7da538` |
| `memo-lame.mp3` | 8845 | `0960d7790b02a2f9b7465122b6bb07ea92544fcf135d9f056bf7695804d36848` |
| `memo-spliced.mp3` | 6550 | `96a830ca6182210917e31da8834da7601c119d4d02ae33e73dba3da83a04c2c8` |
| `memo-truncated.mp3` | 4370 | `4317a691facb577a74ca21c4499abf02c2c44b33efb8ba436ce4a247d3b41123` |
| `notes.txt` | 52 | `21a46d32a5b74e8723bfdfeaa46ed3aff34b7560a3ea7c2de894f260eda246a8` |
| `renamed-wave.mp3` | 8044 | `6447655c6c4cf7c218dca1c7d4c7eb8fea996a57d594aed5dd2b7c6a6a157a87` |
| `tone-appended.wav` | 10092 | `abcf6e36ca959922734e7b51847d989ed7eca6eda1880f0f1321c8aea4d94b41` |
| `tone-edited-audacity.wav` | 8710 | `9f52333f186f5e8010d76f9680e5d21670787823f9a073641ecab73dfbb99415` |
| `tone-original.wav` | 8710 | `08dd5a8ddd337dde79ef6eca4ff954b4a2f2cb713f363f3b840f0b10b0a499b3` |
| `tone-truncated.wav` | 4044 | `8aef037ccc0ff27c472096d1b668f9f1461b653a45b10a60a99eabb15ffb6f19` |
| `voice-note-spliced.opus` | 339 | `7c364dc0a198c8f1ed2758ddb310018eae099da5171998d314a1ed0242a46326` |
| `voice-note-truncated.opus` | 223 | `b3bb0f569d1d464f71ed285efcca67d7c783ba5d48620df7f6856b74c0b1e863` |
| `voice-note.opus` | 243 | `29976f39fbcd39bde3daad92b3c0034300f4b9c68abedfcd64a1aaa94b68c68e` |
| `voice-reencoded.m4a` | 8655 | `1548b79cff855b81beb60c5fa692eef09a6dd1eb7cf7287c8e171b44bddbee6a` |

`run.ps1` / `run.sh` hacen esta comparación ellos mismos: leen `logs\<RUN-ID>\hashes.csv` de la herramienta y comparan el
tamaño, el SHA-256 y el MD5 de cada archivo con `expected_hashes.csv`, imprimen
`hashes.csv matches expected_hashes.csv (22 files: size, SHA-256, MD5)` y salen con 3 ante cualquier diferencia. Para el
instalador (no se instala ningún script), compare la tabla de arriba con `$out\logs\<RUN-ID>\hashes.csv`, o ejecute
`python tests\verify_chain.py <carpeta de logs>` desde el árbol de código, que vuelve a calcular el hash de cada archivo
de `hashes.csv` y de cada salida que registra el log de auditoría.
<!-- /forge:domain -->

Conserve la salida de la consola y la carpeta de la ejecución como registro de esta verificación.

## 7. Uso sin red y en equipos aislados

Además de la verificación opcional de versiones ([Verificación de versiones](#verificación-de-versiones)), el **único**
acceso a la red en el código es la solicitud de sello de tiempo RFC 3161 (un HTTP POST de un hash de 32 bytes a la
TSA, [src/core/src/trust.rs](../src/core/src/trust.rs)). No hay telemetría ni verificación de licencia.

| Para desactivar el sello de tiempo | Cómo |
| --- | --- |
| Una ejecución de la CLI | `--no-timestamp` |
| Todas las ejecuciones de la CLI en este equipo / sesión | `$env:RV_NO_TIMESTAMP = "1"` (o defínala como variable de entorno del usuario) |
| GUI | desmarque **4. Confianza → Sello de tiempo confiable** antes de **Iniciar revisión** |

Una ejecución sin red con el sello de tiempo activado termina igualmente: registra `timestamp_pending` y el informe de
estadísticas muestra un aviso. Más tarde, en una máquina que llegue a la TSA, ejecute `rv-avauth timestamp <carpeta
de logs>` (vuelve a verificar la cadena y luego agrega `timestamp_obtained`). Para usar una TSA interna o cualificada,
pase `--tsa-url` (vea
[admissibility.md](admissibility.md#53-eidas--regulation-eu-9102014-as-amended-by-eu-20241183), en
inglés). El sello de tiempo solo es cualificado en el sentido de eIDAS si la dirección de la TSA es la de un prestador
cualificado de servicios de confianza (QTSP) inscrito en una lista de confianza de la UE; la dirección por defecto
(DigiCert) no lo es (*to be verified*: por verificar con un abogado). El sistema operativo no impone la restricción de red; en un puesto conectado, una regla de salida
del Firewall de Windows para `rv-avauth.exe` / `rv-avauth-gui.exe` que solo permita el host de la TSA la impone.

## 8. Compilar desde el código fuente para auditores

### Cadena de herramientas

| Elemento | Versión |
| --- | --- |
| Rust | Fijada por [rust-toolchain.toml](../rust-toolchain.toml): **1.97.0** con rustfmt y clippy; `rustup` la instala y la selecciona automáticamente dentro del árbol de fuentes. `Cargo.toml` declara `rust-version = "1.88"` (edición 2024) como mínimo. Para coincidir exactamente con una versión publicada, use el compilador registrado en el `environment.json` de esa versión → `tool.rustc` (p. ej. `rustc 1.97.0 (2d8144b78 2026-07-07)`). |
| Enlazador de Windows | Visual Studio 2022 Build Tools, carga de trabajo *Desktop development with C++* (MSVC + Windows SDK); destino `x86_64-pc-windows-msvc`. El CRT estático se define en `.cargo/config.toml`. |
| Linux | No hacen falta paquetes del sistema para compilar la CLI. |
| Opcional | Python 3.12 con `blake3 jsonschema pyhanko` para los verificadores independientes y las pruebas de confianza (`RV_TEST_PYTHON=python`). |

### Compilación

```powershell
git clone https://github.com/Panacota96/rv-avauth.git
cd rv-avauth
git checkout v0.1.0                       # la etiqueta de la versión bajo revisión
rustc --version                           # debe imprimir la 1.97.0 fijada
cargo build --release --locked -p rv-avauth-cli -p rv-avauth-gui
.\target\release\rv-avauth.exe self-test
.\examples\sample\run.ps1 -Bin .\target\release\rv-avauth.exe
cargo test --workspace --locked            # pruebas unitarias + de integración (las pruebas de confianza se omiten sin pyhanko)
```

```bash
# Linux
cargo build --release --locked -p rv-avauth-cli
target/release/rv-avauth self-test && examples/sample/run.sh target/release/rv-avauth
python3 tests/verify_chain.py examples/sample/out/logs/$(ls examples/sample/out/logs | tail -n 1)
# entre perfiles: una carpeta de caso escrita por el perfil Python debe verificarse con esta compilación
python3 tests/golden/unpack.py tests/golden/case-by-python.zip.b64 /tmp/golden
target/release/rv-avauth verify-case /tmp/golden/CASE-GOLDEN
```

`--locked` se niega a compilar si `Cargo.lock` tuviera que cambiar, así que el conjunto de dependencias es igual al
listado en `environment.json` → `dependencies` y en `sbom.cdx.json`. La versión del producto viene de `version.txt`;
las versiones de las crates en `Cargo.toml` no cambian, así que una versión nunca modifica el archivo de bloqueo.

### Reproducir los hashes de una versión

Sea preciso sobre lo que puede y no puede coincidir bit a bit en esta versión (brecha G22):

| Artefacto | ¿Idéntico bit a bit a la versión publicada? | Cómo verificarlo |
| --- | --- | --- |
| Archivos de `docs/`, `examples/` | Sí (desde git; finales de línea LF salvo `*.ps1`, `*.iss`) | `git ls-files` + `Get-FileHash` frente al zip extraído |
| `rv-avauth.exe`, `rv-avauth-gui.exe` | **No garantizado**: las rutas no se reasignan y la cabecera PE lleva datos del momento del enlace. El compilador es el fijado en `rust-toolchain.toml` (ambos flujos ejecutan `rustup toolchain install`, que lee ese archivo; confírmelo con `environment.json` → `tool.rustc` de una ejecución de la versión) | La atestación de procedencia (paso 3) vincula el binario publicado al flujo de trabajo y al commit; luego compare el comportamiento (abajo) |
| zip, instalador | No (marcas de tiempo del archivo comprimido) | Atestación (paso 3) |

**Equivalencia funcional**: ejecute la muestra con el binario publicado y con su compilación, y compare los hashes y
los hallazgos de cada elemento:

```bash
python - "<release-out>/reports/<RUN-ID>" "<your-out>/reports/<RUN-ID>" <<'EOF'
import glob, json, sys
def load(run):
    out = {}
    for p in sorted(glob.glob(f"{run}/items/*/technical.json")):
        t = json.load(open(p, encoding="utf-8"))
        out[t["item"]["file_name"]] = (t["hashes"], t["item"]["detected_type"],
                                       [(f["code"], f["severity"], f["params"]) for f in t["findings"]])
    return out
a, b = load(sys.argv[1]), load(sys.argv[2])
print("identical findings and digests" if a == b else "DIFFERENT: " + ", ".join(k for k in a if a.get(k) != b.get(k)))
EOF
```

El mismo script compara esta compilación con el perfil Python de la herramienta (medido idéntico sobre la muestra).

## 9. Dónde quedan las cosas

| Qué | Ubicación |
| --- | --- |
| Programa (instalador) | `%LOCALAPPDATA%\Programs\Rakvor\RV AvAuth\` (`rv-avauth.exe`, `rv-avauth-gui.exe`, `docs\`, `examples\sample\evidence\`, `unins000.exe`) |
| Programa (portable) | la carpeta que extrajo |
| Entrada del PATH (tarea del instalador) | variable de entorno del usuario `Path` (`HKCU\Environment`) |
| Salidas de las ejecuciones | `--out` (por defecto `.\rakvor-out` **relativo a la carpeta actual**): `logs\<RUN-ID>\`, `reports\<RUN-ID>\`. Con `--case-dir`: `<CASE>\runs\rv-avauth\<RUN-ID>\`. La GUI usa su campo *Carpeta de salida* (o la carpeta del caso) |
| Carpeta del caso | donde la cree con `--case-dir` (`case.json`, `case-log.jsonl`, `evidence\`, `runs\`) |
| Ajustes de la GUI | no se guardan: cada inicio usa los valores por defecto; cada cambio hecho antes de una ejecución se registra en el log de auditoría de esa ejecución (`ui_*`) |
| Certificado de firma | donde usted lo guarde; solo se registran su ruta, su sujeto y su huella SHA-256, nunca la contraseña |
| Datos locales, cachés, archivos temporales | ninguno |

## 10. Desinstalar

- **Instalador:** *Configuración → Aplicaciones → Aplicaciones instaladas → RV AvAuth → Desinstalar*, o ejecute
  `"%LOCALAPPDATA%\Programs\Rakvor\RV AvAuth\unins000.exe"`. Quita los archivos instalados y los accesos directos.
  **La entrada del PATH del usuario no se quita** en esta versión; quítela con:

  ```powershell
  $dir = "$env:LOCALAPPDATA\Programs\Rakvor\RV AvAuth"
  $p = [Environment]::GetEnvironmentVariable("Path", "User").Split(";") | Where-Object { $_ -and $_ -ne $dir }
  [Environment]::SetEnvironmentVariable("Path", ($p -join ";"), "User")
  ```

- **Portable:** borre la carpeta.
- **Se conservan a propósito** (en ambos casos): las salidas de las ejecuciones y las carpetas de caso (material del
  caso). Conserve el zip de la versión y `SHA256SUMS` de cada versión usada en un caso, para poder volver a ejecutarlo.

## 11. Problemas de instalación

| Síntoma | Causa y solución |
| --- | --- |
| SmartScreen "Windows protegió su PC" (editor desconocido) | SmartScreen juzga un archivo por la **reputación** de un certificado de confianza pública; la raíz interna de Rakvor no lo es, así que la advertencia aparece incluso cuando la firma es `Valid` (y siempre cuando es `NotSigned`). Solo después de pasar los pasos 2–4: *Más información → Ejecutar de todas formas*, o quite antes la marca de archivo descargado con `Unblock-File .\<archivo>` (hágalo sobre el zip **antes** de extraerlo). Solo desaparece del todo con un certificado público (ver `docs/release-process.md` §5). |
| `rv-avauth` no se reconoce | No se eligió la tarea del PATH, o la terminal se abrió antes de instalar: abra una terminal nueva o use la ruta completa. |
| `self-test` imprime `FAIL` | No use esta compilación para evidencia; vuelva a descargar y repita los pasos 2–4. |
| El resumen de la muestra difiere del paso 6 | Versión equivocada o archivos de la muestra modificados; compare `environment.json` con las notas de la versión y los hashes de la muestra con `expected_hashes.csv`. |
| Ventana de la GUI en blanco o muy lenta en una máquina virtual | Sin controlador de GPU se usa el renderizado por software; asigne más CPU a la máquina virtual. |
| La compilación desde el código fuente descarga otro compilador | Es lo esperado: rustup instala la 1.97.0 fijada en `rust-toolchain.toml`. Sin red, instálela antes (`rustup toolchain install 1.97.0 --profile minimal`). |

## Verificación de versiones

¿Hay una versión más reciente publicada? La herramienta puede decírselo; nunca se actualiza sola.

| | |
| --- | --- |
| Cuándo | La aplicación de escritorio verifica una vez al arrancar, en segundo plano (solo aparece un aviso con la página de la versión cuando hay una más reciente). La CLI solo verifica con `rv-avauth update-check` (`--json` para scripts; salida 0 = última, 3 = versión más reciente, 1 = no se pudo verificar). Ningún otro comando contacta la red para esto. RV Hub verifica cada herramienta que lista. |
| Qué se envía | Un HTTPS GET de `https://github.com/Panacota96/rv-avauth/releases/latest` (se lee la redirección, no se sigue) con `User-Agent: rv-avauth/<version>` y ninguna otra cabecera, cookie ni parámetro: nada sobre el caso, la evidencia, el perito ni el equipo. |
| Qué hace | Nombra la versión más reciente y su página. Nunca descarga ni instala nada: descargue la versión y verifíquela (`SHA256SUMS`, cadena Authenticode hasta la raíz de Rakvor) como en [Verificar la descarga](#2-verificar-la-descarga) antes de usarla. |
| Auditoría | La verificación no forma parte de una ejecución y no se escribe en ningún log de auditoría; una verificación fallida o lenta (sin red, límite de 5 s) nunca bloquea la herramienta. |
| Desactivarla | `RV_NO_UPDATE_CHECK=1` (cualquier valor salvo vacío o `0`), o el archivo `update-check-off` en `%APPDATA%\Rakvor` (lo escribe el ajuste de RV Hub): desactivada para toda herramienta Rakvor en este equipo. |
| Código | [src/core/src/update.rs](../src/core/src/update.rs) (compartido, idéntico byte a byte, en toda herramienta Rakvor) |
