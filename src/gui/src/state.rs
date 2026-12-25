//! Everything the window shows and every rule it enforces, without any drawing code.
//! Kept separate from `app.rs` so it can be unit-tested headless (CI has no display).

use rv_avauth_core::analyzer::{Finding, Severity};
use rv_avauth_core::{
    CASE_ROLE, Event, HashAlgo, RunConfig, TOOL_NAME, TOOL_VERSION, case, hash, i18n,
    time::human_duration,
};
use serde_json::{Value, json};
use std::path::PathBuf;

#[derive(Clone, Debug, PartialEq)]
pub enum Phase {
    Idle,
    Running,
    Finished,
    Cancelled,
    Failed(String),
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Progress {
    pub done: u64,
    pub total: u64,
    pub bytes_done: u64,
    pub bytes_total: u64,
    pub elapsed_ms: u64,
    pub eta_ms: Option<u64>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Outcome {
    pub items: u64,
    pub errors: u64,
    pub high: u64,
    pub medium: u64,
    pub low: u64,
    pub info: u64,
    pub report: PathBuf,
    pub log_dir: PathBuf,
}

/// A high- or medium-severity finding of the run on screen, with the file it is about.
#[derive(Clone, Debug, PartialEq)]
pub struct Notable {
    pub path: String,
    pub finding: Finding,
}

/// Findings listed on screen; the reports hold them all.
pub const NOTABLE_SHOWN: usize = 100;

/// One item's link to the case registry, shown in the result panel.
#[derive(Clone, Debug, PartialEq)]
pub struct EvidenceLink {
    pub index: u64,
    pub path: String,
    pub evidence_id: Option<String>,
    /// registered | already_registered | verified | mismatch | not_in_registry
    pub status: String,
}

/// One analysed item in the result panel: file name, status and finding codes (from `item_finished`).
#[derive(Clone, Debug, PartialEq)]
pub struct ItemLine {
    pub index: u64,
    pub file_name: String,
    /// ok | attention | problem
    pub status: String,
    pub findings: Vec<String>,
}

/// Worker time limits offered in the window (seconds); the CLI accepts any value 1–86400.
pub const WORKER_TIMEOUTS: [u64; 4] = [60, 120, 600, 1800];

pub const LANG_CHOICES: [(&str, &str); 4] = [
    ("en", "English"),
    ("es", "Español"),
    ("fr", "Français"),
    ("all", "All three (EN + ES + FR)"),
];

#[derive(Clone, Debug)]
pub struct GuiState {
    pub inputs: Vec<PathBuf>,
    pub path_entry: String,
    pub recursive: bool,
    pub selected: Vec<HashAlgo>,
    pub lang: String,
    pub out_dir: String,
    pub actor: String,
    pub case_id: String,
    /// The case ID the run on screen was started with.
    pub run_case_id: String,
    pub phase: Phase,
    pub progress: Progress,
    pub current_item: String,
    pub warnings: Vec<String>,
    pub outcome: Option<Outcome>,
    /// User actions recorded before the run; handed to the core as audit preamble entries.
    pub ui_actions: Vec<(String, Value)>,
    /// Interface language (en/es/fr), independent from the report language.
    pub ui_lang: String,
    pub jurisdiction: String,
    pub timestamp: bool,
    pub tsa_url: String,
    pub sign_cert: String,
    /// Kept in memory only; never logged.
    pub sign_password: String,
    /// Shared case folder; when set, the output folder is derived from it and locked.
    pub case_dir: String,
    /// Evidence ids reported by the last run (case folder only).
    pub evidence: Vec<EvidenceLink>,
    /// Domain: reference file known to come from the claimed device or app (empty = none).
    pub reference: String,
    /// Domain: seconds a worker process may spend on one file.
    pub worker_timeout_s: u64,
    /// Items of the last run, for the result panel.
    pub items: Vec<ItemLine>,
    /// Up to `NOTABLE_SHOWN` high- and medium-severity findings of the last run, the high ones first.
    pub notable: Vec<Notable>,
    /// Trusted timestamp of the last run: off | ok | pending.
    pub run_timestamp: String,
    /// The settings the run on screen was started with (`settings_key`).
    run_settings: String,
    /// The timestamp choice last written to the audit actions (the address field edits `tsa_url` directly).
    noted_timestamp: (bool, String),
    /// Until the examiner picks a report language, it follows the interface language.
    lang_chosen: bool,
    /// Report language of the run on screen: `lang` can change while it runs.
    run_lang: String,
    /// Item index → earlier evidence id, for registered paths with new content (never shortened).
    changed_content: std::collections::BTreeMap<u64, String>,
}

fn file_name(path: &str) -> String {
    std::path::Path::new(path)
        .file_name()
        .map_or_else(|| path.to_string(), |n| n.to_string_lossy().into_owned())
}

impl Default for GuiState {
    fn default() -> Self {
        GuiState {
            inputs: vec![],
            path_entry: String::new(),
            recursive: true,
            selected: vec![HashAlgo::Sha256],
            lang: "en".into(),
            out_dir: "rakvor-out".into(),
            actor: rv_avauth_core::env::os_user(),
            case_id: String::new(),
            run_case_id: String::new(),
            phase: Phase::Idle,
            progress: Progress::default(),
            current_item: String::new(),
            warnings: vec![],
            outcome: None,
            ui_actions: vec![],
            ui_lang: "en".into(),
            jurisdiction: "co".into(),
            timestamp: true,
            tsa_url: rv_avauth_core::trust::DEFAULT_TSA.into(),
            sign_cert: String::new(),
            sign_password: String::new(),
            case_dir: String::new(),
            evidence: vec![],
            reference: String::new(),
            worker_timeout_s: 120,
            items: vec![],
            notable: vec![],
            run_timestamp: "off".into(),
            run_settings: String::new(),
            noted_timestamp: (true, rv_avauth_core::trust::DEFAULT_TSA.into()),
            lang_chosen: false,
            run_lang: "en".into(),
            changed_content: Default::default(),
        }
    }
}

impl GuiState {
    /// Records a user action with the time it happened (written to the audit log when the run starts).
    fn note(&mut self, action: &str, mut details: Value) {
        if let Some(o) = details.as_object_mut() {
            o.insert("at_utc".into(), json!(rv_avauth_core::time::utc_now()));
        }
        self.ui_actions.push((action.to_string(), details));
    }

    /// Records an action of the "How to use" panel (`ui_help_*`, help.rs) like any other user action.
    pub fn note_help(&mut self, action: &str, details: Value) {
        self.note(action, details);
    }

    pub fn is_running(&self) -> bool {
        self.phase == Phase::Running
    }

    /// A checkbox is clickable if it can be unticked (more than one ticked) or ticked (fewer than two ticked).
    pub fn can_toggle(&self, a: HashAlgo) -> bool {
        if self.selected.contains(&a) {
            self.selected.len() > 1
        } else {
            self.selected.len() < HashAlgo::MAX_SELECTED
        }
    }

    pub fn toggle_algo(&mut self, a: HashAlgo) -> Result<(), String> {
        if !self.can_toggle(a) {
            return Err(if self.selected.contains(&a) {
                "At least one hash algorithm is required.".into()
            } else {
                format!(
                    "At most {} hash algorithms can be selected.",
                    HashAlgo::MAX_SELECTED
                )
            });
        }
        if let Some(i) = self.selected.iter().position(|x| *x == a) {
            self.selected.remove(i);
        } else {
            self.selected.push(a);
        }
        self.note(
            "ui_hash_selection_changed",
            json!({"algorithms": self.selected}),
        );
        Ok(())
    }

    /// Returns false only when a running review blocks input changes.
    pub fn add_input(&mut self, p: PathBuf) -> bool {
        if self.is_running() {
            return false;
        }
        if !self.inputs.contains(&p) {
            self.note("ui_input_added", json!({"path": p.display().to_string()}));
            self.inputs.push(p);
        }
        true
    }

    pub fn add_typed_path(&mut self) {
        let t = self.path_entry.trim().trim_matches('"').to_string();
        if !t.is_empty() {
            self.add_input(PathBuf::from(t));
            self.path_entry.clear();
        }
    }

    pub fn remove_input(&mut self, i: usize) {
        if i < self.inputs.len() {
            let p = self.inputs.remove(i);
            self.note("ui_input_removed", json!({"path": p.display().to_string()}));
        }
    }

    pub fn set_lang(&mut self, l: &str) {
        self.lang_chosen = true;
        if self.lang != l {
            self.lang = l.to_string();
            self.note("ui_language_changed", json!({"lang": l}));
        }
    }

    pub fn set_recursive(&mut self, r: bool) {
        if self.recursive != r {
            self.recursive = r;
            self.note("ui_recursive_changed", json!({"recursive": r}));
        }
    }

    /// GUI text in the interface language.
    pub fn tr(&self, key: &str) -> String {
        i18n::catalog(&self.ui_lang).ui(key)
    }

    pub fn set_ui_lang(&mut self, l: &str) {
        if self.ui_lang != l && ["en", "es", "fr"].contains(&l) {
            self.ui_lang = l.to_string();
            self.note("ui_interface_language_changed", json!({"ui_lang": l}));
            if !self.lang_chosen && self.lang != l {
                self.lang = l.to_string();
                self.note(
                    "ui_language_changed",
                    json!({"lang": l, "follows_interface": true}),
                );
            }
        }
    }

    pub fn set_jurisdiction(&mut self, j: &str) {
        if self.jurisdiction != j && (j == "co" || j == "fr") {
            self.jurisdiction = j.to_string();
            self.note("ui_jurisdiction_changed", json!({"jurisdiction": j}));
        }
    }

    pub fn set_timestamp(&mut self, on: bool, url: &str) {
        let url = url.trim().to_string();
        self.timestamp = on;
        self.tsa_url = url.clone();
        if self.noted_timestamp != (on, url.clone()) {
            self.noted_timestamp = (on, url.clone());
            self.note(
                "ui_timestamp_changed",
                json!({"enabled": on, "tsa_url": url}),
            );
        }
    }

    pub fn set_sign_cert(&mut self, path: &str) {
        let path = path.trim().trim_matches('"').to_string();
        if self.sign_cert != path {
            self.sign_cert = path.clone();
            self.note(
                "ui_signing_certificate_changed",
                json!({"path": if path.is_empty() { Value::Null } else { json!(path) }}),
            );
        }
    }

    /// Domain setting: the reference file (path as typed or picked; its SHA-256 is recorded by the run).
    pub fn set_reference(&mut self, path: &str) {
        let path = path.trim().trim_matches('"').to_string();
        if self.reference != path {
            self.reference = path.clone();
            self.note(
                "ui_reference_changed",
                json!({"path": if path.is_empty() { Value::Null } else { json!(path) }}),
            );
        }
    }

    /// Domain setting: worker time limit; only the values offered in the window are accepted.
    pub fn set_worker_timeout(&mut self, secs: u64) {
        if self.worker_timeout_s != secs && WORKER_TIMEOUTS.contains(&secs) {
            self.worker_timeout_s = secs;
            self.note("ui_worker_timeout_changed", json!({"seconds": secs}));
        }
    }

    /// Result-panel lines: "00003  camera-edited.mov  — Needs attention: EDITING_SOFTWARE_TRACE, …".
    pub fn item_lines(&self) -> Vec<String> {
        let c = i18n::catalog(&self.ui_lang);
        self.items
            .iter()
            .map(|it| {
                let codes: Vec<&String> = it.findings.iter().take(4).collect();
                let more = it.findings.len().saturating_sub(4);
                format!(
                    "{:05}  {}  \u{2014} {}{}{}",
                    it.index,
                    it.file_name,
                    c.label(&format!("status_{}", it.status)),
                    if codes.is_empty() {
                        String::new()
                    } else {
                        format!(
                            ": {}",
                            codes
                                .iter()
                                .map(|s| s.as_str())
                                .collect::<Vec<_>>()
                                .join(", ")
                        )
                    },
                    if more > 0 {
                        format!(" (+{})", more)
                    } else {
                        String::new()
                    }
                )
            })
            .collect()
    }

    /// Rule: with a case folder the output folder is `<case>/runs/<tool>/<RUN-ID>` and cannot be edited.
    pub fn set_case_dir(&mut self, path: &str) {
        let path = path.trim().trim_matches('"').to_string();
        if self.case_dir != path && !self.is_running() {
            self.case_dir = path.clone();
            // The previous case's run must never be shown under the new case.
            self.clear_run();
            self.note(
                "ui_case_dir_changed",
                json!({"path": if path.is_empty() { Value::Null } else { json!(path) }, "role": CASE_ROLE.name()}),
            );
        }
    }

    /// The case folder given by RV Hub (`--case-dir`): preset like a typed folder (`ui_case_dir_changed`) and
    /// recorded as `ui_case_dir_from_launcher`, so the audit log shows the folder was not chosen in the GUI.
    pub fn set_case_dir_from_launcher(&mut self, path: &std::path::Path) {
        let shown = path.display().to_string();
        self.note("ui_case_dir_from_launcher", json!({"path": shown}));
        self.set_case_dir(&shown);
    }

    /// A launch argument that was ignored (e.g. `--case-dir` without a folder), recorded in the audit log.
    pub fn note_launch_problem(&mut self, problem: &str) {
        self.note("ui_launch_argument_ignored", json!({"problem": problem}));
    }

    pub fn out_locked(&self) -> bool {
        !self.case_dir.trim().is_empty()
    }

    /// What the output-folder field shows: the derived run folder when a case folder is set.
    pub fn out_dir_display(&self) -> String {
        if self.out_locked() {
            PathBuf::from(self.case_dir.trim())
                .join("runs")
                .join(TOOL_NAME)
                .join("<RUN-ID>")
                .display()
                .to_string()
        } else {
            self.out_dir.clone()
        }
    }

    /// "High 0 · Medium 1 · Low 0 · Informational 2"
    pub fn severity_text(&self, o: &Outcome) -> String {
        let c = i18n::catalog(&self.ui_lang);
        [
            ("high", o.high),
            ("medium", o.medium),
            ("low", o.low),
            ("info", o.info),
        ]
        .map(|(k, n)| format!("{} {}", c.severity(k), n))
        .join(" \u{00B7} ")
    }

    /// A refused start: the result on screen, if any, is not the answer to it.
    pub fn start_refused(&mut self) {
        self.run_settings.clear();
    }

    /// (severity, "Medium  acta.txt \u{2014} title: what it shows") for each finding listed on screen.
    /// followed by the full path, which tells files of the same name apart.
    pub fn notable_lines(&self) -> Vec<(Severity, String, String)> {
        let c = i18n::catalog(&self.ui_lang);
        self.notable
            .iter()
            .map(|n| {
                let (title, shows, _) = c.finding(&n.finding.code, &n.finding.params);
                let severity = c.severity(if n.finding.severity == Severity::High {
                    "high"
                } else {
                    "medium"
                });
                (
                    n.finding.severity,
                    format!(
                        "{severity}  {} \u{2014} {title}: {shows}",
                        file_name(&n.path)
                    ),
                    n.path.clone(),
                )
            })
            .collect()
    }

    /// (high, medium) findings that are only in the reports.
    pub fn notable_hidden(&self) -> (u64, u64) {
        let shown = |s: Severity| {
            self.notable
                .iter()
                .filter(|n| n.finding.severity == s)
                .count() as u64
        };
        self.outcome.as_ref().map_or((0, 0), |o| {
            (
                o.high.saturating_sub(shown(Severity::High)),
                o.medium.saturating_sub(shown(Severity::Medium)),
            )
        })
    }

    /// "Not listed here: High 2 \u{00B7} Medium 5. ..." or None when every one is on screen.
    pub fn hidden_text(&self) -> Option<String> {
        let (high, medium) = self.notable_hidden();
        if high + medium == 0 {
            return None;
        }
        let c = i18n::catalog(&self.ui_lang);
        let counts = [("high", high), ("medium", medium)]
            .map(|(k, n)| format!("{} {}", c.severity(k), n))
            .join(" \u{00B7} ");
        Some(self.tr("more_findings").replace("{counts}", &counts))
    }

    /// Everything that decides what a run examines and writes. A finished run is marked as the previous one
    /// when it no longer matches the window (it stays on screen: owner decision 2026-12-23).
    fn settings_key(&self) -> String {
        // Following the language of the window is not a change of the settings.
        let lang = if self.lang_chosen {
            &self.lang
        } else {
            &self.run_lang
        };
        format!(
            "{:?}",
            (
                &self.inputs,
                self.recursive,
                &self.selected,
                lang,
                &self.out_dir,
                &self.actor,
                &self.jurisdiction,
                self.timestamp,
                &self.tsa_url,
                &self.sign_cert,
                (&self.reference, self.worker_timeout_s,),
            )
        )
    }

    /// True when a result is shown and the evidence or the settings changed after it.
    pub fn result_is_outdated(&self) -> bool {
        self.outcome.is_some() && !self.is_running() && self.run_settings != self.settings_key()
    }

    /// Why Start is disabled, in the interface language.
    pub fn start_hint(&self) -> Option<String> {
        if self.is_running() {
            None
        } else if self.inputs.is_empty() && !self.out_locked() {
            Some(self.tr("need_evidence"))
        } else if !self.out_locked() && self.out_dir.trim().is_empty() {
            Some(self.tr("need_out"))
        } else if self.timestamp && self.tsa_url.trim().is_empty() {
            Some(self.tr("need_tsa"))
        } else {
            None
        }
    }

    /// Result-panel lines: "E0001  acta.txt  — Verified: identical to the registered evidence".
    pub fn evidence_lines(&self) -> Vec<String> {
        let c = i18n::catalog(&self.ui_lang);
        self.evidence
            .iter()
            .map(|e| {
                let previous = self.changed_content.get(&e.index);
                format!(
                    "{}  {}  \u{2014} {}",
                    e.evidence_id.as_deref().unwrap_or("\u{2014}"),
                    file_name(&e.path),
                    match previous {
                        Some(id) => c
                            .label("case_status_registered_changed")
                            .replace("{previous}", id),
                        None => c.label(&format!("case_status_{}", e.status)),
                    }
                )
            })
            .collect()
    }

    pub fn can_start(&self) -> bool {
        !self.is_running() && self.start_hint().is_none()
    }

    /// The added files and folders that are no longer there, as a message; checked when Start is pressed.
    pub fn missing_inputs(&self) -> Result<(), String> {
        let missing: Vec<String> = self
            .inputs
            .iter()
            .filter(|p| std::fs::symlink_metadata(p).is_err())
            .map(|p| p.display().to_string())
            .collect();
        if missing.is_empty() {
            return Ok(());
        }
        Err(format!(
            "{}\n{}",
            self.tr("inputs_missing"),
            missing.join("\n")
        ))
    }

    /// Builds the run configuration; the recorded UI actions become audit preamble entries.
    pub fn to_config(&self) -> Result<RunConfig, String> {
        if self.inputs.is_empty() && !self.out_locked() {
            return Err(self.tr("need_evidence"));
        }
        let case = self
            .out_locked()
            .then(|| PathBuf::from(self.case_dir.trim()));
        let outputs = rv_avauth_core::input::output_folders(
            case.as_deref(),
            std::path::Path::new(self.out_dir.trim()),
        );
        if let Some(folder) = outputs
            .iter()
            .find_map(|out| rv_avauth_core::input::folder_containing(&self.inputs, out))
        {
            return Err(self
                .tr("out_inside_evidence")
                .replace("{folder}", &folder.display().to_string()));
        }
        hash::validate_selection(&self.selected)?;
        let case_id = Some(self.case_id.trim().to_string()).filter(|s| !s.is_empty());
        if self.out_locked() {
            let dir = PathBuf::from(self.case_dir.trim());
            if case_id.is_none() && std::fs::symlink_metadata(dir.join("case.json")).is_err() {
                return Err(self.tr("new_case_needs_id"));
            }
            case::preflight(
                std::path::Path::new(self.case_dir.trim()),
                case_id.as_deref(),
                &[],
            )
            .map_err(|e| e.message)?;
        }
        let langs = i18n::parse_langs(&self.lang)?;
        if !self.sign_cert.is_empty() && !std::path::Path::new(&self.sign_cert).is_file() {
            return Err(format!("Signing certificate not found: {}", self.sign_cert));
        }
        if !self.reference.is_empty() && !std::path::Path::new(&self.reference).is_file() {
            return Err(format!("Reference file not found: {}", self.reference));
        }
        let mut preamble = self.ui_actions.clone();
        preamble.push(("ui_start_clicked".into(), json!({"algorithms": self.selected, "lang": self.lang, "recursive": self.recursive,
            "inputs": self.inputs.len(), "jurisdiction": self.jurisdiction, "timestamp": self.timestamp,
            "pdf_signing": !self.sign_cert.is_empty(), "reference": if self.reference.is_empty() { Value::Null } else { json!(self.reference) },
            "worker_timeout_s": self.worker_timeout_s, "case_dir": if self.out_locked() { json!(self.case_dir.trim()) } else { Value::Null },
            "at_utc": rv_avauth_core::time::utc_now()})));
        let settings = vec![
            format!("{} (gui)", TOOL_NAME),
            format!(
                "inputs={}",
                self.inputs
                    .iter()
                    .map(|p| p.display().to_string())
                    .collect::<Vec<_>>()
                    .join(";")
            ),
            format!(
                "hash={}",
                self.selected
                    .iter()
                    .map(|a| a.name())
                    .collect::<Vec<_>>()
                    .join(",")
            ),
            format!("lang={}", self.lang),
            format!("recursive={}", self.recursive),
            format!("out={}", self.out_dir_display().trim()),
            format!(
                "case_dir={}",
                if self.out_locked() {
                    self.case_dir.trim()
                } else {
                    "none"
                }
            ),
            format!("jurisdiction={}", self.jurisdiction),
            format!(
                "reference={}",
                if self.reference.is_empty() {
                    "none"
                } else {
                    self.reference.as_str()
                }
            ),
            format!("worker_timeout={}", self.worker_timeout_s),
            format!(
                "tsa={}",
                if self.timestamp {
                    self.tsa_url.as_str()
                } else {
                    "off"
                }
            ),
            format!(
                "sign_cert={}",
                if self.sign_cert.is_empty() {
                    "none"
                } else {
                    self.sign_cert.as_str()
                }
            ),
        ];
        Ok(RunConfig {
            inputs: self.inputs.clone(),
            input_list: None,
            recursive: self.recursive,
            algorithms: self.selected.clone(),
            out_dir: PathBuf::from(self.out_dir.trim()),
            langs,
            actor: if self.actor.trim().is_empty() {
                rv_avauth_core::env::os_user()
            } else {
                self.actor.trim().to_string()
            },
            case_id,
            frontend: "gui".into(),
            preamble,
            command_line: settings,
            tool_name: TOOL_NAME.into(),
            tool_version: TOOL_VERSION.into(),
            jurisdiction: self.jurisdiction.clone(),
            tsa_url: if self.timestamp {
                Some(self.tsa_url.trim().to_string())
            } else {
                None
            },
            sign_cert: if self.sign_cert.is_empty() {
                None
            } else {
                Some(PathBuf::from(&self.sign_cert))
            },
            sign_password: if self.sign_password.is_empty() {
                None
            } else {
                Some(self.sign_password.clone())
            },
            case_dir: if self.out_locked() {
                Some(PathBuf::from(self.case_dir.trim()))
            } else {
                None
            },
            evidence_ids: vec![],
            case_role: CASE_ROLE,
            domain: rv_avauth_core::analyzer::DomainOptions {
                references: if self.reference.is_empty() {
                    vec![]
                } else {
                    vec![PathBuf::from(&self.reference)]
                },
                worker_timeout_s: self.worker_timeout_s,
                // The GUI executable doubles as the worker (`rv-avauth-gui worker …`, see main.rs).
                isolation: std::env::current_exe()
                    .map(|exe| rv_avauth_core::analyzer::Isolation::Subprocess { exe })
                    .unwrap_or_default(),
                ..rv_avauth_core::analyzer::DomainOptions::default()
            },
        })
    }

    /// Clears a finished run whose case ID is no longer the one in the window. True when it did.
    pub fn clear_stale_run(&mut self) -> bool {
        let stale = self.phase != Phase::Idle
            && !self.is_running()
            && self.case_id.trim() != self.run_case_id;
        if stale {
            self.clear_run();
        }
        stale
    }

    /// Removes everything shown about the last run; its files stay where they were written.
    fn clear_run(&mut self) {
        self.phase = Phase::Idle;
        self.progress = Progress::default();
        self.current_item.clear();
        self.warnings.clear();
        self.outcome = None;
        self.evidence.clear();
        self.items.clear();
        self.notable.clear();
        self.changed_content.clear();
        self.run_timestamp = "off".into();
    }

    pub fn start(&mut self) {
        self.clear_run();
        self.run_case_id = self.case_id.trim().to_string();
        self.run_lang.clone_from(&self.lang);
        self.run_settings = self.settings_key();
        self.phase = Phase::Running;
        // Recorded actions now belong to this run's audit log.
        self.ui_actions.clear();
    }

    pub fn apply(&mut self, e: &Event) {
        match e {
            Event::RunStarted {
                total_items,
                total_bytes,
                ..
            } => {
                self.progress.total = *total_items;
                self.progress.bytes_total = *total_bytes;
            }
            Event::ItemStarted { path, .. } => self.current_item = path.clone(),
            Event::Timestamp { status, .. } => self.run_timestamp = status.clone(),
            Event::ItemNotable {
                index,
                path,
                findings,
            } => {
                for f in findings {
                    if f.code == "REGISTRY_PATH_CONTENT_CHANGED"
                        && let Some(id) = f.params.get("previous_id")
                    {
                        self.changed_content.insert(*index, id.clone());
                    }
                    // High findings first: a long list must never push one out for a medium one.
                    let at = if f.severity == Severity::High {
                        self.notable
                            .partition_point(|n| n.finding.severity == Severity::High)
                    } else {
                        self.notable.len()
                    };
                    self.notable.insert(
                        at,
                        Notable {
                            path: path.clone(),
                            finding: f.clone(),
                        },
                    );
                    self.notable.truncate(NOTABLE_SHOWN);
                }
            }
            Event::ItemFinished {
                index,
                path,
                status,
                findings,
            } => self.items.push(ItemLine {
                index: *index,
                file_name: std::path::Path::new(path)
                    .file_name()
                    .map(|n| n.to_string_lossy().into_owned())
                    .unwrap_or_else(|| path.clone()),
                status: status.clone(),
                findings: findings.clone(),
            }),
            Event::EvidenceLinked {
                index,
                path,
                evidence_id,
                status,
            } => self.evidence.push(EvidenceLink {
                index: *index,
                path: path.clone(),
                evidence_id: evidence_id.clone(),
                status: status.clone(),
            }),
            Event::Progress {
                done,
                total,
                bytes_done,
                bytes_total,
                elapsed_ms,
                eta_ms,
            } => {
                self.progress = Progress {
                    done: *done,
                    total: *total,
                    bytes_done: *bytes_done,
                    bytes_total: *bytes_total,
                    elapsed_ms: *elapsed_ms,
                    eta_ms: *eta_ms,
                };
            }
            Event::InputEntriesSkipped { count, examples } => {
                let warning = i18n::catalog(&self.ui_lang)
                    .label("input_entries_skipped")
                    .replace("{count}", &count.to_string());
                self.warnings
                    .push(format!("{warning}\n{}", examples.join("\n")));
            }
            Event::Error { path, message } => {
                self.warnings
                    .push(format!("{}: {}", path.as_deref().unwrap_or("-"), message))
            }
            Event::RunFinished {
                items,
                errors,
                high,
                medium,
                low,
                info,
                report_dir,
                log_dir,
                cancelled,
                elapsed_ms,
                ..
            } => {
                self.progress.elapsed_ms = *elapsed_ms;
                self.progress.eta_ms = None;
                let lang = if self.run_lang == "all" {
                    "en".to_string()
                } else {
                    self.run_lang.clone()
                };
                self.outcome = Some(Outcome {
                    items: *items,
                    errors: *errors,
                    high: *high,
                    medium: *medium,
                    low: *low,
                    info: *info,
                    report: PathBuf::from(report_dir).join(format!("statistics.{}.html", lang)),
                    log_dir: PathBuf::from(log_dir),
                });
                self.phase = if *cancelled {
                    Phase::Cancelled
                } else {
                    Phase::Finished
                };
                self.current_item.clear();
            }
            _ => {}
        }
    }

    pub fn fail(&mut self, msg: String) {
        self.phase = Phase::Failed(msg);
    }

    /// 0.0..=1.0, by bytes (or by files when every file is empty).
    pub fn fraction(&self) -> f32 {
        let p = &self.progress;
        if p.bytes_total > 0 {
            (p.bytes_done as f64 / p.bytes_total as f64).clamp(0.0, 1.0) as f32
        } else if p.total > 0 {
            (p.done as f64 / p.total as f64) as f32
        } else if matches!(self.phase, Phase::Finished) {
            1.0
        } else {
            0.0
        }
    }

    /// `live_elapsed_ms` is measured by the window clock so the timer keeps moving between events.
    pub fn timing_text(&self, live_elapsed_ms: Option<u64>) -> String {
        let elapsed = live_elapsed_ms
            .unwrap_or(self.progress.elapsed_ms)
            .max(self.progress.elapsed_ms);
        let eta = match self.progress.eta_ms {
            Some(ms) if self.is_running() => human_duration(ms),
            _ => "\u{2014}".into(),
        };
        format!(
            "{}: {}   \u{00B7}   {}: {}",
            self.tr("elapsed"),
            human_duration(elapsed),
            self.tr("remaining"),
            eta
        )
    }

    pub fn progress_text(&self) -> String {
        format!(
            "{} / {} {}  \u{00B7}  {:.0}%",
            self.progress.done,
            self.progress.total,
            self.tr("files"),
            self.fraction() * 100.0
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn finished(high: u64, medium: u64) -> Event {
        Event::RunFinished {
            items: 1,
            bytes: 1,
            errors: 0,
            elapsed_ms: 1,
            high,
            medium,
            low: 0,
            info: 2,
            report_dir: "out/reports/R".into(),
            log_dir: "out/logs/R".into(),
            cancelled: false,
        }
    }

    #[test]
    fn a_changed_registered_file_is_named_on_screen_in_every_language() {
        for lang in ["en", "es", "fr"] {
            let mut s = GuiState::default();
            s.set_ui_lang(lang);
            s.start();
            s.apply(&Event::ItemNotable {
                index: 1,
                path: "ev/acta.txt".into(),
                findings: vec![
                    Finding::new("REGISTRY_PATH_CONTENT_CHANGED", Severity::Medium)
                        .with("previous_id", "E0001"),
                ],
            });
            for (index, path, id) in [(1, "ev/acta.txt", "E0003"), (2, "ev/otro.txt", "E0002")] {
                s.apply(&Event::EvidenceLinked {
                    index,
                    path: path.into(),
                    evidence_id: Some(id.into()),
                    status: "registered".into(),
                });
            }
            s.apply(&finished(0, 1));
            let c = i18n::catalog(lang);
            let lines = s.evidence_lines();
            assert!(lines[0].contains("E0003") && lines[0].contains("E0001"));
            assert!(!lines[0].contains(&c.label("case_status_registered")));
            assert!(lines[1].ends_with(&c.label("case_status_registered")));
            let notable = s.notable_lines();
            assert_eq!(notable.len(), 1);
            assert_eq!(notable[0].0, Severity::Medium);
            assert!(notable[0].1.starts_with(&c.severity("medium")));
            assert!(notable[0].1.contains("acta.txt") && notable[0].1.contains("E0001"));
            let o = s.outcome.clone().unwrap();
            assert!(
                s.severity_text(&o)
                    .starts_with(&format!("{} 0", c.severity("high")))
            );
            assert_eq!(s.hidden_text(), None);
        }
    }

    #[test]
    fn findings_past_the_screen_limit_are_counted() {
        let mut s = GuiState::default();
        s.start();
        let many = NOTABLE_SHOWN as u64 + 5;
        let mut item = |index, code: &str, severity| {
            s.apply(&Event::ItemNotable {
                index,
                path: format!("{index}.txt"),
                findings: vec![Finding::new(code, severity).with("previous_id", "E0007")],
            })
        };
        for index in 1..=many {
            item(index, "EXTENSION_MISMATCH", Severity::Medium);
        }
        item(many + 1, "UNREADABLE", Severity::High);
        item(many + 2, "REGISTRY_PATH_CONTENT_CHANGED", Severity::Medium);
        s.apply(&Event::EvidenceLinked {
            index: many + 2,
            path: "late.txt".into(),
            evidence_id: Some("E0200".into()),
            status: "registered".into(),
        });
        s.apply(&finished(1, many + 1));
        assert_eq!(s.notable.len(), NOTABLE_SHOWN);
        assert_eq!(
            s.notable[0].finding.code, "UNREADABLE",
            "a high finding is never pushed out by medium ones"
        );
        assert_eq!(s.notable_hidden(), (0, 7));
        assert!(s.hidden_text().unwrap().contains("Medium 7"));
        assert!(
            s.evidence_lines()[0].contains("E0007"),
            "new content is said even when its finding is not listed"
        );
    }

    #[test]
    fn the_report_opened_is_the_one_the_run_wrote() {
        let mut s = GuiState::default();
        s.start();
        s.set_ui_lang("es");
        s.apply(&finished(0, 0));
        let report = s.outcome.as_ref().unwrap().report.clone();
        assert!(report.ends_with("statistics.en.html"), "{report:?}");
        assert!(
            !s.result_is_outdated(),
            "reading the result in another language is not a new setting"
        );
        s.set_lang("fr");
        assert!(s.result_is_outdated());
        s.set_lang("en");
        assert!(!s.result_is_outdated());
        s.start_refused();
        assert!(
            s.result_is_outdated(),
            "an older result does not answer a refused start"
        );
    }

    #[test]
    fn a_result_stays_but_is_marked_when_the_settings_change() {
        let mut s = GuiState::default();
        s.add_input("a".into());
        s.start();
        s.apply(&finished(0, 0));
        assert!(!s.result_is_outdated());
        s.add_input("b".into());
        assert!(s.result_is_outdated() && s.outcome.is_some());
        s.remove_input(1);
        assert!(!s.result_is_outdated());
        s.toggle_algo(HashAlgo::Md5).unwrap();
        assert!(s.result_is_outdated());
    }

    #[test]
    fn start_says_what_is_missing() {
        let mut s = GuiState::default();
        assert_eq!(s.start_hint(), Some(s.tr("need_evidence")));
        s.add_input("a".into());
        assert!(s.start_hint().is_none() && s.can_start());
        s.out_dir = " ".into();
        assert_eq!(s.start_hint(), Some(s.tr("need_out")));
        s.out_dir = "out".into();
        s.set_timestamp(true, "");
        assert_eq!(s.start_hint(), Some(s.tr("need_tsa")));
        assert!(!s.can_start());
        s.set_timestamp(false, "");
        assert!(s.can_start());
    }

    #[test]
    fn problems_found_before_the_run_are_explained_and_write_nothing() {
        let d = tempfile::tempdir().unwrap();
        let ev = d.path().join("ev");
        std::fs::create_dir(&ev).unwrap();
        for lang in ["en", "es", "fr"] {
            let mut s = GuiState::default();
            s.set_ui_lang(lang);
            s.add_input(ev.clone());
            s.out_dir = ev.join("out").display().to_string();
            let e = s.to_config().unwrap_err();
            assert!(e.contains(&ev.display().to_string()), "{e}");
            assert!(!e.contains('{'), "{e}");
            assert!(!ev.join("out").exists());

            s.add_input(d.path().join("gone-1"));
            s.add_input(d.path().join("gone-2"));
            let e = s.missing_inputs().unwrap_err();
            assert!(e.starts_with(&s.tr("inputs_missing")), "{e}");
            assert!(e.contains("gone-1") && e.contains("gone-2"), "{e}");

            let mut s = GuiState::default();
            s.set_ui_lang(lang);
            s.set_case_dir(&d.path().join("new-case").display().to_string());
            assert_eq!(s.to_config().unwrap_err(), s.tr("new_case_needs_id"));
        }
    }

    #[test]
    fn an_edited_timestamp_address_is_audited() {
        // The address field writes tsa_url on every key press and calls set_timestamp when it loses focus.
        let mut s = GuiState {
            tsa_url: "http://tsa.example".into(),
            ..Default::default()
        };
        s.set_timestamp(true, "http://tsa.example");
        s.set_timestamp(true, "http://tsa.example");
        let n = s
            .ui_actions
            .iter()
            .filter(|(a, _)| a == "ui_timestamp_changed")
            .count();
        assert_eq!(n, 1);
    }

    #[test]
    fn the_report_language_follows_the_window_until_chosen() {
        let mut s = GuiState::default();
        s.set_ui_lang("es");
        assert_eq!(s.lang, "es");
        s.set_lang("fr");
        s.set_ui_lang("en");
        assert_eq!(s.lang, "fr");
    }

    #[test]
    fn another_case_never_shows_the_previous_run() {
        let mut s = GuiState::default();
        s.set_case_dir("case-a");
        s.start();
        s.set_case_dir("case-b");
        assert_eq!(s.case_dir, "case-a", "the case stays while a run is going");
        s.apply(&Event::EvidenceLinked {
            index: 0,
            path: "a.bin".into(),
            evidence_id: None,
            status: "verified".into(),
        });
        s.apply(&Event::RunFinished {
            items: 4,
            bytes: 400,
            errors: 0,
            elapsed_ms: 8000,
            high: 0,
            medium: 0,
            low: 0,
            info: 0,
            report_dir: "out/reports/R".into(),
            log_dir: "out/logs/R".into(),
            cancelled: false,
        });
        s.warnings.push("from case A".into());
        assert!(s.outcome.is_some() && !s.evidence.is_empty());
        s.case_id = " ".into();
        assert!(!s.clear_stale_run() && s.outcome.is_some());
        s.set_case_dir("case-b");
        assert!(s.outcome.is_none() && s.evidence.is_empty() && s.warnings.is_empty());
        assert!(s.current_item.is_empty() && s.phase == Phase::Idle);
        // The ID alone changes: the folder is the same.
        s.start();
        s.apply(&Event::RunFinished {
            items: 4,
            bytes: 400,
            errors: 0,
            elapsed_ms: 8000,
            high: 0,
            medium: 0,
            low: 0,
            info: 0,
            report_dir: "out/reports/R".into(),
            log_dir: "out/logs/R".into(),
            cancelled: false,
        });
        assert!(!s.clear_stale_run() && s.outcome.is_some());
        s.case_id = "B".into();
        assert!(s.clear_stale_run() && s.outcome.is_none());
        s.start();
        s.case_id = "C".into();
        assert!(!s.clear_stale_run() && s.is_running());
    }

    #[test]
    fn at_most_two_and_at_least_one_algorithm() {
        let mut s = GuiState::default();
        assert_eq!(s.selected, vec![HashAlgo::Sha256]);
        assert!(
            !s.can_toggle(HashAlgo::Sha256),
            "cannot untick the last one"
        );
        assert!(s.toggle_algo(HashAlgo::Sha256).is_err());
        s.toggle_algo(HashAlgo::Md5).unwrap();
        assert!(
            !s.can_toggle(HashAlgo::Blake3),
            "third checkbox is disabled"
        );
        assert!(s.toggle_algo(HashAlgo::Blake3).is_err());
        assert!(s.can_toggle(HashAlgo::Sha256));
        s.toggle_algo(HashAlgo::Sha256).unwrap();
        assert_eq!(s.selected, vec![HashAlgo::Md5]);
    }

    #[test]
    fn settings_changes_become_audit_preamble() {
        let mut s = GuiState::default();
        assert!(s.to_config().is_err(), "no input yet");
        s.path_entry = "\"C:\\evidence\"".into();
        s.add_typed_path();
        s.toggle_algo(HashAlgo::Blake3).unwrap();
        s.set_lang("es");
        let cfg = s.to_config().unwrap();
        assert_eq!(cfg.inputs, vec![PathBuf::from("C:\\evidence")]);
        assert_eq!(cfg.frontend, "gui");
        let actions: Vec<&str> = cfg.preamble.iter().map(|(a, _)| a.as_str()).collect();
        assert_eq!(
            actions,
            vec![
                "ui_input_added",
                "ui_hash_selection_changed",
                "ui_language_changed",
                "ui_start_clicked"
            ]
        );
        s.start();
        assert!(s.ui_actions.is_empty());
    }

    #[test]
    fn events_drive_progress_and_outcome() {
        let mut s = GuiState::default();
        s.start();
        s.apply(&Event::RunStarted {
            run_id: "R".into(),
            tool: "t".into(),
            version: "v".into(),
            frontend: "gui".into(),
            algorithms: vec![HashAlgo::Sha256],
            langs: vec!["en".into()],
            total_items: 4,
            total_bytes: 400,
        });
        s.apply(&Event::Progress {
            done: 1,
            total: 4,
            bytes_done: 100,
            bytes_total: 400,
            elapsed_ms: 2000,
            eta_ms: Some(6000),
        });
        assert!((s.fraction() - 0.25).abs() < 1e-6);
        assert!(s.timing_text(Some(2500)).contains("6.0 s"));
        assert!(s.progress_text().starts_with("1 / 4"));
        s.apply(&Event::RunFinished {
            items: 4,
            bytes: 400,
            errors: 0,
            elapsed_ms: 8000,
            high: 1,
            medium: 0,
            low: 0,
            info: 0,
            report_dir: "out/reports/R".into(),
            log_dir: "out/logs/R".into(),
            cancelled: false,
        });
        assert_eq!(s.phase, Phase::Finished);
        assert_eq!(
            s.outcome.as_ref().unwrap().report,
            PathBuf::from("out/reports/R/statistics.en.html")
        );
    }

    #[test]
    fn interface_language_and_trust_settings_are_audited() {
        let mut s = GuiState::default();
        s.set_ui_lang("fr");
        assert_eq!(s.tr("start"), "Lancer l'analyse");
        s.set_ui_lang("es");
        assert_eq!(s.tr("start"), "Iniciar revisión");
        s.set_jurisdiction("fr");
        s.set_timestamp(false, "http://tsa.example");
        s.set_sign_cert("missing.p12");
        s.add_input(PathBuf::from("Cargo.toml"));
        assert!(s.to_config().is_err(), "missing certificate refused");
        s.set_sign_cert("");
        let cfg = s.to_config().unwrap();
        assert_eq!(cfg.jurisdiction, "fr");
        assert!(cfg.tsa_url.is_none());
        let actions: Vec<&str> = cfg.preamble.iter().map(|(a, _)| a.as_str()).collect();
        assert!(
            actions.contains(&"ui_interface_language_changed")
                && actions.contains(&"ui_timestamp_changed")
        );
        assert!(
            cfg.preamble
                .iter()
                .all(|(_, d)| !d.to_string().contains("password"))
        );
    }

    #[test]
    fn case_folder_locks_the_output_folder_and_shows_evidence_ids() {
        let tmp = std::env::temp_dir().join(format!("rv-gui-case-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&tmp);
        std::fs::create_dir_all(tmp.join("ev")).unwrap();
        std::fs::write(tmp.join("ev/a.txt"), "a").unwrap();
        std::fs::write(tmp.join("ev/b.txt"), "b").unwrap();
        let mut s = GuiState {
            timestamp: false,
            ..Default::default()
        };
        assert!(!s.can_start());
        let case_dir = tmp.join("CASE-G");
        s.set_case_dir(&format!("\"{}\"", case_dir.display()));
        assert!(
            s.out_locked() && s.can_start(),
            "a case folder alone can start (registered items)"
        );
        assert!(s.out_dir_display().contains("runs") && s.out_dir_display().ends_with("<RUN-ID>"));
        assert!(s.to_config().is_err(), "creating a case needs a case id");
        s.case_id = "CASE-G".into();
        s.add_input(tmp.join("ev"));
        if CASE_ROLE == rv_avauth_core::CaseRole::Analysis {
            // An analysis tool verifies against a registry: create it with an explicit intake run first.
            let seed = RunConfig {
                inputs: vec![tmp.join("ev")],
                case_id: Some("CASE-G".into()),
                case_dir: Some(case_dir.clone()),
                case_role: rv_avauth_core::CaseRole::Intake,
                ..Default::default()
            };
            let off = std::sync::atomic::AtomicBool::new(false);
            rv_avauth_core::run(&seed, &mut |_| {}, &off).unwrap();
        }
        let cfg = s.to_config().unwrap();
        assert_eq!(cfg.case_dir.as_deref(), Some(case_dir.as_path()));
        assert_eq!(cfg.case_role, CASE_ROLE);
        let actions: Vec<&str> = cfg.preamble.iter().map(|(a, _)| a.as_str()).collect();
        assert_eq!(actions[0], "ui_case_dir_changed");
        s.start();
        let cancel = std::sync::atomic::AtomicBool::new(false);
        let summary = rv_avauth_core::run(&cfg, &mut |e| s.apply(e), &cancel).unwrap();
        assert_eq!(s.phase, Phase::Finished);
        assert!(summary.log_dir.starts_with(&case_dir));
        let ids: Vec<Option<&str>> = s
            .evidence
            .iter()
            .map(|e| e.evidence_id.as_deref())
            .collect();
        assert_eq!(ids, vec![Some("E0001"), Some("E0002")]);
        assert!(s.evidence_lines()[0].starts_with("E0001  a.txt"));
        let log = std::fs::read_to_string(summary.log_dir.join("audit.jsonl")).unwrap();
        assert!(log.contains("\"ui_case_dir_changed\"") && log.contains("\"case_linked\""));
        s.set_case_dir("");
        assert!(!s.out_locked() && s.out_dir_display() == "rakvor-out");
        let _ = std::fs::remove_dir_all(&tmp);
    }

    #[test]
    fn a_real_run_from_gui_settings_is_audited() {
        let tmp = tempfile::tempdir().unwrap();
        let ev = tmp.path().join("evidence");
        std::fs::create_dir_all(&ev).unwrap();
        std::fs::write(ev.join("a.txt"), "x").unwrap();
        let mut s = GuiState {
            timestamp: false, // tests stay offline
            ..Default::default()
        };
        s.add_input(ev.clone());
        s.out_dir = tmp.path().join("out").display().to_string();
        let cfg = s.to_config().unwrap();
        s.start();
        let cancel = std::sync::atomic::AtomicBool::new(false);
        let summary = rv_avauth_core::run(&cfg, &mut |e| s.apply(e), &cancel).unwrap();
        assert_eq!(s.phase, Phase::Finished);
        let log = std::fs::read_to_string(summary.log_dir.join("audit.jsonl")).unwrap();
        assert!(
            log.contains("\"ui_input_added\"")
                && log.contains("\"ui_start_clicked\"")
                && log.contains("\"frontend\":\"gui\"")
        );
        let _ = std::fs::remove_dir_all(&ev);
    }

    #[test]
    fn domain_settings_are_audited_and_reach_the_config() {
        let dir = tempfile::tempdir().unwrap();
        let reference = dir.path().join("ref.mov");
        std::fs::write(&reference, b"x").unwrap();
        let mut s = GuiState::default();
        s.add_input(dir.path().to_path_buf());
        s.set_reference(&reference.display().to_string());
        s.set_worker_timeout(600);
        s.set_worker_timeout(7); // not offered: ignored, not audited
        assert_eq!(s.worker_timeout_s, 600);
        let actions: Vec<&str> = s.ui_actions.iter().map(|a| a.0.as_str()).collect();
        assert!(actions.contains(&"ui_reference_changed"));
        assert_eq!(
            actions
                .iter()
                .filter(|a| **a == "ui_worker_timeout_changed")
                .count(),
            1
        );
        assert!(s.ui_actions.iter().all(|a| a.1["at_utc"].is_string()));
        let cfg = s.to_config().unwrap();
        assert_eq!(cfg.domain.references, vec![reference.clone()]);
        assert_eq!(cfg.domain.worker_timeout_s, 600);
        assert!(matches!(
            cfg.domain.isolation,
            rv_avauth_core::analyzer::Isolation::Subprocess { .. }
        ));
        let start = cfg.preamble.last().unwrap();
        assert_eq!(start.0, "ui_start_clicked");
        assert_eq!(start.1["worker_timeout_s"], 600);
        s.set_reference("missing-file.mov");
        assert!(
            s.to_config()
                .unwrap_err()
                .contains("Reference file not found")
        );
    }

    #[test]
    fn finished_items_are_listed_with_their_findings() {
        let mut s = GuiState::default();
        s.start();
        s.apply(&Event::ItemFinished {
            index: 3,
            path: "/x/camera-edited.mov".into(),
            status: "attention".into(),
            findings: vec!["A".into(), "B".into(), "C".into(), "D".into(), "E".into()],
        });
        let l = s.item_lines();
        assert!(l[0].starts_with("00003  camera-edited.mov"), "{}", l[0]);
        assert!(l[0].ends_with("(+1)"), "{}", l[0]);
        s.start();
        assert!(s.items.is_empty());
    }
}
