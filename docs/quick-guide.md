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
| **Trusted timestamp**: **Request it (sends only a hash to the server below)** (tick box) and **TSA address** | On by default. Asks the RFC 3161 authority at that address to timestamp the audit log. | `ui_timestamp_changed` |
| **Browse…** next to **Signing certificate (.p12/.pfx)** | Chooses your certificate. Every PDF is then signed with it. Type the **Certificate password** in the field below it. The password is kept in memory only and is never logged. | `ui_signing_certificate_changed` (the path only) |
| **Browse…** next to **Reference file** (section *5. Media analysis*) | A file known to come from the claimed device or app (same model, app version and settings); every media item is compared with it. | `ui_reference_changed` |
| **Time limit per file** | 60, 120 (default), 600 or 1800 s for the isolated worker process. | `ui_worker_timeout_changed` |
| **Start review** | Starts the run with the settings shown. | `ui_start_clicked`, then the whole run (see [Where the outputs go](#where-the-outputs-go)) |
| **Cancel** | Stops after the current file and writes partial reports. | `item_cancelled`, `run_cancelled` |
| **Open report** | Opens the statistics report (`statistics.<LANG>.html`) of the finished run. | Nothing |
| **Open log folder** | Opens the run's log folder. | Nothing |

The **Interface language** selector (top right) is recorded as `ui_interface_language_changed`. When RV Hub opens the
app on a case folder, the log starts with `ui_case_dir_from_launcher`.

## In-app help

**How to use** opens the help. Select **Close** or press Escape to return to the form. Select **Open the guide** to open the installed quick guide.

<!-- help:begin (generated from i18n help data: do not edit by hand) -->

### RV AvAuth

Looks for signals that an audio or video recording (MP4/MOV/M4A/3GP, WAV, Ogg/Opus, MP3) was edited, re-encoded or re-wrapped after it was recorded. Each file is hashed, then each media file's container is examined read-only in an isolated worker process, optionally compared with a reference file. No ENF, content or speaker analysis is done. In a case folder, each file is also compared with the case registry, which this app only reads.

1. Add files or folders using the Windows pickers, by typing a path and pressing Enter or Add path, or by dropping files onto the window.
2. To work in a case, fill in Case folder. Enter a Case ID to create a case. In an existing case, leaving the input list empty analyses the registered paths.
3. Select one or two hash algorithms, then check Report language, Output folder, Examiner and Case ID.
4. Choose the Custody form and the Trusted timestamp settings. To request PDF signing, select a PKCS#12 file and provide its password if it has one.
5. Optionally choose a reference file from the claimed device or app, and the time limit per file.
6. Click Start review. Follow the progress, then read Results per file, the statistics report and the warnings. Cancel requests a stop and the app writes partial reports if it completes the output stage.

| Field (as shown) | What it means | Required? | What to enter | Invalid when |
| --- | --- | --- | --- | --- |
| **Interface language** | Changes window labels and help independently of the report language. | Optional (default: English) | Choose English, Español or Français. | - |
| **1. Evidence** | Files and folders to analyse. A case run with an empty list uses the paths already in the registry. | Required | Add files or folders to the list, or supply a case folder. | Without a case folder, an empty list disables Start review. An empty case registry still needs at least one input. An inaccessible or unsupported path fails when the app collects the inputs. |
| **Add files…** | Adds selected files to the evidence list. | Button | On Windows, choose one or more files in the picker. | - |
| **Add folder…** | Adds a selected folder to the evidence list. | Button | On Windows, choose a folder in the picker. | - |
| **…or type / paste a path and press Enter** | Takes a typed or pasted file or folder path. | Optional (default: Empty) | Enter one path, then press Enter or click Add path. | - |
| **Add path** | Adds the path in the text box to the evidence list. | Button | Click after entering a path. Blank input has no effect. | - |
| **x** | Removes one entry from the list without deleting the file or folder. | Button | Click x next to the entry. | - |
| **Include subfolders** | Includes nested folders when collecting files from an input folder. | Optional (default: Ticked) | Tick to include subfolders. Clear to collect only files directly in the folder. | - |
| **Case folder** | Uses a case folder for the run and locks the output location. Each file is compared with the case registry. RV Hub can prefill it. | Optional (default: Empty) | Type a folder path and leave the field to apply it, or use Browse on Windows. A new case also needs a Case ID. | A new case needs a Case ID. An existing case with an invalid log, registry, or conflicting Case ID is rejected. |
| **Browse…** | Opens the picker for the case folder. | Button | On Windows, select a folder. | - |
| **2. Hash algorithms (choose 1 or 2)** | Sets the hashes to compute per file. A case run may add or substitute an algorithm to compare with registered hashes. | Required | Select one or two. sha256 is selected initially. | The last selected box cannot be cleared. With two selected, the other boxes are disabled. |
| **md5** | Computes the md5 hash for each file. | Optional (default: Unticked) | Tick or clear within the one- or two-algorithm limit. | - |
| **sha1** | Computes the sha1 hash for each file. | Optional (default: Unticked) | Tick or clear within the one- or two-algorithm limit. | - |
| **sha256** | Computes the sha256 hash for each file. | Optional (default: Ticked) | Tick or clear within the one- or two-algorithm limit. | - |
| **sha512** | Computes the sha512 hash for each file. | Optional (default: Unticked) | Tick or clear within the one- or two-algorithm limit. | - |
| **sha3-256** | Computes the sha3-256 hash for each file. | Optional (default: Unticked) | Tick or clear within the one- or two-algorithm limit. | - |
| **blake3** | Computes the blake3 hash for each file. | Optional (default: Unticked) | Tick or clear within the one- or two-algorithm limit. | - |
| **Report language** | Selects the languages of the statistics, technical reviews and summaries. The custody form follows the jurisdiction. | Optional (default: The interface language) | Choose English, Español, Français or All three (EN + ES + FR). | - |
| **Output folder** | Sets where the run writes its logs and reports. With a case folder, the app fills and locks this field. | Required | Without a case, enter or browse to a writable folder. The initial value is rakvor-out. | Without a case, an empty path disables Start review. A folder inside an evidence folder is refused before anything is written. An unwritable path fails during the run. |
| **Browse…** | Opens the picker for the output folder of a standalone run. | Button | On Windows, select a folder. The button is hidden when a case folder is set. | - |
| **Examiner** | Names the examiner in the audit log and reports. | Optional (default: Operating-system user) | Enter a name. Clearing it restores the operating-system user for the run. | - |
| **Case ID** | Adds the case reference to the reports. For a new case it is saved in case.json. | Optional (default: Empty (needed only to create a case)) | Enter an ID when creating a case. An existing case supplies its stored ID and rejects a different one. | A new case is refused without an ID. An existing case is refused if the supplied ID differs from the saved one. |
| **Custody form** | Selects the custody form. Colombia produces Spanish and English. France produces French and English. An existing case uses its saved jurisdiction. | Optional (default: Colombia (Fiscalía)) | Choose Colombia (Fiscalía) or France (scellé). | - |
| **Trusted timestamp** | Contacts the server at the TSA address and requests an RFC 3161 timestamp for the audit chain head (only a hash is sent), after the per-item reports, before the statistics report. | Optional (default: Ticked) | Tick to request a timestamp. Clear to skip the request. | - |
| **TSA address** | Sets the address for the timestamp request. A failed request leaves the timestamp pending and the run can continue. | Optional (default: http://timestamp.digicert.com) | Enter the HTTP or HTTPS address of a timestamping authority. While timestamping is ticked, an empty address disables Start review; an unsupported scheme leaves the timestamp pending. The field is editable when timestamping is enabled. | - |
| **Signing certificate (.p12/.pfx)** | Supplies a PKCS#12 file for signing the generated PDFs. The file must contain an RSA private key. | Optional (default: Empty (unsigned PDFs)) | Enter the file path or use Browse on Windows. The app rejects a path that does not point to a file. | - |
| **Browse…** | Opens the picker for a PKCS#12 signing file. | Button | On Windows, select a .p12 or .pfx file. | - |
| **Certificate password** | Unlocks the PKCS#12 file. The password stays in memory and is never logged. | Optional (default: Empty) | Enter the file's password if it has one. The run fails if the file cannot be opened. | - |
| **Reference file** | A file known to come from the claimed device or app (same model, app version and settings). Comparison requires both files to parse successfully and have recognised containers. REFERENCE_CONSISTENT and REFERENCE_DIFFERS are signals, not proof. When the reference is checked, its path is recorded. Its SHA-256 is unavailable if hashing or reading the reference fails. | Optional (default: Empty (no comparison)) | Type the path and leave the field, or use Browse on Windows. Leave it empty for no comparison. | Start review is refused if the path does not point to a file. If the evidence cannot be parsed or its container is unknown, the reference is not checked. Otherwise, an unreadable or unsupported reference gives REFERENCE_UNREADABLE and comparison is skipped. |
| **Browse…** | Opens the picker for the reference file. | Button | On Windows, select an mp4, m4a, m4v, mov, 3gp, wav, ogg, opus or mp3 file. | - |
| **Time limit per file** | Sets how long the isolated worker process may spend on one media file. A worker that reaches the limit is stopped, the file gets the finding PARSER_FAILED (high) and the run continues with the next file. | Optional (default: 120 s) | Choose 60 s, 120 s, 600 s or 1800 s. Raise it for long recordings or slow storage. | - |
| **Start review** | Starts the analysis. The evidence and run settings are locked while it runs. | Button | Click once there is a case folder or both an evidence entry and a nonblank output folder. Further validation takes place after clicking. | - |
| **Cancel** | Requests a stop before the next file, or between chunks while a file is being hashed. A media analysis already started finishes first. If the output stage succeeds, the app writes partial reports from the available results. | Button | Click while the run is in progress. | - |
| **Evidence IDs** | Shows, for each file linked to the case, its evidence ID and the result of the comparison with the registry: verified, mismatch or not in the case registry. | Optional (default: Expanded) | Click the heading to expand or collapse it when case results are available. | - |
| **Results per file** | Lists each analysed file: number, name, status and up to four finding codes, then the count of further codes. The status follows the most severe finding: high gives Problem found, medium or low gives Needs attention, info or none gives No issues found. A status is a signal, not a verdict. | Optional (default: Expanded) | Click the heading to expand or collapse it when results are available. | - |
| **Open report** | Opens the HTML statistics report in the selected report language (English when All three is selected). | Button | Click when a completed or cancelled run shows its results. | - |
| **Open log folder** | Opens the run's log folder. | Button | Click when a completed or cancelled run shows its results. | - |
| **Warnings** | Lists warnings from the run, including a failed timestamp request. | Optional (default: Expanded) | Click the heading to collapse or expand the list when warnings are present. | - |

What it writes and shows:

- Without a case, &lt;OUT&gt;/logs/&lt;RUN-ID&gt;/ holds audit.jsonl, audit.log, hashes.csv and environment.json. &lt;OUT&gt;/reports/&lt;RUN-ID&gt;/ holds statistics.json and statistics.&lt;LANG&gt;.html and statistics.&lt;LANG&gt;.pdf. Each processed item has an items/&lt;INDEX&gt;-&lt;FILENAME&gt;/ subfolder with technical.json, summary.json, custody.json and the corresponding .&lt;LANG&gt;.html and .&lt;LANG&gt;.pdf files. Statistics, technical reviews and summaries use the selected report languages. Custody forms use the jurisdiction's languages.
- For a media file whose container is recognised, the item subfolder also holds structure.json and metadata.json, plus reference-comparison.json when at least one reference is parsed and its container recognised. The hash-chained audit.jsonl records digests for environment.json, hashes.csv, item reports, statistics reports and successfully hashed media JSON outputs. The human-readable copy audit.log is not verified.
- With a case, those files go into logs/ and reports/ under &lt;CASE&gt;/runs/rv-avauth/&lt;RUN-ID&gt;/. The run appends run_started and run_finished to case-log.jsonl. Creating a case writes case.json. The registry evidence/registry.json is only read.
- If the RFC 3161 timestamp succeeds, timestamp-&lt;SEQ&gt;.tsr and timestamp-&lt;SEQ&gt;.json are written in the log folder. The sequence number is padded to at least five digits. If the request fails, the app records the timestamp as pending and shows a warning.
- The window shows progress, timing, file and error counts, findings by severity, the results per file, case evidence IDs when available, and warnings. Help actions join the GUI actions queued for the next run's audit preamble.

The app reads evidence files without modifying them. Findings are signals, not verdicts: they describe what the container, the bytes read and the hashes compared show. A file without findings is not proven authentic, and a finding does not prove editing. When audit verification succeeds, it found no edited, deleted or reordered entry. Detecting truncation or a full rewrite requires an outside anchor.
<!-- help:end -->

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
| `--out` (`-o`) | Output folder (default `rakvor-out`); with `--case-dir` the run goes inside the case. A folder inside an evidence folder is refused before anything is written. |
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
       final case-log entry: #4 9f2c…
       note: a case whose logs were all rewritten, or cut at the end with their run folders, cannot be told from an original: compare the final hash with a copy kept elsewhere
   ```

**What it writes:** nothing. It only reads.

**How to read the result:** `OK` (exit code 0) means that the case log, the registry, every run's audit log (of every
Rakvor tool) and every recorded output are intact, and (with `--rehash`) that every reachable item still matches the
registry. Warnings (a run still in progress, an item not reachable) are printed but do not fail the check. `BROKEN`
(exit code 3) lists each failed check. Exit code 1 means that the folder is not a case folder (no `case.json`).

A run folder that the case log does not announce, or a finished run whose end is missing there, is a problem too.
Items registered on a network path are named, not opened, unless you add `--allow-network-paths`: whoever made the
case wrote that path. Add `--tsa-ca <CA bundle>` to check who issued the timestamps too; without it, that is a
warning.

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
broken; no timestamp is added to a log whose chain is broken. A timestamp obtained later proves when the log existed then, not when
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
