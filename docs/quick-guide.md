# Quick guide

RV AvAuth looks for signals that an audio or video file (MP4/MOV/M4A/3GP, WAV, Ogg/Opus, MP3) was edited,
re-encoded or re-wrapped after it was recorded. It opens every file read-only, hashes it, examines its container in
an isolated worker process (structure, encoder traces, times, durations, optionally a comparison with a reference
file), and writes a technical review, a customer summary and a custody form per file, a statistics report and a
hash-chained audit log. It reports **signals, not verdicts**: each finding says what it shows and what it does not
prove. A file without findings is not proven authentic, and a finding does not prove editing; no ENF, content or
speaker analysis is done. This page covers the six common tasks. The full guide is [usage.md](usage.md), and every
option is in [usage-cli.md](usage-cli.md).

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

## Two ways to use it

| Mode | Program | When to use it |
| --- | --- | --- |
| Desktop app (GUI) | `rv-avauth-gui.exe` (Start menu: *RV AvAuth*) | Windows 10/11. You add the files or a case folder, choose the settings, press **Start review**, then **Open report**. |
| Command line (CLI) | `rv-avauth.exe` | Scripts, batches and the verification commands (`verify-log`, `verify-case`, `timestamp`). |

Both use the same engine. With the same files and settings they give the same hashes and the same findings.

## Desktop app: what each button does

Nothing is written to disk until you press **Start review**. Each change you make before that is kept in memory,
then written to the run's audit log as a `ui_*` entry when the run starts.

| Button or box | What it does | What it writes |
| --- | --- | --- |
| **Add files…** and **Add folder…** (section *1. Evidence*, or drag files onto the window) | Add recordings or whole folders to the list. | `ui_input_added` |
| **Add path** (or Enter in the path field) | Adds a typed or pasted path. | `ui_input_added` |
| **x** (next to an entry) | Removes that entry from the list. | `ui_input_removed` |
| **Include subfolders** | On by default: folders are read with their subfolders. | `ui_recursive_changed` |
| **Browse…** next to **Case folder** | Chooses a shared case folder (registry written by rv-hashinv). Every item is then verified against the registry; with no file added, every registered item is examined. The output folder becomes `<case>/runs/rv-avauth/<RUN-ID>`. | `ui_case_dir_changed` |
| Hash algorithm tick boxes (section *2. Hash algorithms (choose 1 or 2)*) | One or two of md5, sha1, sha256, sha512, sha3-256, blake3 (default sha256). | `ui_hash_selection_changed` |
| **Report language**, **Browse…** next to **Output folder**, **Examiner**, **Case ID** (section *3. Reports*) | English, Español, Français or all three; where the run is written (default `rakvor-out`); the examiner's name (default: your Windows user); an optional case id. | `ui_language_changed`; the output folder in `environment.json`, the examiner in every audit entry, the case id in the reports |
| **Custody form** (section *4. Trust*) | Colombia or France (plus English). | `ui_jurisdiction_changed` |
| **Trusted timestamp** (tick box and address) | On by default. Asks the RFC 3161 authority at that address to timestamp the audit log. | `ui_timestamp_changed` |
| **Browse…** next to **Signing certificate (.p12/.pfx)** | Chooses your certificate. Every PDF is then signed with it. Type the **Certificate password** in the field below it. The password is kept in memory only and is never logged. | `ui_signing_certificate_changed` (the path only) |
| **Browse…** next to **Reference file** (section *5. Media analysis*) | A file known to come from the claimed device or app (same model, app version and settings); every media item is compared with it. | `ui_reference_changed` |
| **Time limit per file** | 60, 120 (default), 600 or 1800 s for the isolated worker process. | `ui_worker_timeout_changed` |
| **Start review** | Starts the run with the settings shown. | `ui_start_clicked`, then the whole run (see [Where the outputs go](#where-the-outputs-go)) |
| **Cancel** | Stops after the current file and writes partial reports. | `item_cancelled`, `run_cancelled` |
| **Open report** | Opens the statistics report (`statistics.<LANG>.html`) of the finished run. | Nothing |
| **Open log folder** | Opens the run's log folder. | Nothing |

The **Interface language** selector (top right) is recorded as `ui_interface_language_changed`. When RV Hub opens the
app on a case folder, the log starts with `ui_case_dir_from_launcher`.

## Task 1: Analyse recordings

1. Check the build once on this PC: `rv-avauth self-test` must print `PASS` for every algorithm (exit code 0).
2. Work on a verified copy of the evidence (write-blocked image or export), never on the original medium.
3. Run the analysis. Leave out `--no-timestamp` when the PC can reach the TSA: the run then also obtains the
   timestamp (`timestamp: ok …`).

   ```powershell
   rv-avauth analyze -i evidence --hash sha256,md5 --lang es --actor "Ana Ruiz" --no-timestamp
   ```

4. Read the summary. On a copy of the sample (`examples\sample\evidence`, 22 synthetic recordings) in `evidence`,
   offline (`--no-timestamp`), the command above prints:

   ```text
   DONE  run 20261201T053327Z-8b471c
     items: 22  bytes: 122355  errors: 0  elapsed: 3.6 s
     findings: high 0, medium 21, low 11, info 33
     timestamp: off
     report: rakvor-out\reports\20261201T053327Z-8b471c\statistics.es.html
     logs:   rakvor-out\logs\20261201T053327Z-8b471c
   ```

5. Open the `report:` file, then for each item `technical.<LANG>.html` (for the examiner) or `summary.<LANG>.html`
   (for the client), in `rakvor-out\reports\<RUN-ID>\items\<NNNNN>-<name>\`.

**What it writes:** under `--out` (default `rakvor-out` in the current folder): `logs\<RUN-ID>\` (audit log,
`hashes.csv`, `environment.json`) and `reports\<RUN-ID>\` (statistics report; per item a technical review, a
summary, a custody form, `structure.json` and `metadata.json`). The evidence is only read.

**How to read the result:** exit code 0 means that no high-severity finding was raised; the sample's medium and low
findings (editing traces, truncation, splices, times) are signals to check, not proof. Exit code 3 means at least one
high finding: a file whose analysis could not complete (`PARSER_FAILED`), evidence that changed during the run or
differs from the case registry. Each finding states what it shows and what it does not prove;
[usage.md](usage.md#5-from-a-finding-to-the-next-check) says what to check next.

Analyse options:

| Option | What it sets |
| --- | --- |
| `--input` (`-i`) | A file or folder (repeat for several). |
| `--input-list` | A text file with one path per line. |
| `--recursive` (`-r`) | Also read the subfolders. |
| `--hash` (`-H`) | One or two of md5, sha1, sha256, sha512, sha3-256, blake3 (default sha256). |
| `--out` (`-o`) | Output folder (default `rakvor-out`); with `--case-dir` the run goes inside the case. |
| `--lang` (`-l`) | Report language(s): en, es, fr (comma-separated) or all. |
| `--actor` (`-a`) | Examiner name in the audit log and the reports. |
| `--case` (`-c`) | Case id printed in the reports (and checked against `case.json` with `--case-dir`). |
| `--progress` (`-p`) | bar, jsonl (one JSON event per line) or none. |
| `--jurisdiction` (`-j`) | Custody form: co (Colombia) or fr (France). |
| `--tsa-url` | RFC 3161 authority (default `http://timestamp.digicert.com`). |
| `--no-timestamp` | No timestamp request (offline labs). |
| `--sign-cert` | Your `.p12`/`.pfx` certificate: every PDF is signed with it. |
| `--sign-pass-env` | The environment variable that holds its password (default `RV_SIGN_PASSWORD`). |
| `--case-dir`, `--evidence` | Work in a case folder (Task 2). |
| `--reference`, `--worker-timeout`, `--worker-memory` | Compare with a reference file; limits of the worker process (Task 3). |

## Task 2: Analyse the evidence of a case folder

1. Register the evidence first with rv-hashinv (the intake tool): it creates the case folder and gives each file an
   evidence id (E0001, E0002, …). RV AvAuth never writes the registry.
2. Analyse every registered item, or only some with `--evidence`:

   ```powershell
   rv-avauth analyze --case-dir case --lang es --no-timestamp
   ```

3. Read the last line of the summary. After `rv-hashinv scan --case-dir case --case CASE-2026-014 -i evidence -r`
   on the same copy:

   ```text
   DONE  run 20261201T053339Z-b4e220
     items: 22  bytes: 122355  errors: 0  elapsed: 2.6 s
     findings: high 0, medium 21, low 11, info 33
     timestamp: off
     report: case\runs\rv-avauth\20261201T053339Z-b4e220\reports\statistics.es.html
     logs:   case\runs\rv-avauth\20261201T053339Z-b4e220\logs
     case:   CASE-2026-014 (analysis) registered 0 (new 0), verified 22, mismatched 0, not in registry 0
   ```

4. Later, to analyse some registered items again, give their ids (here E0003 `camera-edited.mov` and E0004
   `camera-original.mov`): `rv-avauth analyze --case-dir case --evidence E0003,E0004 --no-timestamp` prints
   `items: 2` and `verified 2`.

**What it writes:** the run goes inside the case folder, under `case\runs\rv-avauth\<RUN-ID>\` (logs and reports),
and its `run_started` and `run_finished` entries are appended to `case-log.jsonl`. The registry is only read.

**How to read the result:** `verified 22` means that every file analysed is bit-identical to its registered copy. A
file whose hash differs gets the high finding `EVIDENCE_HASH_MISMATCH_WITH_CASE` (the analysis still runs); a file
not in the registry gets `EVIDENCE_NOT_IN_CASE_REGISTRY` (medium). Exit code 2 means another case's id (`--case`)
or an unknown evidence id; exit code 3 before anything is written means that the case folder fails verification.

## Task 3: Compare with a reference file

1. Obtain a reference file from the claimed device or app: same model, app version and recording settings, made by
   you or with documented provenance.
2. Analyse the questioned files with `--reference`; for long recordings on slow storage, raise the limits of the
   worker process with `--worker-timeout` (seconds) and `--worker-memory` (MiB):

   ```powershell
   rv-avauth analyze -i evidence\camera-edited.mov -i evidence\camera-original.mov --reference camera-reference.mov --worker-timeout 600 --worker-memory 2048 --no-timestamp
   ```

3. Read the summary, then the reference table in each technical review. On the sample, `camera-original.mov` gets
   `REFERENCE_CONSISTENT` (info) and `camera-edited.mov` gets `REFERENCE_DIFFERS` (medium), next to its editing,
   encoder and time findings:

   ```text
   DONE  run 20261201T053348Z-0f137b
     items: 2  bytes: 17855  errors: 0  elapsed: 0.3 s
     findings: high 0, medium 4, low 2, info 9
     timestamp: off
     report: rakvor-out\reports\20261201T053348Z-0f137b\statistics.en.html
     logs:   rakvor-out\logs\20261201T053348Z-0f137b
   ```

**What it writes:** as in Task 1, plus `reference-comparison.json` per item; the reference's SHA-256 is recorded in
every report that used it.

**How to read the result:** `REFERENCE_DIFFERS` shows that the structure (container, brands, layout, codecs,
encoder strings, tags, timescales) differs from the reference; it does not prove that the file is not from the
device: check first that the reference really matches the model, app version and settings. `REFERENCE_CONSISTENT`
does not prove authenticity. A worker that reaches its limit gives `PARSER_FAILED` (high, exit code 3) with the
reason `timeout` or `memory_limit`.

## Task 4: Verify a run's audit log

1. Point `verify-log` at the run's log folder (or at the `audit.jsonl` in it):

   ```powershell
   rv-avauth verify-log rakvor-out\logs\20261201T053327Z-8b471c
   ```

2. Read the output (the run of Task 1):

   ```text
   OK  156 entries, chain intact: rakvor-out\logs\20261201T053327Z-8b471c\audit.jsonl
       truncation not detectable without a timestamp or case record
       outputs: 287 verified of 287 recorded (md5, sha256)
   ```

3. If the run has a timestamp, add `--tsa-ca <TSA roots.pem>` to also check the TSA certificate chain against the
   TSA's own root certificates.

**What it writes:** nothing. It only reads.

**How to read the result:** `OK` (exit code 0) means that no entry was edited, deleted or re-ordered, that each
timestamp token matches, and that every report, `structure.json`, `metadata.json`, `hashes.csv` and
`environment.json` still has the digests the log recorded. The `truncation` line says what vouches for the length of
the log: without a timestamp or a case record (offline, standalone run) the end of the log cannot be proven
complete; timestamp it (Task 6) or work in a case folder. `BROKEN` (exit code 3) lists one problem per line. Exit
code 1 means that the log or the `--tsa-ca` file cannot be read. Revocation of the TSA certificate is never checked.

## Task 5: Verify a whole case

1. Run `verify-case` on the folder that holds `case.json`; add `--rehash` where the registered evidence is reachable
   (it reads every item again):

   ```powershell
   rv-avauth verify-case case --rehash
   ```

2. Read the output (after Task 2: the rv-hashinv intake run and the two rv-avauth runs):

   ```text
   OK  case CASE-2026-014: 8 case-log entries, 22 registered items, 3 runs verified: case
       outputs: 565 verified of 565 recorded by the runs' audit logs
       re-hashed 22 of 22 registered items: 22 match the registry
   ```

**What it writes:** nothing. It only reads.

**How to read the result:** `OK` (exit code 0) means that the case log, the registry, every run's audit log (of every
Rakvor tool) and every recorded output are intact, and (with `--rehash`) that every reachable item still matches the
registry. Warnings (a run still in progress, an item not reachable) are printed but do not fail the check. `BROKEN`
(exit code 3) lists each failed check. Exit code 1 means that the folder is not a case folder (no `case.json`).

## Task 6: Add the timestamp after offline work

1. Offline, run the analysis as usual, or with `--no-timestamp` (or `RV_NO_TIMESTAMP=1`) so that no request is sent.
   Without `--no-timestamp`, the summary shows `timestamp: pending`.

   ```powershell
   rv-avauth analyze -i evidence\voice-note.opus --no-timestamp
   ```

2. Once the network is back, timestamp the run's log folder:

   ```powershell
   rv-avauth timestamp rakvor-out\logs\20261201T164423Z-03db31
   ```

3. Read the result: `OK  timestamp 2026-12-01T16:44:31Z by http://timestamp.digicert.com covers entry #13`. Use
   `--tsa-url` to choose another authority, and `--actor` to name the examiner in the new audit entry.
4. Run Task 4 on the same folder. It now shows the timestamp line and `TSA signature valid`:

   ```text
   OK  14 entries, chain intact: rakvor-out\logs\20261201T164423Z-03db31\audit.jsonl
       timestamp 2026-12-01T16:44:31Z by http://timestamp.digicert.com covers entry #13: TSA signature valid (signer: CN=DigiCert SHA256 RSA4096 Timestamp Responder 2026 1,O=DigiCert\, Inc.,C=US); chain not checked (pass --tsa-ca <CA bundle> to validate it)
       truncation: entries up to #13 are anchored by the RFC 3161 timestamp (timestamp-00013.json); 1 entry after it (timestamp_obtained) cannot be proven complete
       outputs: 18 verified of 19 recorded (sha256), 1 skipped
       not re-hashed: logs/timestamp-00013.tsr (RFC 3161 token: checked by the timestamp verification)
   ```

**What it writes:** `timestamp-<SEQ>.tsr` (the RFC 3161 token) and `timestamp-<SEQ>.json` in the log folder, and
the `timestamp_obtained` entry in `audit.jsonl`.

**How to read the result:** exit code 0 means that the timestamp was obtained and logged. Exit code 1 means that the
authority could not be reached; nothing changed, so try again later. Exit code 3 means that the log is missing or
broken; no timestamp is added to a broken log. A timestamp obtained later proves when the log existed then, not when
the recordings were made. It is eIDAS-qualified only if the TSA address is that of a qualified trust service
provider (QTSP) on an EU trusted list; the default address (DigiCert) is not one (to be verified with counsel for
each filing).

## Other commands

| Command | What it does |
| --- | --- |
| `rv-avauth self-test` | Checks every hash algorithm against published test values. |
| `rv-avauth update-check` | Tells you whether a newer release is published. It only notifies: nothing is downloaded. `RV_NO_UPDATE_CHECK=1` turns it off. |
| `rv-avauth describe --json` | Prints the tool's description for RV Hub. It reads and writes nothing. |

## Exit codes

| Code | Meaning | Returned by |
| --- | --- | --- |
| 0 | `analyze`: no high-severity finding; verification commands: everything checked is intact. | every command |
| 1 | Runtime error: input or reference not found, output not writable, case log locked, signing certificate unreadable or wrong password, TSA unreachable (`timestamp` only; `analyze` shows `timestamp: pending` and goes on), not a case folder (`verify-case`), a failed self-test, or an update check that could not be made. | `analyze`, `verify-log`, `verify-case`, `timestamp`, `self-test`, `update-check` |
| 2 | Usage error: unknown option, more than two algorithms, unsupported language; with `--case-dir`, a folder of another case or an unknown evidence id. | every command (unknown option); `analyze` |
| 3 | `analyze`: at least one high-severity finding, or the case folder fails verification (nothing written); a broken log, a failed case check, or (for `update-check`) a newer release. | `analyze`, `verify-log`, `verify-case`, `timestamp`, `update-check` |
| 130 | Cancelled with Ctrl+C: partial reports and the cancellation are in the audit log. | `analyze` |

## Where the outputs go

```mermaid
flowchart TB
    OUT["--out (default rakvor-out)<br/>or CASE/runs/rv-avauth/RUN-ID"] --> L["logs/<br/>audit.jsonl · audit.log · hashes.csv<br/>environment.json · timestamp-SEQ.tsr/.json"]
    OUT --> R["reports/<br/>statistics.json/.LANG.html/.LANG.pdf"]
    R --> I["items/NNNNN-name/<br/>technical · summary · custody<br/>structure.json · metadata.json · reference-comparison.json"]
    C["--case-dir CASE"] --> CJ["case-log.jsonl<br/>run_started · run_finished"]
    C -. "read only" .-> REG["evidence/registry.json"]
```

Without a case folder the run goes under `--out`: `logs\<RUN-ID>\` and `reports\<RUN-ID>\`. With `--case-dir` both go
under `<CASE>\runs\rv-avauth\<RUN-ID>\`. Keep the log folder with the reports: it is the proof of what was read and
done.
