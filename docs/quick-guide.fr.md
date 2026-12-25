> La version de référence est la version anglaise ([quick-guide.md](quick-guide.md)) ; cette traduction la suit.

# Guide rapide

RV AvAuth cherche des signaux indiquant qu'un fichier audio ou vidéo (MP4/MOV/M4A/3GP, WAV, Ogg/Opus, MP3) a été
modifié, réencodé ou réempaqueté après son enregistrement. Il ouvre chaque fichier en lecture seule, calcule son
empreinte, examine son conteneur dans un processus auxiliaire isolé (structure, traces d'encodeurs, heures, durées et,
au besoin, comparaison avec un fichier de référence) et écrit par fichier une revue technique, un résumé pour le
client et un formulaire de chaîne de garde, ainsi qu'un rapport statistique et un journal d'audit chaîné par
empreinte. Il rapporte des **signaux, pas des verdicts** : chaque constat dit ce qu'il montre et ce qu'il ne prouve
pas. Un fichier sans constat n'est pas prouvé authentique, et un constat ne prouve pas une modification ; aucune
analyse ENF, de contenu ni de locuteur n'est faite. Cette page couvre les six tâches courantes. Le guide complet est
[usage.fr.md](usage.fr.md), et chaque option est dans [usage-cli.md](usage-cli.md).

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

## Deux façons de l'utiliser

| Mode | Programme | Quand l'utiliser |
| --- | --- | --- |
| Application de bureau (GUI) | `rv-avauth-gui.exe` (menu Démarrer : *RV AvAuth*) | Windows 10/11. Vous ajoutez les fichiers ou un dossier d'affaire, choisissez les réglages, appuyez sur **Lancer l'analyse**, puis sur **Ouvrir le rapport**. |
| Ligne de commande (CLI) | `rv-avauth.exe` | Scripts, traitements par lots et commandes de vérification (`verify-log`, `verify-case`, `timestamp`). |

Les deux utilisent le même moteur. Avec les mêmes fichiers et réglages, ils donnent les mêmes empreintes et les mêmes
constats.

## Application de bureau : ce que fait chaque bouton

Rien n'est écrit sur le disque avant que vous appuyiez sur **Lancer l'analyse**. Chaque modification faite avant est
gardée en mémoire, puis écrite dans le journal d'audit de l'exécution sous forme d'entrée `ui_*` au démarrage.

| Bouton ou case | Ce qu'il fait | Ce qu'il écrit |
| --- | --- | --- |
| **Ajouter des fichiers…** et **Ajouter un dossier…** (section *1. Éléments de preuve*, ou glissez des fichiers sur la fenêtre) | Ajoutent des enregistrements ou des dossiers entiers à la liste. | `ui_input_added` |
| **Ajouter le chemin** (ou Entrée dans le champ de chemin) | Ajoute un chemin saisi ou collé. | `ui_input_added` |
| **x** (à côté d'une entrée) | Retire cette entrée de la liste. | `ui_input_removed` |
| **Inclure les sous-dossiers** | Activé par défaut : les dossiers sont lus avec leurs sous-dossiers. | `ui_recursive_changed` |
| **Parcourir…** à côté de **Dossier de l'affaire** | Choisit un dossier d'affaire partagé (registre écrit par rv-hashinv). Chaque élément est alors vérifié par rapport au registre ; sans fichier ajouté, chaque élément enregistré est examiné. Le dossier de sortie devient `<case>/runs/rv-avauth/<RUN-ID>`. | `ui_case_dir_changed` |
| Cases des algorithmes (section *2. Algorithmes d'empreinte (1 ou 2)*) | Un ou deux parmi md5, sha1, sha256, sha512, sha3-256, blake3 (sha256 par défaut). | `ui_hash_selection_changed` |
| **Langue des rapports**, **Parcourir…** à côté de **Dossier de sortie**, **Expert**, **Référence du dossier** (section *3. Rapports*) | English, Español, Français ou les trois ; où l'exécution est écrite (`rakvor-out` par défaut) ; le nom de l'expert (par défaut : votre utilisateur Windows) ; une référence facultative. | `ui_language_changed` ; le dossier de sortie dans `environment.json`, l'expert dans chaque entrée d'audit, la référence dans les rapports |
| **Fiche de possession** (section *4. Confiance*) | Colombie ou France (plus anglais). | `ui_jurisdiction_changed` |
| **Horodatage de confiance** : **Le demander (n'envoie qu'une empreinte au serveur)** (case) et **Adresse de la TSA** | Activé par défaut. Demande à l'autorité RFC 3161 de cette adresse d'horodater le journal d'audit. Ce jeton n'est qualifié eIDAS qu'avec un prestataire qualifié (voir la tâche 6). | `ui_timestamp_changed` |
| **Parcourir…** à côté de **Certificat de signature (.p12/.pfx)** | Choisit votre certificat. Chaque PDF est alors signé avec lui. Saisissez le **Mot de passe du certificat** dans le champ en dessous. Le mot de passe reste en mémoire seulement et n'est jamais journalisé. | `ui_signing_certificate_changed` (le chemin seulement) |
| **Parcourir…** à côté de **Fichier de référence** (section *5. Analyse multimédia*) | Un fichier dont on sait qu'il vient de l'appareil ou de l'application revendiqués (même modèle, version de l'application et réglages) ; chaque élément multimédia est comparé avec lui. | `ui_reference_changed` |
| **Limite de temps par fichier** | 60, 120 (par défaut), 600 ou 1800 s pour le processus auxiliaire isolé. | `ui_worker_timeout_changed` |
| **Lancer l'analyse** | Lance l'exécution avec les réglages affichés. | `ui_start_clicked`, puis toute l'exécution (voir [Où vont les sorties](#où-vont-les-sorties)) |
| **Annuler** | S'arrête après le fichier en cours et écrit des rapports partiels. | `item_cancelled`, `run_cancelled` |
| **Ouvrir le rapport** | Ouvre le rapport statistique (`statistics.<LANG>.html`) de l'exécution terminée. | Rien |
| **Ouvrir le dossier des journaux** | Ouvre le dossier des journaux de l'exécution. | Rien |

Le sélecteur **Langue de l'interface** (en haut à droite) est enregistré comme `ui_interface_language_changed`. Quand
RV Hub ouvre l'application sur un dossier d'affaire, le journal commence par `ui_case_dir_from_launcher`.

## Aide dans l'application

**Mode d'emploi** ouvre l'aide. Sélectionnez **Fermer** ou appuyez sur Échap pour revenir au formulaire. Sélectionnez **Ouvrir le guide** pour ouvrir le guide rapide installé.

<!-- help:begin (generated from i18n help data: do not edit by hand) -->

### RV AvAuth

Recherche des signaux indiquant qu'un enregistrement audio ou vidéo (MP4/MOV/M4A/3GP, WAV, Ogg/Opus, MP3) a été modifié, réencodé ou réempaqueté après son enregistrement. L'empreinte de chaque fichier est calculée, puis le conteneur de chaque fichier multimédia est examiné en lecture seule dans un processus de travail isolé, avec une comparaison facultative à un fichier de référence. Aucune analyse ENF, de contenu ni de locuteur n'est faite. Dans un dossier d'affaire, chaque fichier est aussi comparé au registre de l'affaire, que cette application lit seulement.

1. Ajoutez des fichiers ou des dossiers à l'aide des sélecteurs Windows, saisissez un chemin et appuyez sur Entrée ou sur Ajouter le chemin, ou déposez des fichiers dans la fenêtre.
2. Pour travailler dans une affaire, renseignez Dossier de l'affaire. Renseignez Référence du dossier pour créer une affaire. Si l'affaire existe déjà et que la liste est vide, l'application analyse les chemins du registre.
3. Sélectionnez un ou deux algorithmes de hachage, puis vérifiez Langue des rapports, Dossier de sortie, Expert et Référence du dossier.
4. Choisissez la Fiche de possession et réglez l'Horodatage de confiance. Pour demander la signature des PDF, sélectionnez un fichier PKCS#12 et saisissez son mot de passe s'il en a un.
5. Si vous le souhaitez, choisissez un fichier de référence provenant de l'appareil ou de l'application déclarés, ainsi que la limite de temps par fichier.
6. Cliquez sur Lancer l'analyse. Suivez la progression, puis consultez Résultats par fichier, le rapport statistique et les avertissements. Annuler demande l'arrêt de l'analyse et l'application produit des rapports partiels si elle termine l'écriture des résultats.

| Champ (tel qu'affiché) | Ce qu'il signifie | Obligatoire ? | Quoi saisir | Invalide si |
| --- | --- | --- | --- | --- |
| **Langue de l'interface** | Change la langue de la fenêtre et de l'aide, indépendamment de celle des rapports. | Facultatif (par défaut : English) | Choisissez English, Español ou Français. | - |
| **1. Éléments de preuve** | Fichiers et dossiers à analyser. Si un dossier d'affaire est renseigné et que la liste est vide, l'application utilise les chemins du registre. | Obligatoire | Ajoutez des fichiers ou des dossiers à la liste, ou renseignez un dossier d'affaire. | Sans dossier d'affaire, une liste vide désactive Lancer l'analyse. Si le registre de l'affaire est vide, ajoutez au moins un élément. Un chemin inaccessible ou non pris en charge provoque une erreur à la collecte des entrées. |
| **Ajouter des fichiers…** | Ajoute les fichiers sélectionnés à la liste des éléments. | Bouton | Sous Windows, choisissez un ou plusieurs fichiers dans le sélecteur. | - |
| **Ajouter un dossier…** | Ajoute le dossier sélectionné à la liste des éléments. | Bouton | Sous Windows, choisissez un dossier dans le sélecteur. | - |
| **…ou saisissez / collez un chemin puis Entrée** | Permet de saisir ou de coller le chemin d'un fichier ou d'un dossier. | Facultatif (par défaut : Vide) | Saisissez un chemin, puis appuyez sur Entrée ou cliquez sur Ajouter le chemin. | - |
| **Ajouter le chemin** | Ajoute le chemin saisi à la liste des éléments. | Bouton | Cliquez après avoir saisi un chemin. Si le champ est vide, le bouton est sans effet. | - |
| **x** | Retire une entrée de la liste sans supprimer le fichier ni le dossier. | Bouton | Cliquez sur le x à côté de l'entrée. | - |
| **Inclure les sous-dossiers** | Inclut les sous-dossiers lors de la collecte des fichiers dans un dossier d'entrée. | Facultatif (par défaut : Cochée) | Cochez la case pour inclure les sous-dossiers. Décochez-la pour vous limiter aux fichiers du premier niveau. | - |
| **Dossier de l'affaire** | Rattache l'exécution à une affaire et fixe l'emplacement de sortie. Chaque fichier est comparé au registre de l'affaire. RV Hub peut renseigner ce champ. | Facultatif (par défaut : Vide) | Saisissez un chemin et quittez le champ pour l'appliquer, ou utilisez Parcourir sous Windows. Pour une nouvelle affaire, renseignez aussi Référence du dossier. | Une nouvelle affaire exige un identifiant. Une affaire existante est refusée si son journal ou son registre est invalide, ou si l'identifiant saisi diffère de celui enregistré. |
| **Parcourir…** | Ouvre le sélecteur du dossier d'affaire. | Bouton | Sous Windows, sélectionnez un dossier. | - |
| **2. Algorithmes d'empreinte (1 ou 2)** | Définit les empreintes à calculer pour chaque fichier. Dans une affaire, l'application peut ajouter ou remplacer un algorithme pour comparer les empreintes avec celles du registre. | Obligatoire | Sélectionnez un ou deux algorithmes. La case sha256 est cochée au démarrage. | La dernière case cochée ne peut pas être décochée. Lorsque deux cases sont cochées, les autres sont désactivées. |
| **md5** | Calcule l'empreinte md5 de chaque fichier. | Facultatif (par défaut : Décochée) | Cochez ou décochez la case dans la limite d'un ou deux algorithmes. | - |
| **sha1** | Calcule l'empreinte sha1 de chaque fichier. | Facultatif (par défaut : Décochée) | Cochez ou décochez la case dans la limite d'un ou deux algorithmes. | - |
| **sha256** | Calcule l'empreinte sha256 de chaque fichier. | Facultatif (par défaut : Cochée) | Cochez ou décochez la case dans la limite d'un ou deux algorithmes. | - |
| **sha512** | Calcule l'empreinte sha512 de chaque fichier. | Facultatif (par défaut : Décochée) | Cochez ou décochez la case dans la limite d'un ou deux algorithmes. | - |
| **sha3-256** | Calcule l'empreinte sha3-256 de chaque fichier. | Facultatif (par défaut : Décochée) | Cochez ou décochez la case dans la limite d'un ou deux algorithmes. | - |
| **blake3** | Calcule l'empreinte blake3 de chaque fichier. | Facultatif (par défaut : Décochée) | Cochez ou décochez la case dans la limite d'un ou deux algorithmes. | - |
| **Langue des rapports** | Détermine les langues des statistiques, des analyses techniques et des synthèses. La fiche de chaîne de conservation suit la juridiction. | Facultatif (par défaut : La langue de l'interface) | Choisissez English, Español, Français ou Les trois (EN + ES + FR). | - |
| **Dossier de sortie** | Indique où écrire les journaux et les rapports. Si un dossier d'affaire est renseigné, l'application remplit et verrouille ce champ. | Obligatoire | Sans affaire, saisissez ou sélectionnez un dossier accessible en écriture. La valeur initiale est rakvor-out. | Sans dossier d'affaire, un chemin vide désactive Lancer l'analyse. Un dossier situé dans un dossier de preuves est refusé avant toute écriture. L'exécution échoue si le dossier n'est pas accessible en écriture. |
| **Parcourir…** | Ouvre le sélecteur du dossier de sortie pour une exécution hors affaire. | Bouton | Sous Windows, sélectionnez un dossier. Le bouton est masqué lorsqu'un dossier d'affaire est renseigné. | - |
| **Expert** | Identifie l'expert dans le journal d'audit et les rapports. | Facultatif (par défaut : Nom d'utilisateur du système) | Saisissez un nom. Si le champ est vide, l'application reprend le nom d'utilisateur du système. | - |
| **Référence du dossier** | Ajoute la référence de l'affaire aux rapports. Pour une nouvelle affaire, elle est enregistrée dans case.json. | Facultatif (par défaut : Vide (nécessaire uniquement pour créer une affaire)) | Saisissez un identifiant pour créer une affaire. Une affaire existante fournit son identifiant enregistré et refuse un identifiant différent. | Une nouvelle affaire est refusée sans identifiant. Une affaire existante est refusée si l'identifiant saisi diffère de celui enregistré. |
| **Fiche de possession** | Sélectionne la fiche de chaîne de conservation. Pour la Colombie, elle est produite en espagnol et en anglais. Pour la France, elle est produite en français et en anglais. Une affaire existante utilise sa juridiction enregistrée. | Facultatif (par défaut : Colombie (Fiscalía)) | Choisissez Colombie (Fiscalía) ou France (scellé). | - |
| **Horodatage de confiance** | Contacte le serveur de l'adresse de la TSA et demande un horodatage RFC 3161 de la dernière empreinte de la chaîne d'audit (seule une empreinte est envoyée), après les rapports par élément et avant le rapport statistique. | Facultatif (par défaut : Cochée) | Cochez la case pour demander l'horodatage. Décochez-la pour omettre la requête. | - |
| **Adresse de la TSA** | Indique l'adresse à laquelle envoyer la requête d'horodatage. En cas d'échec de la requête, l'horodatage reste en attente et l'exécution peut se poursuivre. | Facultatif (par défaut : http://timestamp.digicert.com) | Saisissez l'adresse HTTP ou HTTPS d'une autorité d'horodatage. Si l'horodatage est coché, une adresse vide désactive Lancer l'analyse ; un schéma non pris en charge laisse l'horodatage en attente. Le champ est modifiable si l'horodatage est activé. | - |
| **Certificat de signature (.p12/.pfx)** | Désigne le fichier PKCS#12 à utiliser pour signer les PDF générés. Le fichier doit contenir une clé privée RSA. | Facultatif (par défaut : Vide (PDF non signés)) | Saisissez le chemin du fichier ou utilisez Parcourir sous Windows. L'application refuse un chemin qui ne mène pas à un fichier. | - |
| **Parcourir…** | Ouvre le sélecteur du fichier de signature PKCS#12. | Bouton | Sous Windows, sélectionnez un fichier .p12 ou .pfx. | - |
| **Mot de passe du certificat** | Permet d'ouvrir le fichier PKCS#12. Le mot de passe reste en mémoire et ne figure jamais dans les journaux. | Facultatif (par défaut : Vide) | Saisissez le mot de passe du fichier s'il en a un. L'exécution échoue si le fichier ne peut pas être ouvert. | - |
| **Fichier de référence** | Un fichier provenant de façon certaine de l'appareil ou de l'application déclarés (même modèle, même version de l'application et mêmes réglages). La comparaison exige que les deux fichiers puissent être analysés et leurs conteneurs reconnus. REFERENCE_CONSISTENT et REFERENCE_DIFFERS sont des signaux, pas des preuves. Lors du contrôle de la référence, son chemin est consigné. Son SHA-256 est indisponible si le hachage ou la lecture de la référence échoue. | Facultatif (par défaut : Vide (pas de comparaison)) | Saisissez le chemin et quittez le champ, ou utilisez Parcourir sous Windows. Laissez-le vide pour ne pas faire de comparaison. | Lancer l'analyse est refusé si le chemin ne mène pas à un fichier. Si la pièce ne peut pas être analysée ou si son conteneur est inconnu, la référence n'est pas contrôlée. Sinon, une référence illisible ou non prise en charge produit le constat REFERENCE_UNREADABLE et la comparaison est omise. |
| **Parcourir…** | Ouvre le sélecteur du fichier de référence. | Bouton | Sous Windows, sélectionnez un fichier mp4, m4a, m4v, mov, 3gp, wav, ogg, opus ou mp3. | - |
| **Limite de temps par fichier** | Définit le temps que le processus de travail isolé peut consacrer à un fichier multimédia. Si la limite est atteinte, le processus est arrêté, le fichier reçoit le constat PARSER_FAILED (élevé) et l'exécution continue avec le fichier suivant. | Facultatif (par défaut : 120 s) | Choisissez 60 s, 120 s, 600 s ou 1800 s. Augmentez-la pour les enregistrements longs ou un stockage lent. | - |
| **Lancer l'analyse** | Lance l'analyse. La liste des éléments et les paramètres de l'exécution sont verrouillés pendant le traitement. | Bouton | Cliquez après avoir renseigné un dossier d'affaire ou ajouté au moins un élément et renseigné un dossier de sortie. D'autres contrôles ont lieu après le clic. | - |
| **Annuler** | Demande l'arrêt avant le fichier suivant, ou entre deux blocs pendant le calcul de l'empreinte d'un fichier. Une analyse multimédia déjà commencée se termine d'abord. Si l'étape d'écriture des résultats aboutit, l'application produit des rapports partiels à partir des résultats disponibles. | Bouton | Cliquez pendant l'exécution. | - |
| **ID des éléments** | Affiche, pour chaque fichier rattaché à l'affaire, son identifiant d'élément et le résultat de la comparaison avec le registre : vérifié, non concordant ou absent du registre de l'affaire. | Facultatif (par défaut : Dépliée) | Cliquez sur le titre pour déplier ou replier la liste lorsque les résultats de l'affaire sont disponibles. | - |
| **Résultats par fichier** | Liste chaque fichier analysé : numéro, nom, statut et jusqu'à quatre codes de constat, suivis du nombre de codes supplémentaires. Le statut suit le constat le plus grave : élevé donne Problème détecté, moyen ou faible donne À examiner, informatif ou aucun donne Aucun problème. Un statut est un signal, pas un verdict. | Facultatif (par défaut : Dépliée) | Cliquez sur le titre pour déplier ou replier la liste lorsque des résultats sont disponibles. | - |
| **Ouvrir le rapport** | Ouvre le rapport statistique HTML dans la langue de rapport sélectionnée (en anglais si les trois sont sélectionnées). | Bouton | Cliquez lorsque les résultats d'une exécution terminée ou annulée sont affichés. | - |
| **Ouvrir le dossier des journaux** | Ouvre le dossier des journaux de l'exécution. | Bouton | Cliquez lorsque les résultats d'une exécution terminée ou annulée sont affichés. | - |
| **Avertissements** | Liste les avertissements de l'exécution, notamment l'échec éventuel de la requête d'horodatage. | Facultatif (par défaut : Dépliée) | Cliquez sur le titre pour replier ou déplier la liste lorsque des avertissements sont présents. | - |

Ce qu'il écrit et affiche:

- Sans affaire, &lt;OUT&gt;/logs/&lt;RUN-ID&gt;/ contient audit.jsonl, audit.log, hashes.csv et environment.json. &lt;OUT&gt;/reports/&lt;RUN-ID&gt;/ contient statistics.json et statistics.&lt;LANG&gt;.html et statistics.&lt;LANG&gt;.pdf. Chaque élément traité a un sous-dossier items/&lt;INDEX&gt;-&lt;FILENAME&gt;/ contenant technical.json, summary.json, custody.json et les fichiers .&lt;LANG&gt;.html et .&lt;LANG&gt;.pdf correspondants. Les statistiques, les analyses techniques et les synthèses utilisent les langues de rapport sélectionnées. Les fiches de chaîne de conservation utilisent les langues de la juridiction.
- Pour un fichier multimédia dont le conteneur est reconnu, le sous-dossier de l'élément contient aussi structure.json et metadata.json, ainsi que reference-comparison.json lorsqu'au moins une référence a pu être analysée et son conteneur reconnu. Les entrées d'audit.jsonl sont chaînées par hachage et consignent les empreintes d'environment.json, de hashes.csv, des rapports par élément, des rapports statistiques et des fichiers JSON multimédias dont le hachage a réussi. La copie lisible audit.log n'est pas vérifiée.
- Avec une affaire, ces fichiers sont écrits dans logs/ et reports/ sous &lt;CASE&gt;/runs/rv-avauth/&lt;RUN-ID&gt;/. L'exécution ajoute run_started et run_finished à case-log.jsonl. La création d'une affaire écrit case.json. Le registre evidence/registry.json est seulement lu.
- Si l'horodatage RFC 3161 aboutit, timestamp-&lt;SEQ&gt;.tsr et timestamp-&lt;SEQ&gt;.json sont écrits dans le dossier des journaux. Le numéro de séquence est complété par des zéros pour atteindre au moins cinq chiffres. Si la requête échoue, l'application consigne l'horodatage comme étant en attente et affiche un avertissement.
- La fenêtre indique la progression, les temps de traitement, le nombre de fichiers et d'erreurs, les constats par gravité, les résultats par fichier, les identifiants des éléments de l'affaire s'ils sont disponibles, et les avertissements. Les actions liées à l'aide rejoignent les autres actions de l'interface dans le préambule du journal d'audit de la prochaine exécution.

L'application lit les fichiers de preuve sans les modifier. Les constats sont des signaux, pas des verdicts : ils décrivent ce que montrent le conteneur, les octets lus et les empreintes comparées. Un fichier sans constat n'est pas prouvé authentique, et un constat ne prouve pas une modification. Si la vérification du journal réussit, elle n'a détecté aucune entrée modifiée, supprimée ni réordonnée. Pour détecter une troncature ou une réécriture intégrale, il faut un point d'ancrage externe.
<!-- help:end -->

## Tâche 1 : Analyser des enregistrements

1. Vérifiez une fois le binaire sur ce PC : `rv-avauth self-test` doit afficher `PASS` pour chaque algorithme (code de
   sortie 0).
2. Travaillez sur une copie vérifiée des scellés (image ou export avec bloqueur d'écriture), jamais sur le support
   original.
3. Lancez l'analyse. Retirez `--no-timestamp` quand le PC peut joindre la TSA : l'exécution obtient alors aussi
   l'horodatage (`timestamp: ok …`).

   ```powershell
   rv-avauth analyze -i evidence --hash sha256,md5 --lang es --actor "Ana Ruiz" --no-timestamp
   ```

4. Lisez le résumé. Sur une copie de l'exemple (`examples\sample\evidence`, 22 enregistrements synthétiques) dans
   `evidence`, hors ligne (`--no-timestamp`), la commande ci-dessus affiche :

   ```text
   DONE  run 20261201T053327Z-8b471c
     items: 22  bytes: 122355  errors: 0  elapsed: 3.6 s
     findings: high 0, medium 21, low 11, info 33
     timestamp: off
     report: rakvor-out\reports\20261201T053327Z-8b471c\statistics.es.html
     logs:   rakvor-out\logs\20261201T053327Z-8b471c
   ```

5. Ouvrez le fichier `report:`, puis pour chaque élément `technical.<LANG>.html` (pour l'expert) ou
   `summary.<LANG>.html` (pour le client), dans `rakvor-out\reports\<RUN-ID>\items\<NNNNN>-<name>\`.

**Ce qu'elle écrit :** sous `--out` (par défaut `rakvor-out` dans le dossier courant) : `logs\<RUN-ID>\` (journal
d'audit, `hashes.csv`, `environment.json`) et `reports\<RUN-ID>\` (rapport statistique ; par élément une revue
technique, un résumé, un formulaire de chaîne de garde, `structure.json` et `metadata.json`). Les scellés sont
seulement lus.

**Comment lire le résultat :** le code de sortie 0 signifie qu'aucun constat de gravité haute n'a été levé ; les
constats moyens et bas de l'exemple (traces d'édition, troncatures, raccords, heures) sont des signaux à contrôler,
pas des preuves. Le code de sortie 3 signifie au moins un constat haut : un fichier dont l'analyse n'a pas abouti
(`PARSER_FAILED`), un scellé modifié pendant l'exécution ou différent du registre de l'affaire. Chaque constat dit ce
qu'il montre et ce qu'il ne prouve pas ; [usage.fr.md](usage.fr.md#5-dun-constat-au-contrôle-suivant) dit quoi
contrôler ensuite.

Options d'analyze :

| Option | Ce qu'elle règle |
| --- | --- |
| `--input` (`-i`) | Un fichier ou un dossier (à répéter pour plusieurs). |
| `--input-list` | Un fichier texte avec un chemin par ligne. |
| `--recursive` (`-r`) | Lit aussi les sous-dossiers. |
| `--hash` (`-H`) | Un ou deux parmi md5, sha1, sha256, sha512, sha3-256, blake3 (sha256 par défaut). |
| `--out` (`-o`) | Dossier de sortie (`rakvor-out` par défaut) ; avec `--case-dir` l'exécution va dans l'affaire. Un dossier situé dans un dossier de preuves est refusé avant toute écriture. |
| `--lang` (`-l`) | Langue(s) des rapports : en, es, fr (séparées par des virgules) ou all. |
| `--actor` (`-a`) | Nom de l'expert dans le journal d'audit et les rapports. |
| `--case` (`-c`) | Référence de l'affaire imprimée dans les rapports (et contrôlée avec `case.json` avec `--case-dir`). |
| `--progress` (`-p`) | bar, jsonl (un événement JSON par ligne) ou none. |
| `--jurisdiction` (`-j`) | Formulaire de chaîne de garde : co (Colombie) ou fr (France). |
| `--tsa-url` | Autorité RFC 3161 (par défaut `http://timestamp.digicert.com`). |
| `--no-timestamp` | Pas de demande d'horodatage (laboratoires hors ligne). |
| `--sign-cert` | Votre certificat `.p12`/`.pfx` : chaque PDF est signé avec lui. |
| `--sign-pass-env` | La variable d'environnement qui contient son mot de passe (par défaut `RV_SIGN_PASSWORD`). |
| `--case-dir`, `--evidence` | Travailler dans un dossier d'affaire (tâche 2). |
| `--reference`, `--worker-timeout`, `--worker-memory` | Comparer avec un fichier de référence ; limites du processus auxiliaire (tâche 3). |

## Tâche 2 : Analyser les scellés d'un dossier d'affaire

1. Enregistrez d'abord les scellés avec rv-hashinv (l'outil d'enregistrement) : il crée le dossier de l'affaire et
   donne à chaque fichier un identifiant de scellé (E0001, E0002, …). RV AvAuth n'écrit jamais le registre.
2. Analysez chaque élément enregistré, ou seulement certains avec `--evidence` :

   ```powershell
   rv-avauth analyze --case-dir case --lang es --no-timestamp
   ```

3. Lisez la dernière ligne du résumé. Après `rv-hashinv scan --case-dir case --case CASE-2026-014 -i evidence -r` sur
   la même copie :

   ```text
   DONE  run 20261201T053339Z-b4e220
     items: 22  bytes: 122355  errors: 0  elapsed: 2.6 s
     findings: high 0, medium 21, low 11, info 33
     timestamp: off
     report: case\runs\rv-avauth\20261201T053339Z-b4e220\reports\statistics.es.html
     logs:   case\runs\rv-avauth\20261201T053339Z-b4e220\logs
     case:   CASE-2026-014 (analysis) registered 0 (new 0), verified 22, mismatched 0, not in registry 0
   ```

4. Plus tard, pour réanalyser certains éléments enregistrés, donnez leurs identifiants (ici E0003 `camera-edited.mov`
   et E0004 `camera-original.mov`) : `rv-avauth analyze --case-dir case --evidence E0003,E0004 --no-timestamp` affiche
   `items: 2` et `verified 2`.

**Ce qu'elle écrit :** l'exécution va dans le dossier de l'affaire, sous `case\runs\rv-avauth\<RUN-ID>\` (journaux et
rapports), et ses entrées `run_started` et `run_finished` sont ajoutées à `case-log.jsonl`. Le registre est seulement
lu.

**Comment lire le résultat :** `verified 22` signifie que chaque fichier analysé est identique bit à bit à sa copie
enregistrée. Un fichier dont l'empreinte diffère reçoit le constat haut `EVIDENCE_HASH_MISMATCH_WITH_CASE` (l'analyse
a quand même lieu) ; un fichier absent du registre reçoit `EVIDENCE_NOT_IN_CASE_REGISTRY` (moyen). Le code de sortie
2 signifie la référence d'une autre affaire (`--case`) ou un identifiant de scellé inconnu ; le code de sortie 3 avant
toute écriture signifie que le dossier de l'affaire échoue à la vérification.

## Tâche 3 : Comparer avec un fichier de référence

1. Obtenez un fichier de référence de l'appareil ou de l'application revendiqués : même modèle, même version de
   l'application et mêmes réglages d'enregistrement, fait par vous ou de provenance documentée.
2. Analysez les fichiers en cause avec `--reference` ; pour de longs enregistrements sur un stockage lent, augmentez
   les limites du processus auxiliaire avec `--worker-timeout` (secondes) et `--worker-memory` (Mio) :

   ```powershell
   rv-avauth analyze -i evidence\camera-edited.mov -i evidence\camera-original.mov --reference camera-reference.mov --worker-timeout 600 --worker-memory 2048 --no-timestamp
   ```

3. Lisez le résumé, puis le tableau de référence de chaque revue technique. Sur l'exemple, `camera-original.mov`
   reçoit `REFERENCE_CONSISTENT` (info) et `camera-edited.mov` reçoit `REFERENCE_DIFFERS` (moyen), à côté de ses
   constats d'édition, d'encodeur et d'heures :

   ```text
   DONE  run 20261201T053348Z-0f137b
     items: 2  bytes: 17855  errors: 0  elapsed: 0.3 s
     findings: high 0, medium 4, low 2, info 9
     timestamp: off
     report: rakvor-out\reports\20261201T053348Z-0f137b\statistics.en.html
     logs:   rakvor-out\logs\20261201T053348Z-0f137b
   ```

**Ce qu'elle écrit :** comme dans la tâche 1, plus `reference-comparison.json` par élément ; le SHA-256 de la
référence est noté dans chaque rapport qui l'a utilisée.

**Comment lire le résultat :** `REFERENCE_DIFFERS` montre que la structure (conteneur, marques, disposition, codecs,
chaînes d'encodeur, balises, échelles de temps) diffère de la référence ; il ne prouve pas que le fichier ne vient pas
de l'appareil : vérifiez d'abord que la référence correspond vraiment au modèle, à la version de l'application et aux
réglages. `REFERENCE_CONSISTENT` ne prouve pas l'authenticité. Un processus auxiliaire qui atteint sa limite donne
`PARSER_FAILED` (haut, code de sortie 3) avec le motif `timeout` ou `memory_limit`.

## Tâche 4 : Vérifier le journal d'audit d'une exécution

1. Indiquez à `verify-log` le dossier des journaux de l'exécution (ou le `audit.jsonl` qu'il contient) :

   ```powershell
   rv-avauth verify-log rakvor-out\logs\20261201T053327Z-8b471c
   ```

2. Lisez la sortie (l'exécution de la tâche 1) :

   ```text
   OK  156 entries, chain intact: rakvor-out\logs\20261201T053327Z-8b471c\audit.jsonl
       truncation not detectable without a timestamp or case record
       outputs: 287 verified of 287 recorded (md5, sha256)
   ```

3. Si l'exécution a un horodatage, ajoutez `--tsa-ca <TSA roots.pem>` pour contrôler aussi la chaîne de certificats de
   la TSA par rapport aux certificats racine de la TSA elle-même.

**Ce qu'elle écrit :** rien. Elle lit seulement.

**Comment lire le résultat :** `OK` (code de sortie 0) signifie qu'aucune entrée n'a été modifiée, supprimée ou
réordonnée, que chaque jeton d'horodatage correspond, et que chaque rapport, `structure.json`, `metadata.json`,
`hashes.csv` et `environment.json` ont toujours les empreintes notées dans le journal. La ligne `truncation` dit ce qui
garantit la longueur du journal : sans horodatage ni enregistrement dans une affaire (exécution hors ligne et hors
affaire), la fin du journal ne peut pas être prouvée complète ; horodatez-le (tâche 6) ou travaillez dans un dossier
d'affaire. `BROKEN` (code de sortie 3) liste un problème par ligne. Le code de sortie 1 signifie que le journal ou le
fichier `--tsa-ca` ne peut pas être lu. La révocation du certificat de la TSA n'est jamais contrôlée.

## Tâche 5 : Vérifier toute une affaire

1. Lancez `verify-case` sur le dossier qui contient `case.json` ; ajoutez `--rehash` quand les scellés enregistrés
   sont accessibles (il relit chaque élément) :

   ```powershell
   rv-avauth verify-case case --rehash
   ```

2. Lisez la sortie (après la tâche 2 : l'exécution d'enregistrement de rv-hashinv et les deux exécutions de
   rv-avauth) :

   ```text
   OK  case CASE-2026-014: 8 case-log entries, 22 registered items, 3 runs verified: case
       outputs: 565 verified of 565 recorded by the runs' audit logs
       re-hashed 22 of 22 registered items: 22 match the registry
       final case-log entry: #4 9f2c…
       note: a case whose logs were all rewritten, or cut at the end with their run folders, cannot be told from an original: compare the final hash with a copy kept elsewhere
   ```

**Ce qu'elle écrit :** rien. Elle lit seulement.

**Comment lire le résultat :** `OK` (code de sortie 0) signifie que le journal de l'affaire, le registre, le journal
d'audit de chaque exécution (de tous les outils Rakvor) et chaque sortie enregistrée sont intacts, et (avec
`--rehash`) que chaque élément accessible correspond toujours au registre. Les avertissements (une exécution encore en
cours, un élément inaccessible) sont affichés mais ne font pas échouer le contrôle. Un dossier d'exécution que le journal de l'affaire n'annonce pas, ou une exécution terminée
dont la fin y manque, est aussi un problème. Les éléments enregistrés sur un chemin réseau sont nommés, pas ouverts,
sauf si vous ajoutez `--allow-network-paths` : ce chemin a été écrit par la personne qui a créé l'affaire. Ajoutez
`--tsa-ca <fichier de CA>` pour vérifier aussi qui a émis les horodatages ; sans lui, c'est un avertissement. `BROKEN` (code de sortie 3) liste
chaque contrôle échoué. Le code de sortie 1 signifie que le dossier n'est pas un dossier d'affaire (pas de
`case.json`).

## Tâche 6 : Ajouter l'horodatage après un travail hors ligne

1. Hors ligne, lancez l'analyse comme d'habitude, ou avec `--no-timestamp` (ou `RV_NO_TIMESTAMP=1`) pour qu'aucune
   demande ne soit envoyée. Sans `--no-timestamp`, le résumé affiche `timestamp: pending`.

   ```powershell
   rv-avauth analyze -i evidence\voice-note.opus --no-timestamp
   ```

2. Une fois le réseau revenu, horodatez le dossier des journaux de l'exécution :

   ```powershell
   rv-avauth timestamp rakvor-out\logs\20261201T164423Z-03db31
   ```

3. Lisez le résultat : `OK  timestamp 2026-12-01T16:44:31Z by http://timestamp.digicert.com covers entry #13`.
   Utilisez `--tsa-url` pour choisir une autre autorité, et `--actor` pour nommer l'expert dans la nouvelle entrée
   d'audit.
4. Lancez la tâche 4 sur le même dossier. Elle affiche maintenant la ligne d'horodatage et `TSA signature valid` :

   ```text
   OK  14 entries, chain intact: rakvor-out\logs\20261201T164423Z-03db31\audit.jsonl
       timestamp 2026-12-01T16:44:31Z by http://timestamp.digicert.com covers entry #13: TSA signature valid (signer: CN=DigiCert SHA256 RSA4096 Timestamp Responder 2026 1,O=DigiCert\, Inc.,C=US); chain not checked (pass --tsa-ca <CA bundle> to validate it)
       truncation: entries up to #13 are anchored by the RFC 3161 timestamp (timestamp-00013.json); 1 entry after it (timestamp_obtained) cannot be proven complete
       outputs: 18 verified of 19 recorded (sha256), 1 skipped
       not re-hashed: logs/timestamp-00013.tsr (RFC 3161 token: checked by the timestamp verification)
   ```

**Ce qu'elle écrit :** `timestamp-<SEQ>.tsr` (le jeton RFC 3161) et `timestamp-<SEQ>.json` dans le dossier des
journaux, et l'entrée `timestamp_obtained` dans `audit.jsonl`.

**Comment lire le résultat :** le code de sortie 0 signifie que l'horodatage a été obtenu et journalisé. Le code de
sortie 1 signifie que l'autorité n'a pas pu être jointe ; rien n'a changé, réessayez plus tard. Le code de sortie 3
signifie que le journal manque ou est cassé ; aucun horodatage n'est ajouté à un journal dont la chaîne est rompue. Un horodatage obtenu
plus tard prouve que le journal existait à ce moment-là, pas quand les enregistrements ont été faits. Il n'est
qualifié au sens d'eIDAS que si l'adresse de la TSA est celle d'un prestataire de services de confiance qualifié
(QTSP) inscrit sur une liste de confiance de l'UE ; l'adresse par défaut (DigiCert) n'en est pas un (*to be verified* :
à vérifier avec un avocat pour chaque dépôt).

## Autres commandes

| Commande | Ce qu'elle fait |
| --- | --- |
| `rv-avauth self-test` | Contrôle chaque algorithme d'empreinte avec des valeurs de test publiées. |
| `rv-avauth update-check` | Vous dit si une version plus récente est publiée. Elle prévient seulement : rien n'est téléchargé. `RV_NO_UPDATE_CHECK=1` la désactive. |
| `rv-avauth describe --json` | Affiche la description de l'outil pour RV Hub. Elle ne lit ni n'écrit rien. |

## Codes de sortie

| Code | Signification | Renvoyé par |
| --- | --- | --- |
| 0 | `analyze` : aucun constat de gravité haute ; commandes de vérification : tout ce qui est contrôlé est intact. | toutes les commandes |
| 1 | Erreur d'exécution : entrée ou référence introuvable, sortie impossible à écrire, journal de l'affaire verrouillé, certificat de signature illisible ou mot de passe faux, TSA injoignable (`timestamp` seulement ; `analyze` affiche `timestamp: pending` et continue), pas un dossier d'affaire (`verify-case`), un autotest échoué, ou une vérification de version impossible. | `analyze`, `verify-log`, `verify-case`, `timestamp`, `self-test`, `update-check` |
| 2 | Erreur d'utilisation : option inconnue, plus de deux algorithmes, langue non prise en charge ; avec `--case-dir`, un dossier d'une autre affaire ou un identifiant de scellé inconnu. | toutes les commandes (option inconnue) ; `analyze` |
| 3 | `analyze` : au moins un constat de gravité haute, ou le dossier de l'affaire échoue à la vérification (rien n'est écrit) ; un journal cassé, un contrôle d'affaire échoué, ou (pour `update-check`) une version plus récente. | `analyze`, `verify-log`, `verify-case`, `timestamp`, `update-check` |
| 130 | Annulé avec Ctrl+C : les rapports partiels et l'annulation sont dans le journal d'audit. | `analyze` |

## Où vont les sorties

```mermaid
flowchart TB
    OUT["--out (default rakvor-out)<br/>or CASE/runs/rv-avauth/RUN-ID"] --> L["logs/<br/>audit.jsonl · audit.log · hashes.csv<br/>environment.json · timestamp-SEQ.tsr/.json"]
    OUT --> R["reports/<br/>statistics.json/.LANG.html/.LANG.pdf"]
    R --> I["items/NNNNN-name/<br/>technical · summary · custody<br/>structure.json · metadata.json · reference-comparison.json"]
    C["--case-dir CASE"] --> CJ["case-log.jsonl<br/>run_started · run_finished"]
    C -. "read only" .-> REG["evidence/registry.json"]
```

Sans dossier d'affaire, l'exécution va sous `--out` : `logs\<RUN-ID>\` et `reports\<RUN-ID>\`. Avec `--case-dir`, les
deux vont sous `<CASE>\runs\rv-avauth\<RUN-ID>\`. Gardez le dossier des journaux avec les rapports : c'est la preuve
de ce qui a été lu et fait.
