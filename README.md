# ModShift

Gestionnaire de profils FiveM et GTA V pour Windows, sous licence MIT. ModShift associe vos fichiers à des installations distinctes et conserve une copie locale de chaque fichier importé. Un profil peut cibler FiveM, GTA V Legacy et GTA V Enhanced à la fois.

## Démarrer

1. Lancez l’installateur Windows x64. Au premier démarrage, ModShift recherche les installations. Si un dossier personnalisé manque, ajoutez-le depuis **Installations**.
2. Créez un profil avec le bouton **+**. Glissez vos fichiers, dossiers ou ZIP sur sa zone de dépôt.
3. Vérifiez les cibles suggérées. Pour un élément ambigu, choisissez l’installation et la cible si le format le permet, gardez sa copie dans le profil ou ignorez-le.
4. Fermez FiveM et GTA V. Cliquez sur **Activer le profil**, puis lancez le jeu une fois l’activation terminée. Pour revenir aux fichiers d’origine sauvegardés par ModShift, activez **Vanilla**.

### Détection

Le moteur cherche FiveM dans son emplacement par défaut et le registre Windows. Pour un chemin personnalisé, il examine aussi les processus FiveM en cours. Sélectionnez le dossier contenant `FiveM.app`, ou directement `FiveM.app`. La détection utilise `CitizenFX.ini`, le dossier `citizen` et, lorsqu’il est présent, le lanceur voisin. Pour GTA V, ModShift examine le chemin `IVPath` déclaré par FiveM, les bibliothèques Steam et les manifestes Epic, le registre Rockstar et ses chemins usuels. Les exécutables `GTA5.exe` et `GTA5_Enhanced.exe` distinguent les éditions. Les installations trouvées sont affichées séparément par chemin. [Cfx · CitizenFX.ini](https://docs.fivem.net/docs/client-manual/citizenfx/) · [Cfx · Emplacements FiveM](https://support.cfx.re/hc/en-us/articles/360020967780-How-to-uninstall-FiveM) · [Steam · GTA V Enhanced](https://store.steampowered.com/app/3240220/Grand_Theft_Auto_V_Enhanced/)

FiveM pour GTA V Enhanced est en accès anticipé à la date de cette livraison. Cfx indique que les mods graphiques ne sont pas pris en charge pendant l’accès anticipé. ModShift bloque le déploiement client si le chemin GTA V déclaré dans CitizenFX.ini mène à Enhanced. La prise en charge d’un pack dépend aussi du build et des règles du serveur. [Cfx · Notes Enhanced du 3 décembre 2026](https://github.com/citizenfx/rfc/discussions/669) · [Cfx · Pure mode sous Enhanced](https://docs.fivem.net/docs/developers/legacy-vs-enhanced/#pure-mode)

## Règles d’import

| Jeu ou type | Indices vérifiés | Destination et décision |
| --- | --- | --- |
| FiveM, pack client | Fichier `.rpf`, table RPF7 ouverte, manifeste interne `assembly.xml`, paquet `target="Five"`, identifiant, métadonnées et fichiers référencés sous `content/` | Propose `FiveM.app/mods/<nom>.rpf`. Demande l’installation si plusieurs chemins FiveM coexistent. |
| FiveM, sons et textures | Même règle client, avec cibles d’ajout audio ou `.ytd` dans le manifeste | Propose la même destination client. Un ensemble mixte reste classé comme pack client. |
| FiveM, ressource serveur | Dossier marqué par `fxmanifest.lua` ou `__resource.lua`. Le moteur identifie le marqueur sans exécuter le Lua. | Copie dans le profil uniquement. Le manifeste désigne une ressource serveur. |
| GTA V Legacy ou Enhanced, archive de remplacement | Extension `.rpf` et en-tête RPF7 lisible, sans règle FiveM applicable | Choix explicite d’une installation et d’un **RPF déjà présent du même nom**, dans les emplacements ci-dessous. Le moteur relève l’empreinte de l’original lors de cette confirmation. |
| ReShade, preset | `.ini` ou `.txt` UTF-8 et clé globale `Techniques=` | Choix de l’installation ou conservation libre. Le preset déployé se trouve sous `ModShift/ReShadePreset.ini`. |
| ReShade, layer | Extension `.png` et en-tête PNG avec dimensions bornées | Choix explicite « Utiliser comme layer ». Le profil déploie l’image sous `ModShift/Textures/Layer.png` pour les configurations utilisant SweetFX Layer.fx avec le nom de texture par défaut. |
| Ressources ou effets isolés | `.awc`, `.rel`, `.ytd`, `.ydd`, `.ydr`, `.yft`, `.ymap`, `.ytyp`, `.ybn`, `.fx`, `.fxh` | L’extension sert à informer l’utilisateur. Sans conteneur ou manifeste confirmé, pas de destination automatique. |
| OpenIV, scripts, exécutables et formats inconnus | `.oiv`, `.asi`, `.dll`, scripts et autres fichiers sans règle de destination, y compris les autres formats de layers et les distributions BlueFX non identifiées | Conservation dans le profil ou exclusion. Aucun installateur de mod, script ou binaire importé n’est lancé par ModShift. |

Pour un remplacement GTA V, les emplacements admis sont `x64/audio/sfx/*.rpf`, `update/update.rpf`, `update/update2.rpf`, `update/x64/dlcpacks/<pack>/dlc.rpf`, `common.rpf` et `x64a.rpf` à `x64z.rpf` à la racine. Il s’agit du périmètre du prototype, y compris pour Enhanced. Le même chemin et une extension compatible ne prouvent pas que le contenu du remplacement convient à l’édition ou au build. Les archives client FiveM chiffrées ou dont le manifeste est illisible restent sans destination automatique.

Le nom du ZIP n’entre dans aucune règle. Les conflits portent sur les fichiers cibles, les identifiants de packs FiveM et les ressources visées dans les manifestes reconnus. En cas de chevauchement avec un fichier du profil, l’aperçu permet de refuser ou de confirmer son remplacement. En cas de chevauchement au sein du nouvel import, l’aperçu permet d’écarter l’un des fichiers.

Les imports sont limités à 6 000 fichiers et 4 Gio décompressés, avec un plafond de 2 Gio par fichier et un contrôle du taux de compression. Le moteur refuse la traversée de répertoires, les alias Windows ambigus, les chemins en collision et les liens ou jonctions. Les données extraites sont stockées provisoirement sous des noms numériques, hors des dossiers du jeu.

Sources des règles. [Cfx · Chargeur de packs client et assembly.xml](https://github.com/citizenfx/fivem/blob/master/code/components/citizen-mod-loader-five/src/ModPackage.cpp) · [CodeWalker · Lecteur RPF7](https://github.com/dexyfex/CodeWalker/blob/master/CodeWalker.Core/GameFiles/RpfFile.cs) · [Cfx · Manifestes](https://docs.fivem.net/docs/scripting-reference/resource-manifest/resource-manifest/) · [Cfx · Fichiers audio et data files](https://docs.fivem.net/docs/game-references/data-files/) · [ReShade · Vérification de la clé Techniques](https://github.com/crosire/reshade/blob/main/source/runtime.cpp)

## Bascule et récupération

Le moteur Rust vérifie les processus, prépare les changements, sauvegarde les originaux et écrit un journal avant de modifier les dossiers. Il calcule des empreintes SHA-256 et valide les fichiers avant d’afficher le nouveau profil comme actif. Si un fichier géré a changé hors de ModShift, la bascule s’arrête avec son chemin. En cas d’interruption, ouvrez ModShift et choisissez **Restaurer** pour revenir au dernier état validé. Si la récupération signale un changement externe, conservez le dossier de données et examinez le fichier indiqué avant de relancer la restauration.

**Vanilla** retire les fichiers ajoutés par ModShift et remet les originaux sauvegardés. Cela concerne les fichiers gérés, dont les originaux peuvent eux-mêmes provenir d’une installation déjà modifiée. Si la copie d’un original est indisponible ou altérée, le moteur s’arrête et indique le fichier à examiner.

**Clean All** combine Vanilla sur les fichiers gérés et un inventaire de l’installation sélectionnée. L’aperçu présente les fichiers présumés modifiés et permet de choisir ceux à déplacer en quarantaine. Sans référence, seuls certains formats et emplacements bien identifiés sont proposés. Pour GTA V, vous pouvez sélectionner une copie distincte et propre, vérifiée avec le launcher et de la même version. ModShift vérifie l’égalité des empreintes des exécutables puis compare les fichiers dans le périmètre inventorié. L’égalité des exécutables ne certifie pas la provenance ou l’intégrité du reste de la copie. Si un fichier géré a été restauré par Vanilla pendant Clean All, un nouvel inventaire permet de comparer son original.

Les sauvegardes, réglages, raccourcis et répertoires de données personnelles connus sont protégés. Les caches volumineux de FiveM sont hors inventaire. Les fichiers inconnus sans référence suffisante restent en place, tout comme les profils importés. La quarantaine peut restaurer chaque fichier si son emplacement correspond encore à l’état laissé par le nettoyage. Les copies locales, le catalogue, les sauvegardes et la quarantaine se trouvent dans `%LOCALAPPDATA%\org.modshift.desktop`. [Rockstar · Vérifier les fichiers](https://support.rockstargames.com/articles/1LPrvXoriD2629aSKW2gnQ/how-to-verify-game-files-in-the-rockstar-games-launcher) · [Steam · Vérifier l’intégrité](https://help.steampowered.com/en/faqs/view/0C48-FCBD-DA71-93EB) · [Epic · Vérifier les fichiers](https://www.epicgames.com/help/c-32735058/c-36403860/a17813569)

## ReShade

La vue **ReShade** ouvre la distribution officielle après un aperçu et une confirmation. L’installation du composant se fait dans l’assistant officiel standard. Cette version ne propose aucune configuration d’installation ReShade automatisée validée. Si votre configuration ReShade autorise un preset de démarrage, sélectionnez le fichier déployé par le profil. Pour le layer PNG, ajoutez le dossier `ModShift/Textures` aux chemins de textures de ReShade et utilisez SweetFX Layer.fx configuré pour charger `Layer.png`. Les shaders et dépendances nécessaires sont à installer séparément selon la distribution choisie. [SweetFX · Source de Layer.fx](https://github.com/CeeJayDK/SweetFX/blob/master/Shaders/SweetFX/Layer.fx) Les règles des serveurs et de l’anti-triche s’appliquent normalement. [Distribution officielle ReShade](https://reshade.me/) · [Projet ReShade](https://github.com/crosire/reshade) · [Cfx · Pure mode](https://docs.fivem.net/docs/server-manual/server-commands/#sv_purelevel-level)

## Développement et livraison

Le moteur est dans `engine/`, le pont Tauri dans `src-tauri/` et l’interface locale sans serveur dans `ui/`. Dépendances de compilation Windows : Rust MSVC, outils C++ Microsoft, Node.js et WebView2. [Prérequis de Tauri](https://v2.tauri.app/start/prerequisites/) · [Installateur Windows Tauri](https://v2.tauri.app/distribute/windows-installer/)

```powershell
npm ci
cargo test -p modshift-engine --locked
npm run dev
npm run build -- --ci
```

Le build produit `target/release/bundle/nsis/ModShift_0.1.0_x64-setup.exe`. L’installateur par utilisateur est non signé. Il ne contient aucun pack tiers ni fichier du jeu.

Les tests du moteur construisent des installations et des archives synthétiques. Ils couvrent l’import ZIP et ses limites, les conflits de ressources, les éditions coexistantes, la bascule RP → Gunfight → Vanilla, la restauration après verrou Windows, la sortie du processus pendant une copie, la reprise, les changements externes et la quarantaine. Le parcours de l’interface a aussi été vérifié dans WebView2 avec des installations isolées. Les emplacements réels détectés ont été vérifiés en lecture seule. La compatibilité en jeu des packs, shaders et éditions reste à valider sur des installations réservées aux essais.

Pour isoler manuellement le catalogue d’une compilation de développement, définissez `MODSHIFT_TEST_HOME` sur un répertoire temporaire, exécutez `npm run dev` et ajoutez des dossiers factices. Pour FiveM, créez `FiveM.app/citizen` et `FiveM.app/CitizenFX.ini`. Pour les deux versions de GTA V, utilisez des dossiers distincts contenant un marqueur vide au nom de l’exécutable correspondant. Le démarrage peut afficher des installations réelles détectées. Sélectionnez uniquement les dossiers factices pour les opérations d’essai.

## Auteur

<a href="https://github.com/7Myo"><img src="ui/author.png" width="100" alt="Photo de profil de 7Myo"></a>

[7Myo](https://github.com/7Myo)

Les builds GitHub Actions produisent une attestation de provenance v�rifiable. La signature Windows Authenticode n�cessite un certificat de signature de code. Le build actuel est non sign�.
