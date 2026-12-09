# ModShift 0.9.0

Une fenêtre. Deux panneaux. Une action principale.

ModShift est un utilitaire **desktop Tauri 2 + Rust**, sans serveur, compte ni service distant. Sa nouvelle interface compacte s’inspire des matériaux Liquid Glass : surfaces neutres, contours lumineux, thèmes système et deux panneaux qui se partagent la fenêtre en 340 ms. Aucun framework JavaScript n’est nécessaire à l’application.

![Installation — thème clair](docs/screenshots/installation.png)
![Profils — thème sombre](docs/screenshots/profils.png)

## Télécharger et installer

**[Télécharger ModShift 0.9.0 pour Windows x64](https://github.com/7Myo/ModShift/releases/download/v0.9.0/ModShift_0.9.0_x64-setup.exe)**

Retrouvez les notes de version, l’installateur et son empreinte SHA-256 dans la [release v0.9.0](https://github.com/7Myo/ModShift/releases/tag/v0.9.0).

1. Téléchargez `ModShift_0.9.0_x64-setup.exe` et lancez-le.
2. Suivez l’assistant d’installation, puis ouvrez ModShift depuis le menu Démarrer.
3. Créez votre premier profil en choisissant son dossier de destination.

L’installateur NSIS cible Windows x64 et s’installe pour l’utilisateur courant. Le runtime Microsoft Edge WebView2 est nécessaire ; l’assistant Tauri prévoit son installation lorsqu’il manque. Aucune installation de Node.js ou Rust n’est nécessaire pour utiliser l’application.

L’exécutable n’est pas signé Authenticode. La compilation et l’attestation GitHub Actions ont réussi ; les essais interactifs Windows et l’installation/désinstallation sur une machine réelle restent à effectuer, comme indiqué dans [VALIDATION.md](VALIDATION.md).

Pour vérifier le téléchargement dans PowerShell :

```powershell
Get-FileHash .\ModShift_0.9.0_x64-setup.exe -Algorithm SHA256
```

Comparez le résultat avec le fichier `SHA256SUMS.txt` joint à la release.

## Utilisation

1. Au premier lancement, nommez un profil et choisissez son dossier de destination. Déposer un dossier dans « Mes profils » crée aussi un profil directement.
2. Déposez un ou plusieurs fichiers ou ZIP, ou utilisez « Parcourir ». Le contenu est installé immédiatement dans le dossier du profil sélectionné.
3. Un fichier identique est ignoré. Si un fichier différent existe, ModShift demande de confirmer son remplacement et conserve l’original.
4. « Annuler l’installation » restaure les fichiers précédents de la dernière installation. Cette possibilité persiste après fermeture. Une modification externe bloque la restauration afin de ne pas perdre vos changements.

Cliquez sur la capsule du haut pour changer de profil. Le clic droit ou le bouton `···` donne accès au renommage, au changement de dossier, à l’ouverture du dossier, à la duplication et à la suppression. Supprimer un profil retire uniquement sa fiche ; ses fichiers restent sur disque. Changer de profil sélectionne une destination, sans déplacer ni désinstaller ses fichiers.

Le dossier choisi est **la destination exacte** : les arborescences des ZIP sont conservées. ModShift ne devine pas qu’un mod doit être placé dans un sous-dossier propre à un jeu. Choisissez par exemple directement le dossier `mods` adapté. Les exécutables importés ne sont jamais lancés. Les archives ZIP sont extraites ; les autres fichiers sont copiés tels quels. RAR, 7z et les installateurs de mods ne sont pas extraits ni exécutés. Un mod peut nécessiter un chargeur installé séparément.

## Protection des données et migration

Le même identifiant desktop `org.modshift.desktop` et le même catalogue `state.json` sont conservés dans le dossier local de l’application (`%LOCALAPPDATA%/org.modshift.desktop` sur Windows). Les anciens profils, entrées, sauvegardes, états d’activation et journaux sont conservés. Les nouveaux champs ont des valeurs par défaut pour lire les anciens catalogues.

Un ancien profil demande de choisir un dossier avant sa première installation directe. Les entrées de son ancienne bibliothèque restent conservées, sans redéploiement automatique. Les fichiers encore gérés par l’ancien mécanisme d’activation sont protégés contre le remplacement direct : restaurez Vanilla avec la version précédente avant de les remplacer. Conservez une copie des données avant de revenir à une ancienne version.

Les imports sont préparés hors du dossier cible, limités à 100 sources, 6 000 fichiers, 4 Gio au total et 2 Gio par fichier. Les chemins traversants, noms Windows réservés, liens, jonctions, entrées spéciales, doublons de chemins et ratios ZIP excessifs sont refusés. Les empreintes SHA-256 permettent de vérifier les copies, conflits et restaurations. Le journal durable permet de récupérer une écriture interrompue ; une récupération bloquée conserve les sauvegardes et affiche une action de restauration.

La dernière installation peut être annulée, pas l’ensemble de l’historique. Une installation suivante remplace le point d’annulation. Le changement de dossier après une installation doit être précédé de son annulation si ce point de restauration utilise encore l’ancien chemin. Les sauvegardes restent conservées localement ; aucun nettoyage automatique des blobs n’est effectué.

## Développement

Prérequis : Rust stable, Node.js 24 et les [prérequis Tauri](https://v2.tauri.app/start/prerequisites/) de la plateforme. Windows nécessite les outils MSVC et WebView2. Linux nécessite notamment GTK 3 et WebKitGTK 4.1.

```sh
npm ci
npm run dev
cargo test -p modshift-engine --locked
npx playwright install chromium
npm test
npm run build -- --ci
```

L’interface est en HTML/CSS/JavaScript local (`ui/`), l’IPC dans `src-tauri/`, et les validations, profils et transactions dans `engine/`. Les opérations disque s’exécutent sur un thread de travail. La progression visuelle est indéterminée : elle ne prétend pas afficher un pourcentage calculé.

Les contrôles de fenêtre sont ceux du système, avec redimensionnement (540 × 420 initialement), fermeture et réduction. Sur Windows 11, ModShift tente le matériau Mica via Tauri ; en cas d’indisponibilité, le fond neutre opaque reste utilisable. Les préférences système de thème, de réduction des animations et, lorsque le WebView la transmet, de réduction de transparence sont respectées. ModShift reproduit des principes visuels, sans utiliser les API propriétaires Apple sous Windows.

## Vérification et distribution

- **19 tests Rust réussis, localement et sur Windows.** Ils couvrent les écritures réelles, les conflits, l’annulation, la persistance, la migration et la récupération après arrêt d’un processus, ainsi que les protections ZIP et chemins existantes.
- **7 tests Playwright réussis, localement et dans GitHub Actions.** Ils couvrent la présentation avec un adaptateur IPC de test : premier lancement, sélection, partage de l’espace pendant l’animation, dépôt simulé, annulation et captures claires/sombres. Cet adaptateur n’est pas livré avec l’application.
- La [compilation Windows de la version 0.9.0](https://github.com/7Myo/ModShift/actions/runs/48297934470) a réussi, avec génération NSIS et attestation. Le workflow Windows compile l’application et produit l’installateur NSIS dans `target/release/bundle/nsis/`, publié comme artefact GitHub Actions. Il s’exécute également sur les pull requests.
- Dans le cloud Linux de cette refonte, les sélecteurs Windows, le dépôt depuis l’Explorateur, Mica, les contrôles de fenêtre, l’installation/désinstallation NSIS et les performances réelles sous Windows doivent encore être vérifiés sur une machine Windows. Les captures Chromium ne constituent pas une validation du WebView Windows.

Consultez [CHANGELOG.md](CHANGELOG.md) pour les étapes versionnées et [VALIDATION.md](VALIDATION.md) pour les résultats de cette livraison.

Licence MIT.
