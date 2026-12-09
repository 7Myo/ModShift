# ModShift 1.0.1

Une fenêtre. Deux panneaux. Déposez vos fichiers, ModShift les installe dans le dossier du profil choisi.

**[Télécharger ModShift pour Windows x64](https://github.com/7Myo/ModShift/releases/download/v1.0.1/ModShift_1.0.1_x64-setup.exe)** · [Notes de version](https://github.com/7Myo/ModShift/releases/tag/v1.0.1) · [GitHub de 7Myo](https://github.com/7Myo)

![Installation — thème clair](docs/screenshots/v1.0.0/light-install.png)

## Aperçus

[Voir les treize captures de la version 1.0](docs/screenshots/v1.0.0/README.md). Elles présentent l’interface avec des données de démonstration ; ce ne sont pas des essais en jeu.

## Installer l’application

1. Téléchargez `ModShift_1.0.1_x64-setup.exe` depuis la release.
2. Ouvrez-le et suivez l’assistant, puis lancez ModShift depuis le menu Démarrer.
3. Choisissez un nom de profil et son dossier de destination.

L’installateur cible Windows x64 et l’utilisateur courant. Le runtime Microsoft Edge WebView2 est nécessaire ; l’assistant prévoit son installation lorsqu’il manque. Vous n’avez pas besoin d’installer Node.js ou Rust.

## Vanilla et configuration actuelle

Les installations FiveM et GTA V reconnues disposent d’un profil **Vanilla protégé**. Une installation déjà modifiée n’est jamais enregistrée automatiquement comme propre. Pour restaurer des fichiers remplacés avant ModShift, fournissez une copie propre distincte de la même édition et version. L’application compare les fichiers et sauvegarde l’état précédent avant restauration.

Sans référence, vous pouvez sauvegarder l’installation actuelle inventoriée, y compris les fichiers déjà remplacés avant ModShift. Cette sauvegarde reste marquée **origine non vérifiée**, jamais Vanilla. Elle peut demander beaucoup d’espace ; le contrôle de place disponible précède la copie. Avec une référence, seules les différences nécessaires sont sauvegardées. Les réglages personnels, sauvegardes et caches restent exclus.

La création de profil propose cette sauvegarde lorsqu’un dossier de jeu est reconnu. Le panneau Vanilla fournit les liens vers les aides officielles des launchers. Une mise à jour de l’exécutable GTA V bloque les anciennes références avant restauration. [Recherche, sources et limites](docs/VANILLA-RESEARCH-0.9.8.md).

Le logo B est intégré dans la fenêtre, l’exécutable et l’installateur. ModShift est open source sous **[licence MIT](LICENSE)** ; cette licence ne couvre pas les fichiers propriétaires des jeux.

![Vanilla non vérifiée](docs/screenshots/v1.0.0/vanilla-unknown.png)

## Créer un profil

Pour un jeu reconnu, un nouveau profil part de **Vanilla**, jamais du pack déjà présent. Préparez d’abord sa référence propre depuis le profil Vanilla. Pour un dossier ordinaire, le profil conserve le fonctionnement de copie directe.

Cliquez sur **Choisir un dossier**, donnez-lui un nom puis cliquez sur **Créer le profil**. Le nom du jeu est proposé lorsque le dossier s’y prête. Vous pouvez aussi déposer un dossier dans le panneau des profils pour le créer directement.

![Création d’un profil](docs/screenshots/v1.0.0/create-profile.png)

## Installer des fichiers

1. Créez un nouveau profil, ou ouvrez le profil à compléter et choisissez **Mettre à jour**.
2. Déposez vos fichiers, un dossier ou un ZIP dans le grand panneau. Le bouton **Parcourir** permet aussi de sélectionner plusieurs fichiers.
3. Attendez la confirmation. Si un fichier différent existe déjà, ModShift vous demande de choisir avant de le remplacer.

Les doublons identiques sont ignorés. Les originaux remplacés sont sauvegardés. **Annuler l’installation** restaure la dernière opération, même après avoir fermé puis rouvert ModShift. Si un autre programme a modifié un fichier, l’annulation s’arrête pour préserver ce changement.

Pour un dossier ordinaire, les fichiers et l’arborescence du ZIP sont copiés à partir du dossier choisi. **Choisissez donc la bonne destination.** Si le profil pointe directement vers une racine `FiveM.app` identifiable, les packs client RPF reconnus avec un manifeste compatible sont placés dans son dossier `mods`.

## Changer ou modifier un profil

Cliquez sur la capsule supérieure, puis sur un profil pour consulter ses fichiers. **Activer ce profil** applique sa configuration : les différences sont prévisualisées et les remplacements demandent confirmation. L’état précédent est sauvegardé.

Pour compléter un pack existant, ouvrez son profil puis cliquez sur **Mettre à jour** avant le dépôt. Un dépôt hors de ce mode propose un **nouveau profil depuis Vanilla**. Vous évitez ainsi de mélanger involontairement deux packs.

L’inventaire indique les fichiers ajoutés, modifiés ou retirés, leur chemin complet, leur format et les ressources déclarées. Une recherche filtre les listes longues. Les rôles comme tracer ou remplacement d’arme restent marqués **probables** lorsqu’ils reposent sur des indices ; un nom d’archive seul ne suffit pas à identifier son effet.

![Fichiers du profil](docs/screenshots/v1.0.0/profile-inventory.png)

![Chemins et origine de l’identification](docs/screenshots/v1.0.0/profile-file-details.png)

Le clic droit ou le bouton **···** propose les actions adaptées : renommer, ouvrir le dossier, dupliquer ou supprimer. Le dossier d’un profil ordinaire peut être modifié ; celui d’une configuration liée à Vanilla reste fixe pour préserver ses sauvegardes. **Supprimer un profil ne supprime jamais les fichiers de son dossier.**

![Gestion des profils — thème sombre](docs/screenshots/v1.0.0/dark-profiles.png)

Le bouton avec le logo officiel GitHub, en haut à droite, ouvre [le profil de 7Myo](https://github.com/7Myo) dans votre navigateur.

## Quels mods peut-on installer ?

| Contenu fourni | Comportement |
|---|---|
| Fichiers ordinaires ou dossier déjà préparé | Copie dans le dossier du profil, en conservant les sous-dossiers. |
| ZIP classique | Extraction contrôlée, puis installation des fichiers. |
| Pack client FiveM RPF reconnu | Routage vers `mods` depuis la racine du client ; contrôle des ressources déclarées dans l’import et les packs RPF voisins reconnus. |
| RPF GTA déjà préparé | Copie de l’archive complète. ModShift ne modifie pas les fichiers à l’intérieur du RPF. |
| RAR, 7z, ZIP64 ou ZIP multi-volume | Non pris en charge. Décompressez d’abord avec un outil adapté. |
| Paquet OIV | Non pris en charge. Utilisez l’outil prévu par son auteur. |

Tracers, bloodfx, remplacements d’armes, soundpacks, packs graphiques et textures peuvent avoir des formats très différents selon leur auteur. ModShift gère les opérations de fichiers décrites ci-dessus. Il ne lance pas OpenIV, ne déchiffre pas les archives Rockstar, ne configure pas automatiquement un chargeur et ne garantit pas la compatibilité en jeu ou avec un serveur FiveM. La restriction des packs client pour les installations FiveM liées à Enhanced reste en place dans cette version.

**18 scénarios synthétiques**, répartis sur des arborescences FiveM, GTA V Legacy et Enhanced, vérifient de vraies copies et restaurations. Ils utilisent des fichiers fabriqués pour les tests, pas les fichiers propriétaires du jeu. [Voir les résultats et leurs limites](docs/MOD-SCENARIOS-0.9.4.md).

## Fiabilité de la version 1.0

L’interface ne montre aucun message permanent « Prêt à installer ». Les erreurs restent visibles. Une configuration déjà appliquée est reconnue avant confirmation et ne crée pas de sauvegarde supplémentaire ; le point d’annulation précédent reste disponible. Les changements de version GTA sont contrôlés dans les commandes et avant toute restauration confirmée.

La validation automatisée couvre 44 tests moteur locaux, 45 sur Windows et 20 tests d’interface. L’installateur est compilé et attesté sur GitHub Actions. Ces contrôles ne remplacent pas les essais interactifs Windows ou les essais avec de vrais jeux, qui restent à réaliser.

## Données, sécurité et anciennes versions

Les profils et les sauvegardes restent sur votre ordinateur dans le dossier local `org.modshift.desktop` (`%LOCALAPPDATA%/org.modshift.desktop` sous Windows). Aucun compte ni serveur n’est nécessaire.

Le catalogue et les sauvegardes des anciennes versions sont conservés. Un ancien profil demande un dossier avant sa première installation directe. Si d’anciens fichiers sont encore activés par le précédent mécanisme, le bouton **Restaurer les anciens fichiers** permet de revenir à leurs originaux avant de les remplacer.

Une nouvelle installation remplace le point d’annulation de la précédente. Le changement de dossier d’un profil ne redirige pas une annulation déjà enregistrée. Les sauvegardes locales ne sont pas nettoyées automatiquement.

Les imports sont limités à 100 sources, 6 000 fichiers, 4 Gio au total et 2 Gio par fichier. Les archives, liens et chemins dangereux sont contrôlés ; les empreintes SHA-256 vérifient les copies et restaurations. Aucun fichier importé n’est lancé par ModShift. Un mod contenant du code doit néanmoins provenir d’un auteur auquel vous faites confiance.

La revue de sécurité puis l’audit ont corrigé neuf avis RustSec par mise à jour des dépendances. Les contrôles npm et Rust ne signalent plus de vulnérabilité connue à la date du relevé. **Quatre avertissements de maintenance transitifs restent documentés**, sans être masqués : [audit et rapports avant/après](docs/security/AUDIT-0.9.2.md).

L’exécutable n’est pas signé Authenticode. Les essais interactifs Windows et les essais en jeu restent à réaliser ; les builds et les tests automatisés sont détaillés dans [VALIDATION.md](VALIDATION.md). Le fichier `SHA256SUMS.txt` joint à la release permet de vérifier le téléchargement avec PowerShell :

```powershell
Get-FileHash .\ModShift_1.0.1_x64-setup.exe -Algorithm SHA256
```

## Développer et vérifier

Application desktop Tauri 2 et Rust, interface HTML/CSS/JavaScript locale. Thèmes système, deux panneaux animés en 340 ms, Mica optionnel sous Windows 11 et repli opaque. Les préférences de réduction des animations sont respectées.

Prérequis de développement : Rust stable, Node.js 24 et les [prérequis Tauri de votre système](https://v2.tauri.app/start/prerequisites/).

```sh
npm ci
cargo test -p modshift-engine --locked
npx playwright install chromium
npm test
npm run dev
npm run build -- --ci
```

Les tests moteur utilisent de vrais fichiers temporaires. Les tests de présentation utilisent un adaptateur IPC réservé aux tests et produisent les captures de ce README avec des profils de démonstration. Ces captures Chromium ne remplacent pas une validation interactive du WebView Windows.

Pour reproduire les contrôles de dépendances : `npm audit`, puis `cargo install cargo-audit --version 0.23.0 --locked` et `cargo audit`. Les workflows vérifient les tests et produisent un installateur Windows ; la publication contrôle la provenance et l’attestation de cet installateur.

[Historique des versions](CHANGELOG.md) · [Revue 0.9.1](docs/security/REVIEW-0.9.1.md) · [Audit 0.9.2](docs/security/AUDIT-0.9.2.md) · [Licence MIT](LICENSE) · [Licence du logo GitHub](THIRD_PARTY_NOTICES.md)

## Mises à jour

À partir de la version 1.0.1, ModShift vérifie les releases officielles au lancement, toutes les trente minutes et au retour dans la fenêtre (au plus une vérification toutes les cinq minutes). Le bouton **Mettre à jour**, en haut à gauche, apparaît si une version stable plus récente dispose d’un installateur x64 avec une empreinte GitHub valide. Un clic télécharge le fichier, contrôle sa taille et son SHA-256, puis lance l’installation silencieuse et le redémarrage de l’application. Les opérations du moteur doivent être terminées et aucune récupération ne doit rester en attente.

**Code disponible** signale des commits différents de ceux du build installé ; ce bouton ouvre le dépôt et n’installe aucun code non publié. Une erreur réseau pendant la vérification ne bloque pas l’application. Le téléchargement demande une connexion à GitHub ; les données des profils et les fichiers de mods ne sont pas envoyés. La première installation de 1.0.1 depuis 1.0.0 doit être manuelle, car 1.0.0 ne possède pas encore ce mécanisme.

L’empreinte provient de l’API officielle GitHub via HTTPS, avec une origine et un nom d’installateur imposés. Elle protège contre un fichier incomplet ou différent de l’asset déclaré, pas contre une compromission du compte de publication. Ce mécanisme n’est pas une signature Authenticode. Le cycle d’installation et de redémarrage doit encore être essayé sur une machine Windows réelle.
