# ModShift 1.3.1

Une fenêtre, deux panneaux. Créez des packs de fichiers, puis appliquez-les à votre jeu.

**[Télécharger pour Windows x64](https://github.com/7Myo/ModShift/releases/download/v1.3.1/ModShift_1.3.1_x64-setup.exe)** · [Release](https://github.com/7Myo/ModShift/releases/tag/v1.3.1) · [GitHub de 7Myo](https://github.com/7Myo)

![Profils](docs/screenshots/v1.3.0/dark-details.png)

[Galerie de captures actualisées](docs/screenshots/v1.3.0/README.md).

## Créer un profil

1. Cliquez sur **Fichiers**, **Dossiers** ou **Nouveau profil**. Vous pouvez aussi déposer vos fichiers.
2. Ajoutez vos fichiers depuis plusieurs emplacements. Répétez les sélections ou les dépôts ; retirez une source avec × si nécessaire.
3. Cliquez sur **Continuer**. Les destinations reconnues passent directement au nom. Une sélection reste nécessaire si plusieurs installations conviennent ou si le jeu manque. Si plusieurs jeux sont présents, choisissez celui auquel le pack est destiné.
4. Donnez un nom au profil, puis cliquez sur **Créer le profil**.
5. Cliquez sur **Appliquer**, consultez les changements, puis confirmez.

Créer ou modifier un profil **ne modifie pas les fichiers du jeu**. Les sources sont sauvegardées localement : vous pouvez les déplacer après la création. **Modifier** permet de retirer ou ajouter des fichiers et de changer le nom avant d’enregistrer. **Supprimer** enlève le profil sans effacer les fichiers installés ni les sauvegardes de restauration.

Aucun dossier de mods n’est demandé pour créer un profil. Le jeu est détecté séparément ; **Localiser le jeu** permet de fournir son installation si elle est introuvable. Ce n’est pas le dossier de vos fichiers sources. Le bouton reste disponible même si un autre jeu est déjà détecté ; l’installation que vous localisez est sélectionnée lorsqu’elle est compatible avec les fichiers.

## Sauvegarder et revenir en arrière

Pendant la création, **Sauvegarder la configuration actuelle du jeu** propose une copie de l’état inventorié. Elle peut être volumineuse et n’est jamais présentée comme une installation Vanilla certifiée. Les sauvegardes personnelles, caches et réglages protégés restent exclus.

**Revenir en arrière** restaure la dernière opération appliquée, même après redémarrage. Les remplacements sont sauvegardés avant écriture. Si un fichier a changé extérieurement, ModShift refuse de l’écraser pendant la restauration. Le changement de pack retire les fichiers gérés du précédent pack et restaure leurs originaux suivis. Les mods extérieurs non suivis sont conservés ; un conflit de ressources reconnu bloque l’application du pack.

Les anciens profils et références de base sont conservés dans les données locales. Les profils Vanilla automatiques ne sont plus affichés. Un pack de fichiers ne garantit pas une remise à neuf complète d’un jeu déjà modifié avant ModShift : les originaux absents nécessitent toujours une réparation officielle ou une référence propre. [Sources et limites de Vanilla](docs/VANILLA-RESEARCH-0.9.8.md).

## Formats et destinations

- **Packs client FiveM RPF7 avec manifeste assembly.xml validé** : installation dans `mods`, avec contrôle des ressources déclarées.
- **ZIP** : extraction sécurisée et analyse des fichiers qu’il contient.
- **RPF GTA préparés** : remplacement aux chemins GTA pris en charge lorsque l’original est présent. Les chemins internes à un ZIP doivent être préparés correctement. ModShift ne réécrit pas le contenu d’une archive Rockstar.
- **Layer / crosshair PNG** : avec ReShade et un `Layer.fx` SweetFX compatible déjà présents, lecture des chemins configurés, décodage PNG, installation de la texture attendue et activation de Layer dans une copie sauvegardée du préréglage. Les autres paramètres sont conservés. Une image quelconque n’est pas assimilée automatiquement à un crosshair.
- **Ressources internes de RPF isolées, presets/shaders ReShade sans routage confirmé, code, OIV, RAR, 7z et destinations ambiguës** : pas d’installation automatique inventée. L’application explique pourquoi le pack n’est pas applicable. Décompressez les formats non pris en charge ou fournissez un pack compatible.

Les effets indiqués dans le détail sont probables lorsque leur identification repose sur des chemins de ressources. Un nom d’archive seul ne prouve aucun effet. Les installations FiveM liées à Enhanced restent soumises aux restrictions de compatibilité du moteur.

## Installation et mises à jour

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

![Miniatures de palettes](docs/screenshots/v1.3.0/appearance-palettes-1.png)

![Palettes colorées](docs/screenshots/v1.3.0/appearance-palettes-2.png)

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
| Calque PNG reconnu et ReShade configuré | Chemin de texture attendu par Layer, avec activation et annulation du preset |
| README, licence et instructions textuelles | Conservés dans le profil, sans copie dans le jeu |

Le nom, les indices de transparence et le décodage du PNG contribuent à reconnaître un calque. Les chemins ReShade relatifs ou absolus restent bornés à l’installation ; les destinations externes ne sont pas écrasées. Les conflits et les installations ambiguës bloquent l’application plutôt que de choisir au hasard. Fermez le jeu avant d’appliquer.

**ReShade absent n’est pas installé automatiquement dans cette version.** L’application indique le composant ou le shader manquant et propose sa page officielle. Les sources de FiveM contiennent des restrictions sur certaines versions ; aucun acquittement ni contournement n’est ajouté. L’accès au téléchargement officiel a répondu HTTP 403 dans le cloud. Les formats Layer personnalisés, l’installation du runtime absent et la modification interne des RPF avec OpenIV restent à intégrer et à tester séparément. [Recherche et limites](docs/COMPATIBILITY-1.3.0.md).

La version 1.3.1 utilise le logo ModShift pour l’icône du programme d’installation Windows.
