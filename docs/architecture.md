# Architecture

One engine, two front-ends. The engine (`src/core`) does all the work and never prints; the CLI and
the GUI only turn user input into a `RunConfig` and render the `Event`s the engine emits. This is why
both interfaces always produce identical logs and reports.

```mermaid
flowchart TB
    subgraph Front-ends
        CLI["rv-avauth (src/cli)<br/>clap · indicatif"]
        GUI["rv-avauth-gui (src/gui)<br/>egui · wgpu"]
    end
    subgraph Core["rv_avauth_core (src/core)"]
        RUN["run.rs<br/>pipeline"]
        IN["input.rs"]
        H["hash.rs"]
        AN["analyzer.rs<br/>routing"]
        MS["mediascan.rs<br/>media analysis"]
        WK["worker.rs<br/>child process"]
        AU["audit.rs"]
        CA["case.rs<br/>case folder"]
        REP["report/<br/>JSON · HTML · PDF"]
        I18N["i18n.rs"]
    end
    CLI -- RunConfig --> RUN
    GUI -- "RunConfig (+ UI actions)" --> RUN
    RUN -- "Event stream" --> CLI
    RUN -- "Event stream (mpsc)" --> GUI
    RUN --> IN & H & AN & AU & REP & CA
    AN --> WK --> MS
    MS --> MED[["rv_avauth_media (src/media)<br/>bmff · riff · ogg · mp3<br/>encoders · signals · reference"]]
    CA --> AU
    REP --> I18N
```

## Developer walkthrough

[Core API](../src/core/src/lib.rs) · [Reading run records](theory.md#how-to-interpret-a-run-record)

**What does a device label establish?**

The container carries a claim about a device. A parser can recover that claim even when someone has edited the tag.

Read [B4 Media container parsing and signals](theory.md#b4-media-container-parsing-and-signals) and inspect [mediascan.rs](../src/core/src/mediascan.rs).
Before running the test, predict which result the caller should surface and which conclusion would
require more evidence. From the repository root, after [setting up the build](development.md), run

```sh
cargo test --locked -p rv-avauth-core --lib a_wave_file_is_parsed_rehashed_and_its_outputs_listed
```

Expect one matching test to pass. A run with zero matching tests leaves this example unchecked.

The WAVE fixture yields RIFF/WAVE, structure and metadata outputs, and `DEVICE_CLAIM`. A successful parse cannot establish which device recorded the sound.

## Modules

| Module | Responsibility | Replace when building a new tool? |
| --- | --- | --- |
| `input.rs` | Files, folders, list files → sorted, de-duplicated, absolute paths. Symlinks not followed. | No |
| `hash.rs` | One read loop (1 MiB chunks) feeding 1–2 digests; known-answer self-test. | No |
| `analyzer.rs` | Frozen domain API: `Analysis`, `DomainOptions` (references, worker limits, isolation), `AnalyzeCtx`, `analyze_item` (media candidates → worker, others → the forge's signature inventory), `audit_summary`. | Domain |
| `mediascan.rs` | One media item: second-read re-hash, bounded parse, signals, reference comparison, `structure.json` / `metadata.json` / `reference-comparison.json`, report summary (`details.media`). | Domain |
| `worker.rs` | `<exe> worker …` child per media item: Job Object / `RLIMIT_AS`, timeout, go line, JSON reply, crash → `PARSER_FAILED`, partial outputs kept and audited. | Shared pattern (rv-imgauth, rv-pdfauth) |
| `src/media` (`rv-avauth-media`) | `#![forbid(unsafe_code)]` parsers over a bounded `Source`: ISO BMFF, RIFF/WAVE, Ogg, MP3/ID3; `encoders.rs` classification, `signals.rs` findings, `reference.rs` fingerprint. No dependency on the core. | Domain |
| `audit.rs` | Append-only hash-chained `audit.jsonl` + `audit.log`; `verify`. | No |
| `case.rs` | Shared case folder: `case.json`, hash-chained `case-log.jsonl` under a lock, evidence registry, `verify_case`. Role = `CASE_ROLE` (intake here, analysis in scaffolded tools). See [case-folder.md](case-folder.md). | No (flip `CASE_ROLE`) |
| `report/` | View models → minijinja HTML, built-in PDF writer, schema-versioned JSON. | Adapt wording/fields |
| `events.rs` | Typed events; ETA computation. | No |
| `env.rs` | `environment.json` (versions, OS, host, user, command line). | No |
| `run.rs` | Orchestration, cancellation, duplicates, `hashes.csv`. | Small changes |

## One run, step by step

```mermaid
sequenceDiagram
    autonumber
    participant UI as CLI / GUI
    participant R as run.rs
    participant A as audit.jsonl
    participant FS as Evidence (read-only)
    participant O as reports/
    UI->>R: run(config, sink, cancel)
    R->>A: run_started, UI actions, environment_recorded
    R->>R: collect inputs
    R->>A: inputs_resolved
    R-->>UI: RunStarted{total_items,total_bytes}
    loop each item
        R->>A: item_started
        R->>FS: open read-only, read 1 MiB chunks
        R-->>UI: Progress{elapsed_ms, eta_ms} (≤ every 150 ms)
        R->>A: item_hashed{digests, mtime_unchanged}
        R->>A: item_analyzed{findings, status}
        R-->>UI: ItemFinished
    end
    R->>A: duplicate_group(s), hash_register_written
    R->>O: per-item technical + summary (JSON/HTML/PDF)
    R->>A: item_reports_written{file digests}
    R->>O: statistics (JSON/HTML/PDF)
    R->>A: statistics_report_written, run_finished
    R-->>UI: RunFinished
```

## Run states (as the GUI sees them)

```mermaid
stateDiagram-v2
    [*] --> Idle
    Idle --> Running: Start (inputs ≥ 1, algorithms 1–2)
    Running --> Finished: RunFinished
    Running --> Cancelled: Cancel → partial reports
    Running --> Failed: error (e.g. output not writable)
    Finished --> Running: Start again (new run ID)
    Cancelled --> Running
    Failed --> Running
```

## Concurrency and cancellation

- The GUI runs the engine on a worker thread and receives events through a channel, so the window stays
  responsive; the elapsed-time label is refreshed every 200 ms from the window clock.
- Cancellation is an `AtomicBool` checked after every 1 MiB chunk: large images stop within milliseconds.
  The engine still writes `hashes.csv`, partial reports and `run_cancelled` to the audit log.
- Files are processed sequentially on purpose: the order of audit entries equals the order of work, which is
  easier to explain in court. Hashing is I/O-bound on typical evidence drives.

## Why Rust

See [ADR 0001](adr/0001-language.md).
