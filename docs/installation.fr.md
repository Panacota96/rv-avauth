> La version de référence est la version anglaise ([installation.md](installation.md)) ; cette traduction la suit.

# Installation et vérification (Windows 10/11)

RV AvAuth s'exécute **localement** sur le poste Windows 10 ou 11 (x64) de l'expert. Il ne demande ni droits
d'administrateur, ni environnement d'exécution (runtime C statique), ni réseau, sauf pour l'horodatage RFC 3161
facultatif et la vérification facultative des versions. Cette page couvre : obtenir une version, **prouver qu'il
s'agit de la compilation authentique**, l'installer (zip portable ou programme d'installation par utilisateur), le
self-test au premier lancement, l'usage hors ligne, la compilation à partir des sources pour les auditeurs,
l'emplacement des fichiers et la désinstallation.

Pourquoi la vérification compte : un tribunal peut demander comment vous savez que le programme exécuté est celui
dont un expert a examiné le code source. Les étapes 2–4 et 6 apportent cette réponse ; conservez leur sortie au
dossier ([admissibility.md](admissibility.md#examiner-checklist-before-filing-a-report), étape 3, en anglais).

```mermaid
flowchart TB
    A["1 · Télécharger les fichiers de la version<br/>zip ou setup.exe + SHA256SUMS"] --> B["2 · SHA-256 de chaque fichier<br/>= SHA256SUMS ?"]
    B -->|non| X["Arrêt : ne pas l'utiliser<br/>retélécharger, signaler"]
    B -->|oui| C["3 · Provenance<br/>gh attestation verify"]
    C -->|échec| X
    C -->|ok| D["4 · Authenticode<br/>(quand la version est signée)"]
    D --> E{"5 · Installer"}
    E -->|portable| F["Débloquer + extraire le zip"]
    E -->|programme d'installation| G["setup.exe par utilisateur<br/>sans administrateur"]
    F --> H["6 · self-test + exécution d'exemple<br/>résumé attendu, verify-log"]
    G --> H
    H -->|ok| J["Prêt pour les affaires<br/>conservez les sorties"]
    H -->|différent| X
```

## Prérequis

| Élément | Exigence |
| --- | --- |
| Système d'exploitation | Windows 10 ou 11, x64 (`MinVersion=10.0`, `ArchitecturesAllowed=x64compatible` dans le programme d'installation). Linux/macOS : compiler à partir des sources. |
| Droits | Utilisateur standard. Le programme d'installation est par utilisateur (`PrivilegesRequired=lowest`). |
| Disque | Les deux exécutables et la documentation (quelques Mo) ; les sorties demandent environ 11 fichiers de rapport par élément pour une langue (19 avec `--lang all`) plus les journaux. |
| Mémoire | Les fichiers sont lus par blocs de 1 Mio : la mémoire utilisée ne croît pas avec la taille des fichiers. |
| Graphisme | Aucun prérequis : la GUI fonctionne aussi sur des machines virtuelles sans pilote GPU (rendu logiciel). |
| Réseau | Aucun, sauf la demande facultative d'horodatage (voir l'[étape 7](#7-usage-hors-ligne-et-sur-poste-isolé)) et la vérification facultative des versions (ligne suivante). |
| Vérification des versions | Facultative, simple avertissement : l'application de bureau au démarrage et `rv-avauth update-check` lisent la page publique de la dernière version sur github.com ([Vérification des versions](#vérification-des-versions)) ; `RV_NO_UPDATE_CHECK=1` la désactive. |

## 1. Téléchargement

Fichiers de la version sur la page GitHub Releases du dépôt (`Panacota96/rv-avauth`) :

| Fichier | Ce que c'est |
| --- | --- |
| `rv-avauth-X.Y.Z-windows-x64.zip` | Portable : `rv-avauth.exe`, `rv-avauth-gui.exe`, README, LICENSE, COMMERCIAL.md, NOTICE, CHANGELOG, `docs/`, `examples/` |
| `rv-avauth-X.Y.Z-windows-x64-setup.exe` | Programme d'installation Inno Setup, par utilisateur |
| `SHA256SUMS` | SHA-256 du zip, du programme d'installation et du SBOM (format `sha256sum` : `<empreinte>  ./<fichier>`) |
| `sbom.cdx.json` | Nomenclature logicielle CycloneDX (chaque dépendance Rust et sa version) |

Placez-les dans un même dossier, par ex. `C:\Rakvor\downloads\rv-avauth-0.1.0\`.

## 2. Vérifier le téléchargement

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
sha256sum -c --ignore-missing SHA256SUMS      # Linux, ou Git Bash sous Windows
```

Chaque fichier téléchargé doit afficher `OK`. `SHA256SUMS` est produit par le même workflow et n'est pas lui-même
attesté : l'étape 3 est le contrôle le plus fort.

## 3. Vérifier la provenance de la compilation

Chaque zip et programme d'installation porte une attestation de provenance de compilation GitHub
(`actions/attest-build-provenance`) : une déclaration signée indiquant que ce fichier précis a été compilé par le
workflow de publication du dépôt à partir d'un commit donné. Sur un poste connecté à internet, avec la CLI GitHub :

```powershell
gh attestation verify .\rv-avauth-0.1.0-windows-x64.zip --repo Panacota96/rv-avauth
gh attestation verify .\rv-avauth-0.1.0-windows-x64-setup.exe --repo Panacota96/rv-avauth
```

La sortie nomme le workflow (`.github/workflows/release.yml`) et le commit source ; notez les deux. Pour un
laboratoire isolé, vérifiez sur un poste connecté et transportez les fichiers vérifiés sur un support protégé en
écriture (la CLI GitHub peut aussi télécharger le paquet d'attestation et la racine de confiance pour des contrôles
hors ligne ; voir `gh attestation verify --help`). `SHA256SUMS` et le SBOM ne sont pas attestés.

## 4. Vérifier la signature Authenticode (versions signées)

Le workflow de publication signe `rv-avauth.exe`, `rv-avauth-gui.exe` et le programme d'installation **uniquement
lorsqu'un certificat de signature de code est configuré** pour le dépôt. Les versions sont signées avec le certificat
de signature de code **interne** de Rakvor (« Rakvor Code Signing (internal) », émis par « Rakvor Internal Code Signing
Root CA »). Ce n'est pas un certificat public : Windows ne lui fait confiance que sur les postes où la racine Rakvor
est installée (les ordinateurs portables de Rakvor, puisque l'outil est utilisé localement et n'est pas distribué).
Les auditeurs et les clients vérifient les versions avec les étapes 2–3 et peuvent inspecter la signature avec
l'empreinte de la racine ci-dessous.

Installez la racine une fois par poste Rakvor (PowerShell, en tant qu'utilisateur qui exécute l'outil ; le fichier est
`packaging/signing/rakvor-code-signing-root.cer` dans le dépôt) :

```powershell
# Vérifiez d'abord l'empreinte ; elle doit être exactement :
#   SHA-256 DC9BA1A2FCD4F0633C5214B7CCEB25BED8F3F7D9EBAF111590250CBCAA83DF60
(New-Object System.Security.Cryptography.X509Certificates.X509Certificate2 .\rakvor-code-signing-root.cer).GetCertHashString([System.Security.Cryptography.HashAlgorithmName]::SHA256)
Import-Certificate -FilePath .\rakvor-code-signing-root.cer -CertStoreLocation Cert:\CurrentUser\Root
```

Windows affiche une boîte de confirmation pour la nouvelle racine ; acceptez-la uniquement si l'empreinte correspond.
Sans la racine, `Get-AuthenticodeSignature` indique `UnknownError` (chaîne vers une racine non approuvée) et
SmartScreen peut quand même avertir au premier lancement. Vérifiez :

```powershell
Get-AuthenticodeSignature .\rv-avauth-0.1.0-windows-x64-setup.exe |
    Format-List Status, StatusMessage, SignerCertificate, TimeStamperCertificate
# après extraction du zip :
Get-AuthenticodeSignature .\rv-avauth.exe, .\rv-avauth-gui.exe | Format-Table Status, Path
```

| Statut | Signification |
| --- | --- |
| `Valid` | Signé et intact ; le signataire doit être « Rakvor Code Signing (internal) » |
| `UnknownError` | Signé, mais la racine Rakvor n'est pas installée sur ce poste (installez-la comme ci-dessus) |
| `NotSigned` | La version a été compilée sans certificat de signature : appuyez-vous sur les étapes 2–3 ; Windows SmartScreen avertira |
| `HashMismatch` / autre | Arrêtez : le fichier a été modifié après sa signature |

Avec le Windows SDK, `signtool verify /pa /v rv-avauth.exe` donne la chaîne complète.

## 5. Installer

### 5a. Zip portable

```powershell
# seulement après les étapes 2–4
Unblock-File .\rv-avauth-0.1.0-windows-x64.zip
Expand-Archive .\rv-avauth-0.1.0-windows-x64.zip -DestinationPath C:\Rakvor\tools\rv-avauth-0.1.0
cd C:\Rakvor\tools\rv-avauth-0.1.0
.\rv-avauth.exe --version
```

Gardez un dossier par version, pour pouvoir relancer une ancienne affaire avec la version exacte consignée dans son
`environment.json`. Facultatif, pour la session en cours seulement : `$env:Path += ";C:\Rakvor\tools\rv-avauth-0.1.0"`.

### 5b. Programme d'installation (par utilisateur, sans administrateur)

Double-cliquez sur `rv-avauth-X.Y.Z-windows-x64-setup.exe` (assistant en anglais, espagnol ou français). Il installe
dans `%LOCALAPPDATA%\Programs\Rakvor\RV AvAuth\`, crée un groupe *Rakvor* dans le menu Démarrer (application +
documentation) et propose deux tâches : **Add the rv-avauth command to PATH** (PATH de l'utilisateur, cochée à la
première installation) et une icône sur le bureau. Ouvrez ensuite un **nouveau** terminal pour que le PATH s'applique.

Sans intervention :

```powershell
.\rv-avauth-0.1.0-windows-x64-setup.exe /VERYSILENT /SUPPRESSMSGBOXES /NORESTART /TASKS="addtopath"
```

Le programme d'installation copie les exécutables, README, LICENSE, COMMERCIAL.md, NOTICE, CHANGELOG, `docs\` et les
scellés d'exemple (`examples\sample\evidence\`), pas les scripts de l'échantillon ni `expected_hashes.csv` (ils sont
dans le zip et dans l'arborescence des sources).

<!-- forge:domain -->

### 5c. Bibliothèques natives

Aucune. RV AvAuth se compose de deux exécutables autonomes : le hachage, les analyseurs de conteneurs multimédias
(code propre en Rust pur, sans FFmpeg ni bibliothèque de codecs), le générateur de PDF, le client RFC 3161 et le
signataire CMS y sont compilés (crates Rust pures, listées dans le SBOM), et le runtime C est lié statiquement
(`.cargo/config.toml`). Il n'y a aucune DLL à vérifier ni à garder à côté des exécutables. L'analyse multimédia
tourne dans un processus enfant du même exécutable (`rv-avauth.exe worker …`) ; les antivirus peuvent l'afficher
comme un second processus `rv-avauth.exe` pendant une exécution.
<!-- /forge:domain -->

## 6. Autotest du premier lancement et exemple

```powershell
rv-avauth --version
rv-avauth self-test
```

`self-test` affiche `PASS` pour md5, sha1, sha256, sha512, sha3-256 et blake3 (réponses connues pour `"abc"`), code
de sortie 0. Il ne teste que les implémentations d'empreinte. Lancez ensuite l'exemple synthétique, qui exerce les
analyseurs multimédias, l'isolement du processus auxiliaire, les rapports et la chaîne d'audit :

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
Résumé attendu : **22 éléments, 0 erreur, constats high 0, medium 21, low 11, info 33**, code de sortie 0 (les codes
par fichier sont listés dans `examples\sample\expected_findings.json` et dans [examples/README.md](../examples/README.md)).
La colonne SHA-256 de `hashes.csv` doit être égale à `examples\sample\expected_hashes.csv` (calculé indépendamment avec
Python) :

| Fichier | Taille | SHA-256 |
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

`run.ps1` / `run.sh` font cette comparaison eux-mêmes : ils lisent `logs\<RUN-ID>\hashes.csv` de l'outil et comparent la
taille, le SHA-256 et le MD5 de chaque fichier avec `expected_hashes.csv`, affichent
`hashes.csv matches expected_hashes.csv (22 files: size, SHA-256, MD5)` et sortent avec 3 à la moindre différence. Pour
le programme d'installation (aucun script installé), comparez le tableau ci-dessus avec `$out\logs\<RUN-ID>\hashes.csv`,
ou lancez `python tests\verify_chain.py <dossier des journaux>` depuis l'arborescence des sources, qui recalcule
l'empreinte de chaque fichier de `hashes.csv` et de chaque sortie que le journal d'audit enregistre.
<!-- /forge:domain -->

Gardez la sortie de la console et le dossier de l'exécution comme trace de cette vérification.

## 7. Usage hors ligne et sur poste isolé

Outre la vérification facultative des versions ([Vérification des versions](#vérification-des-versions)), le **seul**
accès réseau dans le code est la demande d'horodatage RFC 3161 (un HTTP POST d'une empreinte de 32 octets vers la TSA,
[src/core/src/trust.rs](../src/core/src/trust.rs)). Il n'y a ni télémétrie ni contrôle de licence.

| Pour désactiver l'horodatage | Comment |
| --- | --- |
| Une exécution de la CLI | `--no-timestamp` |
| Toutes les exécutions de la CLI sur ce poste / cette session | `$env:RV_NO_TIMESTAMP = "1"` (ou définissez-la comme variable d'environnement de l'utilisateur) |
| GUI | décochez **4. Confiance → Horodatage qualifié** avant **Lancer l'analyse** |

Une exécution hors ligne avec l'horodatage activé se termine quand même : elle journalise `timestamp_pending` et le
rapport de statistiques affiche un avertissement. Plus tard, sur une machine qui joint la TSA, lancez
`rv-avauth timestamp <dossier des journaux>` (il revérifie la chaîne, puis ajoute `timestamp_obtained`). Pour
utiliser une TSA interne ou qualifiée, passez `--tsa-url` (voir
[admissibility.md](admissibility.md#53-eidas--regulation-eu-9102014-as-amended-by-eu-20241183), en
anglais). Malgré le libellé de l'application, cet horodatage n'est qualifié au sens d'eIDAS que si l'adresse de la TSA
est celle d'un prestataire de services de confiance qualifié (QTSP) inscrit sur une liste de confiance de l'UE ;
l'adresse par défaut (DigiCert) ne l'est pas (*to be verified* : à vérifier avec un avocat). Le système d'exploitation n'impose pas la restriction réseau ; sur un
poste connecté, une règle sortante du Pare-feu Windows pour `rv-avauth.exe` / `rv-avauth-gui.exe` n'autorisant que
l'hôte de la TSA l'impose.

## 8. Compiler à partir des sources pour les auditeurs

### Chaîne d'outils

| Élément | Version |
| --- | --- |
| Rust | Fixée par [rust-toolchain.toml](../rust-toolchain.toml) : **1.97.0** avec rustfmt et clippy ; `rustup` l'installe et la sélectionne automatiquement dans l'arborescence des sources. `Cargo.toml` déclare `rust-version = "1.88"` (édition 2024) comme minimum. Pour reproduire exactement une version publiée, utilisez le compilateur consigné dans le `environment.json` de cette version → `tool.rustc` (p. ex. `rustc 1.97.0 (2d8144b78 2026-07-07)`). |
| Éditeur de liens Windows | Visual Studio 2022 Build Tools, charge de travail *Desktop development with C++* (MSVC + Windows SDK) ; cible `x86_64-pc-windows-msvc`. Le CRT statique est défini dans `.cargo/config.toml`. |
| Linux | Aucun paquet système n'est nécessaire pour compiler la CLI. |
| Facultatif | Python 3.12 avec `blake3 jsonschema pyhanko` pour les vérificateurs indépendants et les tests de confiance (`RV_TEST_PYTHON=python`). |

### Compilation

```powershell
git clone https://github.com/Panacota96/rv-avauth.git
cd rv-avauth
git checkout v0.1.0                       # l'étiquette de la version examinée
rustc --version                           # doit afficher la 1.97.0 fixée
cargo build --release --locked -p rv-avauth-cli -p rv-avauth-gui
.\target\release\rv-avauth.exe self-test
.\examples\sample\run.ps1 -Bin .\target\release\rv-avauth.exe
cargo test --workspace --locked            # tests unitaires + d'intégration (les tests de confiance sont ignorés sans pyhanko)
```

```bash
# Linux
cargo build --release --locked -p rv-avauth-cli
target/release/rv-avauth self-test && examples/sample/run.sh target/release/rv-avauth
python3 tests/verify_chain.py examples/sample/out/logs/$(ls examples/sample/out/logs | tail -n 1)
# entre profils : un dossier d'affaire écrit par le profil Python doit se vérifier avec cette version
python3 tests/golden/unpack.py tests/golden/case-by-python.zip.b64 /tmp/golden
target/release/rv-avauth verify-case /tmp/golden/CASE-GOLDEN
```

`--locked` refuse de compiler si `Cargo.lock` devait changer : l'ensemble des dépendances est donc celui listé dans
`environment.json` → `dependencies` et dans `sbom.cdx.json`. La version du produit vient de `version.txt` ; les
versions des crates dans `Cargo.toml` restent fixes, si bien qu'une version publiée ne modifie jamais le fichier de
verrouillage.

### Reproduire les empreintes d'une version

Soyez précis sur ce qui peut ou non correspondre bit à bit dans cette version (lacune G22) :

| Artefact | Identique bit à bit à la version publiée ? | Comment le vérifier |
| --- | --- | --- |
| Fichiers de `docs/`, `examples/` | Oui (depuis git ; fins de ligne LF sauf `*.ps1`, `*.iss`) | `git ls-files` + `Get-FileHash` face au zip extrait |
| `rv-avauth.exe`, `rv-avauth-gui.exe` | **Non garanti** : les chemins ne sont pas réécrits et l'en-tête PE porte des données de l'édition de liens. Le compilateur est celui fixé dans `rust-toolchain.toml` (les deux workflows lancent `rustup toolchain install`, qui lit ce fichier ; confirmez avec `environment.json` → `tool.rustc` d'une exécution de la version) | L'attestation de provenance (étape 3) lie le binaire publié au workflow et au commit ; comparez ensuite le comportement (ci-dessous) |
| zip, programme d'installation | Non (horodatages de l'archive) | Attestation (étape 3) |

**Équivalence fonctionnelle** : lancez l'exemple avec le binaire publié et avec votre compilation, puis comparez les
empreintes et les constats de chaque élément :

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

Le même script compare cette compilation avec le profil Python de l'outil (mesuré identique sur l'exemple).

## 9. Emplacement des fichiers

| Quoi | Emplacement |
| --- | --- |
| Programme (installation) | `%LOCALAPPDATA%\Programs\Rakvor\RV AvAuth\` (`rv-avauth.exe`, `rv-avauth-gui.exe`, `docs\`, `examples\sample\evidence\`, `unins000.exe`) |
| Programme (portable) | le dossier que vous avez extrait |
| Entrée du PATH (tâche du programme d'installation) | variable d'environnement de l'utilisateur `Path` (`HKCU\Environment`) |
| Sorties des exécutions | `--out` (par défaut `.\rakvor-out` **relatif au dossier courant**) : `logs\<RUN-ID>\`, `reports\<RUN-ID>\`. Avec `--case-dir` : `<CASE>\runs\rv-avauth\<RUN-ID>\`. La GUI utilise son champ *Dossier de sortie* (ou le dossier de l'affaire) |
| Dossier de l'affaire | là où vous le créez avec `--case-dir` (`case.json`, `case-log.jsonl`, `evidence\`, `runs\`) |
| Réglages de la GUI | non conservés : chaque lancement repart des valeurs par défaut ; chaque modification faite avant une exécution est consignée dans le journal d'audit de cette exécution (`ui_*`) |
| Certificat de signature | là où vous le gardez ; seuls son chemin, son sujet et son empreinte SHA-256 sont journalisés, jamais le mot de passe |
| Données locales, caches, fichiers temporaires | aucun |

## 10. Désinstaller

- **Programme d'installation :** *Paramètres → Applications → Applications installées → RV AvAuth → Désinstaller*,
  ou lancez `"%LOCALAPPDATA%\Programs\Rakvor\RV AvAuth\unins000.exe"`. Il supprime les fichiers installés et les
  raccourcis. **L'entrée du PATH de l'utilisateur n'est pas supprimée** dans cette version ; supprimez-la avec :

  ```powershell
  $dir = "$env:LOCALAPPDATA\Programs\Rakvor\RV AvAuth"
  $p = [Environment]::GetEnvironmentVariable("Path", "User").Split(";") | Where-Object { $_ -and $_ -ne $dir }
  [Environment]::SetEnvironmentVariable("Path", ($p -join ";"), "User")
  ```

- **Portable :** supprimez le dossier.
- **Conservés volontairement** (dans les deux cas) : les sorties des exécutions et les dossiers d'affaire (pièces de
  l'affaire). Gardez le zip de la version et `SHA256SUMS` de chaque version utilisée dans une affaire, pour pouvoir la
  relancer.

## 11. Dépannage de l'installation

| Symptôme | Cause et solution |
| --- | --- |
| SmartScreen « Windows a protégé votre ordinateur » (éditeur inconnu) | SmartScreen juge un fichier sur la **réputation** d'un certificat de confiance publique ; la racine interne Rakvor n'en est pas un, donc l'avertissement apparaît même lorsque la signature est `Valid` (et toujours quand elle est `NotSigned`). Uniquement après réussite des étapes 2–4 : *Informations complémentaires → Exécuter quand même*, ou retirez d'abord la marque de fichier téléchargé avec `Unblock-File .\<fichier>` (sur le zip, **avant** de l'extraire). L'avertissement ne disparaît définitivement qu'avec un certificat public (voir `docs/release-process.md` §5). |
| `rv-avauth` n'est pas reconnu | La tâche PATH n'a pas été choisie, ou le terminal a été ouvert avant l'installation : ouvrez un nouveau terminal ou utilisez le chemin complet. |
| `self-test` affiche `FAIL` | N'utilisez pas cette compilation pour des éléments de preuve ; retéléchargez et refaites les étapes 2–4. |
| Le résumé de l'échantillon diffère de l'étape 6 | Mauvaise version ou fichiers de l'échantillon modifiés ; comparez `environment.json` avec les notes de version et les empreintes de l'échantillon avec `expected_hashes.csv`. |
| Fenêtre de la GUI vide ou très lente sur une machine virtuelle | Sans pilote GPU, le rendu logiciel est utilisé ; donnez plus de CPU à la machine virtuelle. |
| La compilation à partir des sources télécharge un autre compilateur | C'est attendu : rustup installe la 1.97.0 fixée dans `rust-toolchain.toml`. Hors ligne, installez-la au préalable (`rustup toolchain install 1.97.0 --profile minimal`). |

## Vérification des versions

Une version plus récente est-elle publiée ? L'outil peut vous le dire ; il ne se met jamais à jour tout seul.

| | |
| --- | --- |
| Quand | L'application de bureau vérifie une fois au démarrage, en arrière-plan (un bandeau avec la page de la version n'apparaît que lorsqu'une version plus récente existe). La CLI ne vérifie qu'avec `rv-avauth update-check` (`--json` pour les scripts ; sortie 0 = dernière, 3 = version plus récente, 1 = vérification impossible). Aucune autre commande ne contacte le réseau pour cela. RV Hub vérifie chaque outil qu'il liste. |
| Ce qui est envoyé | Un HTTPS GET de `https://github.com/Panacota96/rv-avauth/releases/latest` (la redirection est lue, pas suivie) avec `User-Agent: rv-avauth/<version>` et aucun autre en-tête, cookie ni paramètre : rien sur l'affaire, les éléments, l'expert ou le poste. |
| Ce que cela fait | Cela nomme la version plus récente et sa page. Rien n'est jamais téléchargé ni installé : téléchargez la version et vérifiez-la (`SHA256SUMS`, chaîne Authenticode jusqu'à la racine Rakvor) comme dans [Vérifier le téléchargement](#2-vérifier-le-téléchargement) avant usage. |
| Audit | La vérification ne fait pas partie d'une exécution et n'est inscrite dans aucun journal d'audit ; une vérification en échec ou lente (hors ligne, délai de 5 s) ne bloque jamais l'outil. |
| La désactiver | `RV_NO_UPDATE_CHECK=1` (toute valeur sauf vide ou `0`), ou le fichier `update-check-off` dans `%APPDATA%\Rakvor` (écrit par le réglage de RV Hub) : désactivée pour chaque outil Rakvor de ce poste. |
| Code | [src/core/src/update.rs](../src/core/src/update.rs) (partagé, identique octet pour octet, par chaque outil Rakvor) |
