> La version de référence est la version anglaise ([README.md](README.md)) ; cette traduction la suit.

<p align="center"><img src="assets/brand/rv-mark.png" width="96" alt="Logo RV de Rakvor"></p>

# RV AvAuth

[English](README.md) · [Español](README.es.md) · **Français**

<!-- forge:description -->
**Signaux d'authenticité audio et vidéo.** Contrôle la structure du conteneur (MP4/MOV, OGG/Opus, WAV, MP3) et les traces d'encodeurs ; l'analyse ENF viendra plus tard.
<!-- /forge:description -->

[![CI](https://github.com/Panacota96/rv-avauth/actions/workflows/ci.yml/badge.svg)](https://github.com/Panacota96/rv-avauth/actions/workflows/ci.yml)
![License](https://img.shields.io/badge/license-PolyForm%20Noncommercial%201.0.0-6B00FF)
![Windows 10/11](https://img.shields.io/badge/Windows-10%20%7C%2011-0078D6)

![Fenêtre principale après l'analyse des échantillons synthétiques](docs/images/gui-main.png)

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

## Sommaire

- [Ce que vous obtenez](#ce-que-vous-obtenez)
- [Installer](#installer)
- [Démarrage rapide](#démarrage-rapide)
- [Sorties](#sorties)
- [Documentation](#documentation)
- [Organisation du projet](#organisation-du-projet)
- [Contribuer, sécurité, licence](#contribuer-sécurité-licence)
- [Licence](#licence)

## Ce que vous obtenez

| | |
| --- | --- |
| **Deux façons de l'utiliser** | `rv-avauth` (ligne de commande) et `rv-avauth-gui` (application de bureau Windows 10/11). Même moteur, mêmes résultats. |
| **Conteneurs** | MP4 / MOV / M4A / 3GP (arbre de boîtes ISO BMFF, marques, mvhd/tkhd/mdhd, hdlr, stsd, udta/meta/ilst/keys), WAV (RIFF/RF64, fmt, data, LIST/INFO, bext), Ogg (pages, CRC-32, granules, en-têtes et fournisseur Opus/Vorbis), MP3 (ID3v1/v2, Xing/Info/LAME, chaque trame). |
| **Des signaux, pas des verdicts** | 37 constats multimédias : conteneur qui ne correspond pas à l'extension, tailles incohérentes, données en fin de fichier, troncature, ruptures de CRC/séquence/granules Ogg, trous de synchronisation, changements de paramètres, traces d'édition/de transcodage/de convertisseur en ligne face à l'appareil revendiqué, heures incohérentes, durées discordantes, métadonnées absentes ; chacun avec *ce qu'il montre* et *ce qu'il ne prouve pas*. Pas d'analyse ENF, de contenu ni de locuteur dans cette version. |
| **Comparaison avec une référence** | `--reference FILE` : 11 aspects structurels comparés avec un fichier dont on sait qu'il vient de l'appareil ou de l'application revendiqués. |
| **Sûr face aux fichiers hostiles** | Analyseurs en Rust pur (`#![forbid(unsafe_code)]`, chaque lecture bornée par la taille réelle du fichier), un processus auxiliaire par fichier avec limites de temps et de mémoire ; un plantage coûte un élément (`PARSER_FAILED`), jamais l'exécution. |
| **Auditable** | Chaque action va dans `logs/<RUN-ID>/audit.jsonl` (chaîné par empreinte) ; chaque fichier écrit (rapports, `structure.json`, `metadata.json`) est haché et recontrôlé par `verify-log`. |
| **Rapports** | Statistiques par exécution ; par fichier une revue technique (vue du conteneur, flux, heures, durées, encodeurs, balises, anomalies, arbre de structure) et un résumé pour le client, en HTML, PDF et JSON, en anglais, espagnol ou français ; formulaires de chaîne de garde (Colombie / France). |
| **Dossier d'affaire** | `--case-dir` : chaque élément est vérifié par rapport au registre de l'outil d'enregistrement (rv-hashinv) avant d'être analysé ; `verify-case` contrôle tout le dossier. Voir [docs/case-folder.md](docs/case-folder.md). |

## Installer

**Windows 10/11** : téléchargez depuis la page [Releases](https://github.com/Panacota96/rv-avauth/releases) :

- `rv-avauth-<version>-windows-x64-setup.exe` : programme d'installation (raccourci dans le menu Démarrer, ajoute la CLI au PATH), ou
- `rv-avauth-<version>-windows-x64.zip` : portable, décompressez et lancez ; rien n'est installé.

Contrôlez le téléchargement avant usage (voir [SECURITY.md](SECURITY.md#verifying-a-release)).

**Depuis les sources** (tout OS, Rust 1.88+ ; rustup installe la chaîne d'outils fixée dans `rust-toolchain.toml`) :

```bash
cargo build --release
# binaries: target/release/rv-avauth and target/release/rv-avauth-gui
```

## Démarrage rapide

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

# Plus tard, vérifier si le journal d'exécution a été modifié après son écriture (vérifie aussi
# l'horodatage RFC 3161 et la signature de la TSA ; ajoutez --tsa-ca <racines de la TSA.pem> pour valider
# la chaîne de certificats de la TSA)
rv-avauth verify-log rakvor-out\logs\<RUN-ID>

# The run was offline? Add the trusted timestamp once the network is back
rv-avauth timestamp rakvor-out\logs\<RUN-ID>
```

Les six tâches courantes, pas à pas, et chaque bouton de l'application de bureau :
[docs/quick-guide.fr.md](docs/quick-guide.fr.md). Chaque option, exemple et code de sortie :
[docs/usage-cli.md](docs/usage-cli.md) (généré depuis `--help`, en anglais). L'application de bureau :
[docs/usage-gui.fr.md](docs/usage-gui.fr.md). Un exemple prêt à l'emploi : [examples/](examples/README.md).

## Sorties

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

| Code de sortie | Signification |
| :-: | --- |
| 0 | Terminé, aucun constat de gravité haute |
| 1 | Erreur d'exécution |
| 2 | Erreur d'utilisation (par ex. trois algorithmes d'empreinte) |
| 3 | Terminé avec des constats de gravité haute / chaîne d'audit cassée |
| 130 | Annulé (rapports partiels écrits) |

## Documentation

| Page | Pour |
| --- | --- |
| [docs/quick-guide.fr.md](docs/quick-guide.fr.md) | Les six tâches courantes (analyser des fichiers, analyser un dossier d'affaire, comparer avec une référence, verify-log, verify-case, timestamp), chaque bouton de la GUI, codes de sortie |
| [docs/usage.fr.md](docs/usage.fr.md) | Déroulé complet d'une affaire : enregistrement, analyse, `verify-case`, lire chaque sortie, dépannage |
| [docs/installation.fr.md](docs/installation.fr.md) | Installer et vérifier une version (SHA256SUMS, provenance, Authenticode), compiler depuis les sources pour les auditeurs |
| [docs/theory.md](docs/theory.md) | Pourquoi chaque étape fonctionne : partie en langage simple pour les clients et les tribunaux, partie experte avec algorithmes et valeurs réelles (en anglais) |
| [docs/admissibility.md](docs/admissibility.md) | Exigences de Colombie, France/UE, ISO/IEC et États-Unis/Royaume-Uni rapportées à l'outil, liste des lacunes, liste de contrôle de l'expert (en anglais) |
| [docs/usage-cli.md](docs/usage-cli.md) | Chaque commande et option (généré depuis `--help`, en anglais) |
| [docs/usage-gui.fr.md](docs/usage-gui.fr.md) | Utiliser l'application de bureau |
| [docs/architecture.md](docs/architecture.md) | Comment s'articulent le moteur, la CLI et la GUI (en anglais) |
| [docs/forensic-audit.md](docs/forensic-audit.md) | Piste d'audit, chaîne d'empreintes, manipulation des scellés, correspondance ISO/IEC 27037 (en anglais) |
| [docs/reports.md](docs/reports.md) | Types de rapports, champs, schémas JSON, langues (en anglais) |
| [docs/contracts.md](docs/contracts.md) | Les formats communs à tous les outils Rakvor : qui écrit chaque fichier, qui le lit et les règles pour les deux (en anglais) |
| [docs/case-folder.md](docs/case-folder.md) | Dossier d'affaire partagé : registre des scellés, journal de l'affaire, outils d'enregistrement et d'analyse, `verify-case` (en anglais) |
| [docs/development.md](docs/development.md) | Compiler, tester, CI/CD et publier (en anglais) |
| [docs/release-process.md](docs/release-process.md) | Paquets Windows, signature du code et versions GitHub, pas à pas (en anglais) |
| [docs/adr/](docs/adr/) | Décisions d'architecture : [0001 pourquoi Rust](docs/adr/0001-language.md), [0002 périmètre et hypothèses de la v0.1](docs/adr/0002-scope.md) |

Le README, le guide rapide, le guide d'utilisation, le guide de l'application de bureau et le guide d'installation
existent aussi en espagnol (`.es.md`) et en français (`.fr.md`) ; les pages en anglais font référence.

## Organisation du projet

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

## Contribuer, sécurité, licence

- Comment contribuer : [CONTRIBUTING.md](CONTRIBUTING.md) · Modifications : [CHANGELOG.md](CHANGELOG.md)
- Signaler une vulnérabilité en privé : [SECURITY.md](SECURITY.md)
- Licence : voir [Licence](#licence). Mentions des tiers : [NOTICE](NOTICE).

## Licence

Code source disponible, usage non commercial : [PolyForm Noncommercial 1.0.0](LICENSE). Toute personne peut
utiliser, étudier, modifier et partager RV AvAuth à des fins non commerciales. La mention est obligatoire dans tout
usage : « RV AvAuth by Rakvor », en conservant la ligne `Required Notice:` de [LICENSE](LICENSE). L'usage commercial
(le vendre, des services payants, l'usage dans le travail rémunéré d'une entreprise à but lucratif) nécessite une
licence écrite de Rakvor : voir [COMMERCIAL.md](COMMERCIAL.md). Rakvor conserve tous les droits commerciaux en tant
que titulaire du droit d'auteur. Les textes de licence de Rakvor ([COMMERCIAL.md](COMMERCIAL.md), [NOTICE](NOTICE),
cette section) sont des projets, à faire vérifier par un avocat (*to be verified* ; Colombie, France), et ne
constituent pas un avis juridique. Les composants tiers conservent leurs propres licences : [NOTICE](NOTICE).
