> La version de référence est la version anglaise ([usage.md](usage.md)) ; cette traduction la suit.

# Utiliser RV AvAuth sur une affaire

Cette page parcourt une mission de bout en bout : enregistrer les scellés avec l'outil d'enregistrement, analyser les
fichiers audio et vidéo avec RV AvAuth, lire les sorties, tout vérifier et décider quoi contrôler ensuite. Les six
tâches courantes en bref, chaque bouton et les codes de sortie : [quick-guide.fr.md](quick-guide.fr.md). Le détail des
commandes est dans [usage-cli.md](usage-cli.md) (généré depuis le binaire) ; la fenêtre est décrite dans
[usage-gui.fr.md](usage-gui.fr.md) ; ce que signifie chaque contrôle est dans [theory.md](theory.md).

```mermaid
sequenceDiagram
    autonumber
    actor X as Examiner
    participant H as rv-hashinv (intake)
    participant A as rv-avauth (analysis)
    participant W as worker process
    participant C as Case folder
    X->>H: scan --case-dir CASE --case ID -i E:\export -r
    H->>C: case.json, registry.json (E0001…), case-log.jsonl
    X->>A: analyze --case-dir CASE [--reference ref.MOV]
    A->>C: verify case log + registry, run_started
    loop every registered item
        A->>A: hash (read 1), compare with the registry
        A->>W: media analysis (time and memory limits)
        W->>W: re-hash (read 2), bounded parse, signals
        W-->>A: findings, structure.json, metadata.json
    end
    A->>C: runs/rv-avauth/RUN-ID/{logs,reports}, run_finished
    X->>A: verify-case CASE · verify-log runs/rv-avauth/RUN-ID/logs
```

Un chemin sur un partage réseau a été écrit par la personne qui a créé l'affaire : aucun outil ne l'ouvre de lui-même.
`verify-case` le nomme et ne l'ouvre qu'avec `--allow-network-paths`. Une exécution qui prend ses éléments dans le
registre s'arrête et indique lequel est concerné : ajoutez ce fichier, ou son dossier, aux entrées. `verify-log` sans
`--tsa-ca` affiche `truncation not excluded`, car n'importe qui peut créer un horodatage.

## 1. Avant de commencer

- Travaillez sur une **copie vérifiée** (image ou export avec bloqueur d'écriture), jamais sur le support original.
  RV AvAuth ouvre les fichiers en lecture seule et compare leurs dates de modification avant et après, mais il ne peut
  pas protéger un support sur lequel un autre programme écrit.
- Lancez `rv-avauth self-test` une fois par poste et par version (test à réponse connue de chaque algorithme
  d'empreinte).
- Si un appareil ou une application est revendiqué (par exemple « enregistré avec l'application caméra du
  téléphone »), obtenez un **fichier de référence** du même modèle, de la même version de l'application et des mêmes
  réglages d'enregistrement, fait par vous ou de provenance documentée. Gardez-le avec les notes de l'affaire : son
  SHA-256 est noté dans chaque rapport qui l'a utilisé.

## 2. Enregistrement : enregistrer les scellés

L'outil d'enregistrement (rv-hashinv) crée le dossier de l'affaire et donne à chaque fichier un identifiant de scellé.
RV AvAuth n'écrit jamais le registre.

```powershell
rv-hashinv scan --case-dir D:\cases\CASE-2026-014 --case CASE-2026-014 --jurisdiction co `
    -i E:\export -r --hash sha256,md5
```

Sans dossier d'affaire, RV AvAuth fonctionne aussi seul avec `--out DIR` (sans comparaison avec le registre).

## 3. Analyser

```powershell
# Every registered item, Spanish and English reports, with a reference from the claimed phone
rv-avauth analyze --case-dir D:\cases\CASE-2026-014 --lang es,en --reference D:\refs\IMG_0040.MOV

# Some items only
rv-avauth analyze --case-dir D:\cases\CASE-2026-014 --evidence E0003,E0007

# Standalone, a folder, machine-readable progress
rv-avauth analyze -i E:\audio -r --out D:\work\avauth --progress jsonl > events.jsonl

# Long recordings on slow storage: more time and memory per worker
rv-avauth analyze -i E:\video -r --worker-timeout 900 --worker-memory 2048
```

Dans la GUI : ajoutez les fichiers ou remplissez **Dossier de l'affaire**, choisissez les algorithmes d'empreinte et la
langue des rapports, réglez éventuellement **5. Analyse multimédia → Fichier de référence**, appuyez sur **Lancer
l'analyse**, puis sur **Ouvrir le rapport**.

La ligne de résumé montre l'identifiant de l'exécution, les décomptes par gravité et l'emplacement des rapports et des
journaux. Le code de sortie 0 signifie aucun constat de gravité haute ; 3 signifie au moins un (par exemple un fichier
dont l'analyse n'a pas pu aboutir, ou un fichier qui diffère du registre).

## 4. Lire les sorties

| Fichier | À lire pour |
| --- | --- |
| `reports/<RUN-ID>/statistics.<lang>.html` | L'exécution : éléments, constats par gravité et par code, éléments par conteneur, doublons, vérification de l'affaire, horodatage |
| `items/<NNNNN>-<name>/technical.<lang>.html` / `.pdf` | Un fichier en profondeur : empreintes, constats (montre / ne prouve pas), analyse multimédia (vue du conteneur, flux, heures, durées, encodeurs, appareil revendiqué, balises, anomalies, arbre de structure, tableau de référence), fichiers écrits, entrées d'audit, limites |
| `items/…/summary.<lang>.html` | Le même fichier en langage simple pour le client |
| `items/…/custody.<es|fr|en>.html` | Formulaire de chaîne de garde (Colombie ou France, plus anglais) |
| `items/…/structure.json` | Le modèle analysé complet, avec les décalages en octets (à ouvrir à côté d'un éditeur hexadécimal) |
| `items/…/metadata.json` | Chaque balise, chaîne d'encodeur, champ d'appareil et heure lus |
| `items/…/reference-comparison.json` | Les deux empreintes structurelles et la comparaison aspect par aspect (`--reference`) |
| `logs/<RUN-ID>/audit.jsonl` | Chaque action, chaînée par empreinte ; `hashes.csv` est le registre des empreintes |

## 5. D'un constat au contrôle suivant

| Constat | Contrôle suivant | Ne pas conclure |
| --- | --- | --- |
| `EDITING_SOFTWARE_TRACE`, `ONLINE_CONVERTER_TRACE` | Demander comment le fichier a été obtenu ; chercher le fichier de première génération sur l'appareil ; comparer avec une référence | Que le contenu ait été modifié |
| `TRANSCODER_TRACE` (FFmpeg/Lavf) | Quelle application ou quel service a remis le fichier (beaucoup intègrent FFmpeg) | Que quelqu'un ait utilisé FFmpeg exprès |
| `ENCODER_CONFLICTS_WITH_DEVICE_CLAIM` | Obtenir l'original depuis l'appareil ; comparer avec une référence de l'appareil revendiqué | Que l'appareil revendiqué soit faux |
| `MEDIA_TIMES_INCONSISTENT`, `MEDIA_MODIFIED_AFTER_CREATION`, `TAG_TIME_DIFFERS_FROM_HEADER` | Horloge et fuseau horaire de l'appareil ; le logiciel qui a enregistré le fichier en dernier | Quelle date est la vraie |
| `DURATION_MISMATCH`, `TRUNCATED_STREAM` | Si l'enregistrement ou la copie a été interrompu ; écouter la fin du fichier | Où du contenu a été retiré |
| `TRAILING_DATA` | Extraire et examiner les octets en trop (décalage dans le constat et dans `structure.json`) | Ce que sont les octets ou qui les a ajoutés |
| `FRAME_SYNC_GAPS`, `STREAM_PARAMETERS_CHANGE`, `OGG_*` | Écouter autour des décalages ; examiner avec un second outil | Que deux enregistrements aient été raboutés |
| `REFERENCE_DIFFERS` | Que la référence corresponde vraiment au modèle, à la version de l'application et aux réglages | Que le scellé ne vienne pas de l'appareil |
| `PARSER_FAILED` | Relancer avec `--worker-timeout` / `--worker-memory` plus élevés ; examiner à la main | Que le fichier soit malveillant ou manipulé |
| `EVIDENCE_HASH_MISMATCH_WITH_CASE` | Quelle copie a été enregistrée ; intégrité du stockage | Qui a modifié le fichier |

L'absence de tout constat **n'est pas** une preuve d'authenticité : lisez les limites imprimées sur chaque rapport (pas
d'ENF, pas d'analyse de contenu ni de locuteur, les métadonnées peuvent être falsifiées ou supprimées, couverture
limitée des conteneurs).

## 6. Vérifier

```powershell
rv-avauth verify-log D:\cases\CASE-2026-014\runs\rv-avauth\<RUN-ID>\logs        # chain, timestamps, outputs
rv-avauth verify-case D:\cases\CASE-2026-014 --rehash                            # whole case, re-hash evidence
python tests\verify_chain.py D:\cases\CASE-2026-014\runs\rv-avauth\<RUN-ID>\logs   # independent verifier
```

## 7. RV Hub et scripts

`rv-avauth describe --json` (masqué dans la liste des commandes) affiche ce qu'est l'outil et comment le lancer (schéma
`rakvor.describe/1`) : rôle `analysis`, verbe principal `analyze`, les extensions et signatures de contenu acceptées
(MP4/MOV/M4A/3GP, WAV, Ogg, MP3), les exécutables et les codes de sortie. RV Hub le lit pour suggérer l'outil pour un
fichier et lance la GUI sur une affaire avec `rv-avauth-gui.exe --case-dir <CASE> [FILES...]`.

| Champ | Valeur |
| --- | --- |
| `role` | `analysis` : vérifie chaque élément par rapport au registre de l'affaire |
| `main_verb` | `analyze` : la commande qui fait le travail principal |
| `accepts` | extensions multimédias et signatures ISO BMFF, RIFF/WAVE, RF64, Ogg et ID3 |

## 8. Dépannage

| Code de sortie / symptôme | Signification | Que faire |
| --- | --- | --- |
| 1 | Fichier d'entrée ou de référence introuvable, sortie impossible à écrire, journal de l'affaire verrouillé, mot de passe du certificat faux | Lisez la ligne d'erreur et le journal d'audit |
| 2 | Erreur d'utilisation (option inconnue, trois algorithmes d'empreinte, langue inconnue, mauvais identifiant d'affaire ou de scellé) | `rv-avauth analyze --help` |
| 3 | Terminé avec un constat haut, ou un dossier d'affaire cassé (rien n'est écrit) | Ouvrez le rapport statistique ; pour une affaire cassée lancez `verify-case` |
| 130 | Annulé avec Ctrl+C | Les rapports partiels et `run_cancelled` sont dans le journal |
| `PARSER_FAILED` motif `timeout` | Le processus auxiliaire a atteint `--worker-timeout` | Augmentez la limite ; les très longs MP3/Ogg sont parcourus trame par trame |
| `PARSER_FAILED` motif `memory_limit` | Le processus auxiliaire a atteint `--worker-memory` | Augmentez la limite |
| `timestamp: pending` | La TSA était injoignable | `rv-avauth timestamp <LOG>` plus tard |
| Un second processus `rv-avauth.exe` pendant une exécution | Le processus auxiliaire isolé d'analyse multimédia | C'est attendu |
