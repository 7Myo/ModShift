# ModShift 1.6.0

Déposez vos mods sur l’accueil. ModShift crée un profil et place les fichiers compatibles dans FiveM et GTA V. Cliquez sur un autre profil pour changer de pack.

**[Télécharger pour Windows x64](https://github.com/7Myo/ModShift/releases/download/v1.6.0/ModShift_1.6.0_x64-setup.exe)** · [Release](https://github.com/7Myo/ModShift/releases/tag/v1.6.0) · [GitHub de 7Myo](https://github.com/7Myo)

![Fenêtre 800 × 600](docs/screenshots/v1.6.0/drop-home.png)

[Galerie de captures actualisées](docs/screenshots/v1.6.0/README.md).

## Installer un pack et en changer

1. Fermez FiveM et GTA V. Déposez **ensemble** tous les fichiers, dossiers ou ZIP qui composent votre premier pack sur l’accueil.
2. ModShift détecte les destinations et crée un profil. Les ajouts sont installés directement. Avant de remplacer un original, vérifiez le jeu et le chemin, puis cliquez sur **Confirmer et appliquer**. **Retour** conserve le profil sans appliquer les changements.
3. Déposez votre deuxième pack. Ouvrez la capsule du haut et cliquez sur le nom du profil voulu pour basculer. Les fichiers déjà gérés et inchangés passent d’un profil à l’autre sans nouvelle confirmation. Une modification externe bloque la bascule.
4. Cliquez sur **ⓘ** pour consulter les chemins, modifier ou supprimer un profil. Pour compléter un pack existant, choisissez **Modifier**. Un autre dépôt sur l’accueil crée un profil distinct.

Un pack audio peut remplacer une archive complète dans le dossier du jeu, par exemple `GTA V/x64/audio/sfx/WEAPONS_PLAYER.rpf`. Les fichiers graphiques Citizen vont dans FiveM. Si une destination reste inconnue, ModShift affiche la raison. Les exclusions signalées demandent une vérification.

![Aperçu FiveM et GTA V](docs/screenshots/v1.6.0/mix-confirm.png)

### Vérifier une bascule avant de lancer le jeu

Avec les jeux fermés, ouvrez **ⓘ** sur chaque profil et repérez un fichier commun dont le contenu diffère. Appliquez le premier profil, puis le second. **Revenir en arrière** doit rétablir le contenu du premier. Si un autre outil a modifié un fichier, conservez-en une copie et identifiez la modification avant de réessayer.

Les [essais sur disque](VALIDATION.md#160--profils-et-dépôts-mixtes) couvrent notamment les profils mixtes Jour et Nuit, le retour arrière après redémarrage et un conflit externe. La vérification des fichiers ne garantit pas la compatibilité d’un mod avec votre version du jeu.

## Packs graphiques

Lors du dépôt d’un pack Citizen seul, ModShift sauvegarde les fichiers graphiques reconnus dans **Mes profils** avant de remplacer le pack. Un profil de contenu identique est réutilisé. Sinon, le nouveau profil de sauvegarde s’appelle **Citizen · Sauvegarde 1**, puis 2, etc. Les anciens fichiers graphiques absents du nouveau pack sont retirés en premier. Les chemins communs sont remplacés de façon atomique. Pour restaurer le pack précédent, choisissez son profil puis **Appliquer**.

Le dépôt d’un Citizen seul conserve les mods RPF et ReShade installés séparément. Les fichiers graphiques externes reconnus incluent notamment la météo, le timecycle, les effets, les paramètres visuels et les shaders SPS. Les composants internes de FiveM et les fichiers externes non reconnus restent en place. Un fichier isolé ne déclenche pas cet inventaire. Vérifiez l’aperçu en cas de pack mixte ou d’avertissement. **Parcourir** conserve le parcours manuel. **Revenir en arrière** restaure la dernière opération.

Les données graphiques reconnues de Citizen (météo, timecycle, effets, fichiers SPS du dossier de shaders) sont traitées avec les effets ReShade compatibles. Les composants internes de FiveM et les modules natifs sont exclus. ModShift retire QuantV et les effets portant le nom des modules `.addon` détectés de la liste des techniques actives, dans la copie du préréglage. Si l’archive contient seulement les fichiers standard de Citizen et des effets ReShade, l’ancien rendu Citizen reste en place. Les fichiers externes absents du pack ne sont pas effacés.

## Créer un profil manuellement

1. Cliquez sur **Parcourir** ou **Nouveau profil**.
2. Ajoutez vos fichiers depuis plusieurs emplacements. Répétez les sélections ou les dépôts ; retirez une source avec × si nécessaire.
3. Cliquez sur **Continuer**. Les destinations reconnues passent directement au nom. Une sélection reste nécessaire si plusieurs installations conviennent ou si le jeu manque. Si plusieurs jeux sont présents, choisissez celui auquel le pack est destiné.
4. Donnez un nom au profil, puis cliquez sur **Créer le profil**.
5. Cliquez sur **Appliquer**, consultez les changements, puis confirmez.

Dans ce parcours manuel, enregistrer un profil **ne modifie pas les fichiers du jeu**. Les sources sont sauvegardées localement : vous pouvez les déplacer après la création. **Modifier** permet de retirer ou ajouter des fichiers et de changer le nom avant d’enregistrer. **Supprimer** enlève le profil sans effacer les fichiers installés ni les sauvegardes de restauration.

Aucun dossier de mods n’est demandé pour créer un profil. Le jeu est détecté séparément ; **Localiser le jeu** permet de fournir son installation si elle est introuvable. Ce n’est pas le dossier de vos fichiers sources. Le bouton reste disponible même si un autre jeu est déjà détecté ; l’installation que vous localisez est sélectionnée lorsqu’elle est compatible avec les fichiers.

## Sauvegarder et revenir en arrière

Pendant la création, **Sauvegarder la configuration actuelle du jeu** propose une copie de l’état inventorié. Elle peut être volumineuse et n’est jamais présentée comme une installation Vanilla certifiée. Les sauvegardes personnelles, caches et réglages protégés restent exclus.

**Revenir en arrière** restaure la dernière opération appliquée, même après redémarrage. Les remplacements sont sauvegardés avant écriture. Si un fichier a changé extérieurement, ModShift refuse de l’écraser pendant la restauration. Le changement de pack retire les fichiers gérés du précédent pack et restaure leurs originaux suivis. Les mods extérieurs non suivis sont conservés ; un conflit de ressources reconnu bloque l’application du pack.

Les anciens profils et références de base sont conservés dans les données locales. Les profils Vanilla automatiques ne sont plus affichés. Un pack de fichiers ne garantit pas une remise à neuf complète d’un jeu déjà modifié avant ModShift : les originaux absents nécessitent toujours une réparation officielle ou une référence propre. [Sources et limites de Vanilla](docs/VANILLA-RESEARCH-0.9.8.md).

## Formats et destinations

- **Packs client FiveM RPF7 avec manifeste assembly.xml validé** : installation dans `mods`, avec contrôle des ressources déclarées.
- **ZIP** : extraction sécurisée et analyse des fichiers qu’il contient.
- **RPF GTA préparés** : remplacement aux chemins GTA pris en charge lorsque l’original est présent. Les chemins internes à un ZIP doivent être préparés correctement. ModShift ne réécrit pas le contenu d’une archive Rockstar.
- **Pack ReShade FiveM** — Sélectionnez un seul ZIP ou dossier avec `ReShade.ini` et `reshade-shaders` à la racine. ModShift lit `PresetPath` et importe le préréglage, les effets actifs nommés sous la forme `Technique@Fichier.fx`, leurs inclusions littérales `.fxh` et les textures référencées directement. Les modules natifs, fichiers du client et réglages du PC source sont exclus. Les dépendances dynamiques et les fonctions fournies par des modules externes peuvent manquer. Utilisez uniquement des sources de confiance.
  - ReShade doit déjà être installé dans `FiveM.app/plugins` avec `dxgi.dll`, `ReShadePreset.ini` comme préréglage actif et les chemins récursifs standard vers `reshade-shaders/Shaders` et `reshade-shaders/Textures`.
  - Fermez FiveM avant d’appliquer ou d’annuler le profil. Modifier le préréglage dans ReShade après installation peut empêcher le retour arrière automatique.
- **Layer / crosshair PNG** : avec installation locale de ReShade si absent sur FiveM Legacy, ou réutilisation d’un ReShade et `Layer.fx` compatible présents, lecture des chemins configurés, décodage PNG, installation de la texture attendue et activation de Layer dans une copie sauvegardée du préréglage. Les autres paramètres sont conservés. Une image quelconque n’est pas assimilée automatiquement à un crosshair.
- **Ressources internes de RPF isolées, presets/shaders ReShade sans routage confirmé, code, OIV, RAR, 7z et destinations ambiguës** : pas d’installation automatique inventée. L’application explique pourquoi le pack n’est pas applicable. Décompressez les formats non pris en charge ou fournissez un pack compatible.

Le détail affiche le nom, les chemins et le format des fichiers. Aucune prédiction d’effet en jeu n’est affichée.

## Installation et mises à jour

Pour vérifier le téléchargement, ouvrez PowerShell dans le dossier du fichier et lancez `Get-FileHash .\ModShift_1.6.0_x64-setup.exe -Algorithm SHA256`. Comparez le résultat avec [SHA256SUMS.txt](https://github.com/7Myo/ModShift/releases/download/v1.6.0/SHA256SUMS.txt). En cas de différence, ne lancez pas le fichier.

Ouvrez l’installateur Windows x64 et lancez ModShift depuis le menu Démarrer. WebView2 est nécessaire ; l’assistant prévoit son installation si besoin. Aucun compte n’est nécessaire.

Le bouton **Mettre à jour** apparaît en haut à gauche lorsqu’une release stable plus récente propose un installateur vérifiable. Après clic : téléchargement HTTPS depuis GitHub, contrôle de taille et de SHA-256, installation silencieuse et redémarrage. **Code disponible** signale du code non publié et ouvre le dépôt sans l’exécuter. Les versions antérieures à 1.0.1 nécessitent une première mise à jour manuelle.

L’empreinte officielle GitHub ne remplace pas une signature Authenticode. Aucun certificat de signature Windows n’est configuré. Le cycle NSIS de mise à jour et de redémarrage et les essais interactifs Windows restent à réaliser sur un poste réel.

## Données et vérification

Profils et sauvegardes persistent dans `%LOCALAPPDATA%/org.modshift.desktop`. Ils ne sont pas transmis à GitHub. Les contrôles de mise à jour utilisent les services publics de GitHub. Aucun fichier importé n’est exécuté automatiquement.

Les limites d’import sont de 100 sources, 6 000 fichiers, 4 Gio au total et 2 Gio par fichier. Les chemins, archives, liens et empreintes sont contrôlés. Les sauvegardes ne sont pas purgées automatiquement.

55 tests moteur locaux et 28 tests d’interface couvrent le parcours actuel ; Windows ajoute le test de fichier verrouillé. Les anciens scénarios de sécurité et de restauration restent dans la suite moteur. Les tests utilisent des fichiers synthétiques sur disque, pas les fichiers propriétaires des jeux. Les captures utilisent l’interface locale avec un adaptateur IPC de test. [Validation et limites](VALIDATION.md).

## Développement

Application desktop Tauri 2, Rust et interface locale HTML/CSS/JavaScript. Prérequis : Rust stable, Node.js 24 et [prérequis Tauri](https://v2.tauri.app/start/prerequisites/).

```sh
npm ci
cargo test -p modshift-engine --locked
npx playwright install chromium
npm test
npm run build -- --ci
```

Open source sous [licence MIT](LICENSE). Cette licence ne couvre pas les fichiers propriétaires des jeux. Le logo B et les deux panneaux animés sont conservés.

## Navigation sans défilement

Les panneaux ne défilent pas. Les longues listes utilisent les boutons précédent/suivant et adaptent le nombre de lignes à la fenêtre. Un fichier ouvre ses informations dans une vue dédiée ; les longs chemins et messages restent accessibles par pages. Les étapes Fichiers, Destination, Nom et Confirmation gardent leurs boutons visibles. La fenêtre reste redimensionnable, avec un minimum de 390 × 350 pixels logiques.

## Apparence et paramètres

Le bouton à roue dentée en haut à droite ouvre **Paramètres**. **Apparence** propose douze choix : Système, Ivoire, Blanc, Noir, Ardoise, Bleu, Sauge, Rouge, Violet, Rose, Ambre et Brume. Chaque carré montre le squelette de la fenêtre dans ses couleurs, sans texte dans l’aperçu. Le nom est accessible au survol et aux lecteurs d’écran ; la palette choisie est indiquée au-dessus de la grille.

La sélection s’applique immédiatement et reste enregistrée après redémarrage. Le mode **Système** suit les changements clair/sombre de Windows. **Animations réduites** conserve votre préférence ; le réglage de réduction des animations du système reste toujours respecté. Ouvrir puis fermer les paramètres conserve les fichiers d’un profil en cours de création.

La police Inter est embarquée localement sous [licence OFL](ui/assets/fonts/OFL.txt), sans requête vers un service de polices. Les icônes de commande sont des SVG cohérents. Le logo garde ses deux formes sur fond transparent, y compris les ressources d’icône générées pour l’application.

![Miniatures de palettes](docs/screenshots/v1.4.3/appearance-palettes-1.png)

![Palettes colorées](docs/screenshots/v1.4.3/appearance-palettes-2.png)

Les erreurs détaillées s’ouvrent dans leur propre vue paginée. Le bouton Retour conserve les fichiers et le nom du profil ; le formulaire n’est pas comprimé par un long message d’erreur.

## Reconnaissance 1.3.0

La reconnaissance combine l’arborescence du pack, les formats analysés, les fichiers d’origine présents, la configuration ReShade et le GTA lié à FiveM dans `CitizenFX.ini`. Les dossiers sélectionnés conservent leur racine : sélectionner `citizen` ne perd plus ce préfixe. Les wrappers d’un ZIP sont retirés devant les racines connues. Un même profil peut cibler FiveM pour ses ressources client et GTA pour ses archives audio.

| Entrée reconnue | Destination |
|---|---|
| `citizen/...`, `common/...`, `platform/...` | Arborescence correspondante sous `FiveM.app/citizen` |
| `bloodfx.dat` | `citizen/common/data/effects` |
| `visualsettings.dat` | `citizen/common/data` |
| XML dont la racine est `timecycle_keyframe_data` ou `timecycle_modifier_data` | `citizen/common/data/timecycle` |
| `hud.gfx`, `hud_reticle.gfx` | `citizen/common/data/ui` |
| RPF client FiveM validé | `FiveM.app/mods` |
| RPF audio dont l’original est trouvé | `GTA/x64/audio/sfx` |
| Calque PNG reconnu | Chemin de texture attendu par Layer, avec activation et annulation du preset |
| README, licence et instructions textuelles | Conservés dans le profil, sans copie dans le jeu |

Le nom, les indices de transparence et le décodage du PNG contribuent à reconnaître un calque. Les chemins ReShade relatifs ou absolus restent bornés à l’installation ; les destinations externes ne sont pas écrasées. Les conflits et les installations ambiguës bloquent l’application plutôt que de choisir au hasard. Fermez le jeu avant d’appliquer.

**ReShade automatique pour FiveM Legacy** : un PNG Layer/crosshair reconnu prépare ReShade 4.9.1 x64 et un shader Layer autonome si le client n’a aucun composant graphique existant. La copie locale se fait à l’application du profil, sans assistant, téléchargement ni exécution d’un installateur. Le runtime provient de l’archive officielle, avec empreinte SHA-256 fixe et licence conservée. L’ensemble utilise les transactions, sauvegardes et annulations du profil. Le jeu doit être fermé. Une DLL/configuration inconnue, un shader incompatible ou une modification externe bloque l’opération. Avec un ReShade configuré existant, ses chemins et son preset sont conservés ; Layer est ajouté s’il manque.

Cette automatisation vise FiveM Legacy. Elle ne modifie aucun acquittement de compatibilité FiveM et refuse le mode GPU NUI en processus lorsqu’il est déclaré dans CitizenFX.ini. Des réglages externes et restrictions du client peuvent encore empêcher le chargement : la copie validée ne constitue pas un essai du rendu en jeu. Aucun essai interactif Windows/GTA/FiveM n’a été réalisé dans ce cloud. Les ressources internes de RPF nécessitent toujours un conteneur préparé ; OpenIV n’est pas automatisé.

La version 1.3.1 utilise le logo ModShift pour l’icône du programme d’installation Windows.

### Sélection des fichiers et dossiers

Le bouton **Parcourir**, puis **Ajouter des éléments** dans le profil, ouvre un sélecteur commun sous Windows. Sélectionnez fichiers et dossiers avec Ctrl/Maj, puis cliquez sur **Ajouter la sélection** dans cette fenêtre. Vous pouvez répéter l’opération depuis plusieurs emplacements. Sans profil, **Créer un profil** est centré ; avec des profils, **Nouveau profil** reste près de la liste. Les miniatures des palettes gardent leur proportion en plein écran. Sur les autres systèmes, le sélecteur de repli choisit des fichiers ; le dépôt de dossiers reste disponible.

![Palettes en grand format](docs/screenshots/v1.4.3/palettes-large.png)

![Sans profil](docs/screenshots/v1.4.3/empty-profiles-large.png)

Les aperçus des palettes sont des miniatures HTML des vrais composants de ModShift, avec la même feuille de style. Les textes deviennent des traits neutres ; les icônes, capsules, panneaux et boutons restent ceux de l’application. Aucun screenshot n’est utilisé comme aperçu dans les paramètres. Les miniatures sont isolées, inertes et ne déclenchent aucune action.

Les squelettes remplissent toute leur carte de couleur et adaptent le vrai layout à ses dimensions, avec des contours nets et des ombres discrètes.

## Vider les caches FiveM

Dans **Paramètres → Vider les caches FiveM**, choisissez le client si plusieurs sont installés, vérifiez la taille, puis confirmez. Fermez FiveM et GTA V avant le nettoyage. Si FiveM n’a pas été détecté, le bouton **Localiser FiveM** permet de choisir son dossier.

Cette option vise les problèmes liés à des ressources en cache, sans garantir un gain de FPS ou de fluidité. FiveM devra retélécharger et recharger les ressources nécessaires aux prochaines connexions : les chargements peuvent être plus longs et les textures apparaître en retard, avec des saccades temporaires. Une connexion Internet et les ressources du serveur seront nécessaires. Les caches servent justement à accélérer les chargements ; leur suppression régulière n’est pas une optimisation à faire systématiquement.

Seuls `FiveM.app/data/cache`, `data/server-cache` et `data/server-cache-priv` sont vidés. `data/cache/game`, `data/game-storage`, `data/nui-storage`, les réglages, les mods et les profils sont conservés. Les liens et les fichiers gérés par un profil bloquent le nettoyage. La suppression des caches est définitive et ne remplace pas l’annulation du dernier profil. Si un fichier est verrouillé et que le nettoyage s’interrompt, les fichiers déjà supprimés sont signalés ; actualisez l’aperçu pour réessayer.

[Sources et précautions](docs/FIVEM-CACHE.md).

![Nettoyage des caches](docs/screenshots/v1.5.0/cache-warning-800.png)
