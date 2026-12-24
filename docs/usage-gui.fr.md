> La version de référence est la version anglaise ([usage-gui.md](usage-gui.md)) ; cette traduction la suit.

# Utiliser l'application de bureau (Windows 10/11)

Lancez **RV AvAuth** depuis le menu Démarrer (programme d'installation) ou double-cliquez sur `rv-avauth-gui.exe` (zip
portable). Aucun autre logiciel n'est à installer ; l'application fonctionne aussi sur des machines virtuelles sans
pilote graphique (rendu logiciel). Ce que fait chaque bouton et ce qu'il écrit, tâche par tâche :
[quick-guide.fr.md](quick-guide.fr.md).

![Fenêtre principale après l'analyse des échantillons synthétiques avec un fichier de référence](images/gui-main.png)

La capture est produite sans écran à partir d'une vraie exécution du cœur sur `examples/sample/evidence` avec
`examples/sample/reference/camera-reference.mov` :
`cargo run -p rv-avauth-gui --example gui_screenshot -- docs/images/gui-main.png en`.

## Mode d'emploi dans l'application

Sélectionnez **Mode d'emploi** à droite de la barre supérieure. Le panneau présente l'objectif, les étapes,
les champs, les boutons et les emplacements de sortie de l'écran d'analyse. Les champs obligatoires portent
un ` *`. Survolez un champ ou un bouton pour voir ce qu'il fait. Sélectionnez **Fermer** ou appuyez sur
Échap pour revenir au formulaire.

**Ouvrir le guide** ouvre le [guide rapide](quick-guide.fr.md) installé dans la langue de l'interface si
ce fichier est présent. L'ouverture de l'aide, l'ouverture du guide et la fermeture de l'aide sont mises
en attente pour le journal d'audit de la prochaine exécution
(`ui_help_opened`, `ui_help_guide_opened`, `ui_help_closed`).

```mermaid
flowchart LR
    B["Mode d'emploi (barre supérieure)"] --> P["Aide de l'écran d'analyse"]
    P --> S["Objectif et étapes"]
    P --> F["Champs et boutons"]
    P --> O["Journaux et rapports"]
    P --> G["Ouvrir le guide"]
    D["Données d'aide traduites"] --> P
    D --> Q["Tableau des champs du guide rapide"]
    D --> T["Texte de survol et marques d'obligation"]
```

Le parcours des dossiers ignore les liens symboliques, les jonctions et les fichiers spéciaux. L'avertissement et le rapport statistique indiquent leur nombre. L'application cite jusqu'à trois exemples et `audit.jsonl` consigne chaque entrée ignorée. Pendant une exécution, la fenêtre ignore les fichiers et dossiers déposés et affiche un avis. Si le traitement s'arrête de façon inattendue, l'application marque l'exécution comme échouée. Son dossier est incomplet.

## Déroulement

```mermaid
flowchart TD
    A["1 · Evidence<br/>Add files… / Add folder… / drag & drop / type a path"] --> B
    B["2 · Hash algorithms<br/>tick 1 or 2 (a third box is disabled)"] --> C
    C["3 · Reports<br/>language · output folder · examiner · case ID"] --> M
    M["5 · Media analysis<br/>reference file · time limit per file"] --> D
    D["Start review"] --> E{"Running"}
    E -->|progress bar, elapsed, remaining| E
    E -->|Cancel| F["Partial reports + run_cancelled in the log"]
    E -->|done| G["Open report · Open log folder"]
```

## La fenêtre

| Zone | Ce qu'elle fait |
| --- | --- |
| **1. Éléments de preuve** | *Ajouter des fichiers…* et *Ajouter un dossier…* ouvrent les sélecteurs de Windows. Vous pouvez aussi glisser des fichiers ou des dossiers sur la fenêtre (ou sur l'icône de `rv-avauth-gui.exe` avant son lancement), ou coller un chemin puis appuyer sur Entrée. *Inclure les sous-dossiers* est activé par défaut. Retirez une entrée avec **x**. |
| **2. Algorithmes d'empreinte** | Cochez-en un ou deux. Avec deux cochés, les autres sont désactivés ; vous ne pouvez pas décocher le dernier. |
| **3. Rapports** | Langue (English, Español, Français, ou les trois ; celle de l'interface tant que vous n'en choisissez pas), dossier de sortie (jamais dans un dossier de preuves), nom de l'expert (par défaut votre utilisateur Windows), référence du dossier facultative. |
| **4. Confiance** | *Fiche de possession* (Colombie / France), *Horodatage de confiance* : *Le demander (n'envoie qu'une empreinte au serveur)*, activé par défaut ; *Adresse de la TSA* modifiable, et **Parcourir…** à côté de *Certificat de signature (.p12/.pfx)* pour choisir votre certificat, avec son *Mot de passe du certificat* (en mémoire seulement, jamais journalisé), pour que chaque PDF soit signé. |
| **5. Analyse multimédia** | *Fichier de référence* : fichier facultatif dont on sait qu'il vient de l'appareil ou de l'application revendiqués (même modèle, version de l'application et réglages) ; chaque élément multimédia est comparé avec lui (`REFERENCE_CONSISTENT` / `REFERENCE_DIFFERS`), et son SHA-256 est enregistré. *Limite de temps par fichier* : 60, 120 (par défaut), 600 ou 1800 s pour le processus auxiliaire isolé (la CLI propose aussi `--worker-memory`). MP4/MOV/M4A/3GP, WAV, Ogg/Opus et MP3 sont analysés ; pas d'analyse ENF, de contenu ni de locuteur. |
| **Langue de l'interface** | Sélecteur en haut à droite : English, Español, Français. Change chaque libellé aussitôt ; indépendante de la langue des rapports. |
| **Lancer l'analyse / Annuler** | Lancer est activé dès qu'un élément est ajouté. Pendant une exécution, les réglages sont verrouillés et le bouton devient *Annuler*. Fermer la fenêtre pendant une exécution l'annule aussi : la fenêtre reste ouverte jusqu'à ce que les rapports partiels et le journal d'audit soient complets (une demande d'horodatage en cours peut prendre jusqu'à 15 secondes, et un fichier sur un stockage qui ne répond pas, davantage). Si l'exécution elle-même échoue ou si le journal de l'affaire ne peut pas être complété, l'erreur s'affiche et il faut refermer la fenêtre. |
| **Progression** | Barre par octets traités, `fichiers traités / total`, temps écoulé (toujours en mouvement) et temps restant estimé. Le fichier en cours de lecture est affiché en dessous. |
| **Résultat** | Décomptes par gravité, chaque constatation de gravité élevée ou moyenne avec son fichier, l'état de l'horodatage et le dossier des journaux, *Résultats par fichier* (numéro, nom, état et premiers codes de constat de chaque fichier), **Ouvrir le rapport** (page de statistiques dans votre langue) et **Ouvrir le dossier des journaux**. |

## Dossier de l'affaire

Remplissez **Dossier de l'affaire** dans la section 1 pour travailler dans un dossier d'affaire partagé (voir
[case-folder.md](case-folder.md)). Pour un nouveau dossier, remplissez aussi **Référence du dossier** (et la juridiction
de la fiche de possession) : elles sont écrites une seule fois dans `case.json`. Tant qu'un dossier d'affaire est
réglé, le **Dossier de sortie** affiche `<case>/runs/rv-avauth/<RUN-ID>` et ne peut pas être modifié, et vous pouvez
lancer sans ajouter d'élément (chaque élément enregistré est examiné). Après l'exécution, le panneau des résultats liste
l'**identifiant de scellé** de chaque élément (E0001…) et son état (enregistré, vérifié, divergence, absent du
registre). Le changement est audité comme `ui_case_dir_changed`.

RV Hub ouvre l'application avec le dossier de l'affaire déjà rempli : `rv-avauth-gui.exe --case-dir <CASE> [FILES...]`
(ou `--case-dir=<CASE>`). Le journal d'audit commence alors par `ui_case_dir_from_launcher` (le chemin et `at_utc`) ; un
`--case-dir` sans dossier est ignoré, affiché dans la fenêtre et journalisé comme `ui_launch_argument_ignored`.

## Ce que la GUI enregistre

Vos choix font partie du dossier de preuve. Avant le début de l'exécution, la GUI les écrit dans le journal d'audit :

| Action | Journalisée comme |
| --- | --- |
| Ajouter / retirer un élément | `ui_input_added`, `ui_input_removed` |
| Changer la sélection d'empreintes | `ui_hash_selection_changed` |
| Changer la langue / les sous-dossiers | `ui_language_changed`, `ui_recursive_changed` |
| Ouverte par RV Hub avec `--case-dir` | `ui_case_dir_from_launcher`, `ui_case_dir_changed` (ou `ui_launch_argument_ignored`) |
| Changer le fichier de référence | `ui_reference_changed` (chemin, ou null quand il est vidé) |
| Changer la limite de temps par fichier | `ui_worker_timeout_changed` (secondes) |
| Appuyer sur Lancer | `ui_start_clicked` (réglages finaux, dont `reference` et `worker_timeout_s`) |
| Appuyer sur Annuler | `item_cancelled`, `run_cancelled` |
| Fermer la fenêtre pendant une exécution | `run_cancelled` si des fichiers étaient encore en cours de traitement, puis `run_finished` |

Les erreurs pendant l'exécution apparaissent sous **Avertissements** et dans le journal comme `item_error`. Les messages
de validation affichés *avant* une exécution (par ex. « Ajoutez au moins un fichier ou un dossier ») ne sont pas
journalisés, car aucune exécution, et donc aucun journal, n'existe encore.

## Mêmes résultats que la ligne de commande

La GUI appelle le même moteur que `rv-avauth analyze`. Une exécution depuis la GUI avec les mêmes éléments, les mêmes
algorithmes et la même langue donne des empreintes et des constats identiques ; `environment.json` enregistre
`"frontend": "gui"` et les réglages utilisés.
