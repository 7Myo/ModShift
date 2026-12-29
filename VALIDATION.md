# Validation de ModShift 1.0.0

Date : 9 décembre 2026. Cloud de développement : Debian 13, Node.js 24 et Rust stable 1.100.1.

## Contrôles effectués

- 44 tests moteur locaux couvrent les transactions réelles, ZIP, collisions, confirmations périmées, annulation persistante, changement de dossier, anciens catalogues, journal incohérent, sauvegarde manquante et récupération après arrêt d’un processus. Windows ajoute un scénario de fichier verrouillé.
- Les six tests `matrix_*` exécutent 18 scénarios sur des arborescences FiveM, GTA V Legacy et Enhanced, pour les tracers, bloodfx, armes, sons, graphismes et textures. Voir [le protocole et les résultats](docs/MOD-SCENARIOS-0.9.4.md).
- 20 tests Playwright couvrent la présentation : création et erreurs de profil, sélection, partage des dimensions, dépôt simulé, conflits, annulation, récupération, texte non interprété en HTML, réduction des animations et bouton GitHub officiel.
- Le contrôle croisé `cargo check -p modshift --target x86_64-pc-windows-gnu --locked` vérifie le shell desktop. Les ressources Windows sont compilées par windres avec GCC comme préprocesseur. Il ne s’agit pas d’une exécution Windows.
- Les captures d’installation, profils, création, conflit et erreur ont été prises après stabilisation des états et inspectées. Les nouvelles captures du README correspondent à la version 1.0.0, avec des profils de démonstration et un adaptateur IPC exclusivement réservé aux tests.
- La revue et l’audit internes ont corrigé les problèmes décrits dans [REVIEW-0.9.1.md](docs/security/REVIEW-0.9.1.md) et [AUDIT-0.9.2.md](docs/security/AUDIT-0.9.2.md). Les relevés npm/Rust après correction ne signalent pas de vulnérabilité connue. Quatre avertissements de maintenance transitifs restent présents.
- Les versions 0.9.1 à 1.0.0 font chacune l’objet d’un commit distinct et sont poussées dans main. La CI Windows et la CI d’interface sont déclenchées sur ces commits.
- Le contrôle des commentaires porte sur les sources Rust, JavaScript, Python, HTML, CSS, SVG et les workflows, hors dépendances et fichiers générés. Les commentaires source ont été retirés. Les descriptions d’audit, licences et explications restent dans les documents Markdown.

Les tests supplémentaires couvrent Vanilla non inférée, sauvegarde actuelle séparée, changement de version GTA, absence d’héritage entre packs, mise à jour explicite, inventaire et preuves, annulation des aperçus et normalisation Windows. Les captures des détails incluent le thème sombre et un format de 390 × 350.

## Distribution

Le [workflow Windows](https://github.com/7Myo/ModShift/actions/workflows/windows.yml) exécute les tests moteur puis compile l’application et l’installateur NSIS. La [release 1.0.0](https://github.com/7Myo/ModShift/releases/tag/v1.0.0) reçoit l’installateur du build réussi, après vérification de l’identité du code et de son attestation, ainsi que son empreinte SHA-256.

## Essais qui restent à faire

Aucune exécution graphique native ni aucun jeu n’a été lancé dans ce cloud Linux. Il reste à vérifier sur une machine Windows :

- installation et désinstallation NSIS, démarrage avec WebView2 ;
- dépôt depuis l’Explorateur et sélecteurs natifs ;
- Mica Windows 11, repli sur Windows 10 et transparence désactivée ;
- réduction, fermeture, redimensionnement, changement du thème et mise à l’échelle ;
- fluidité et mémoire avec de vrais packs ;
- chargement des mods dans FiveM et GTA V avec les chargeurs et configurations nécessaires.

Les fixtures RPF et arborescences de jeu sont synthétiques. Elles démontrent l’intégrité des opérations disque, pas le rendu en jeu, la validité d’un pack propriétaire ou son autorisation par un serveur.

Aucune signature Authenticode n’est configurée. L’attestation GitHub Actions ne remplace pas cette signature.

## Contrôles supplémentaires 1.0

Refus d’une confirmation après changement de version GTA, annulation conservée lors d’une activation sans changement, boutons cohérents avec la version de sauvegarde, absence de texte de statut au repos. Treize captures de présentation sont accessibles dans la galerie. Aucun essai Windows interactif supplémentaire n’est revendiqué.

## Mise à jour 1.0.1

46 tests moteur locaux et 22 tests d’interface, compilation croisée Windows et audits de dépendances. Windows ajoute un test de fichier verrouillé. Tests nouveaux : version stable plus récente uniquement, origine imposée, empreinte obligatoire, téléchargement trop grand refusé, installation sur clic et code non publié sans installation. Le cycle complet NSIS de mise à jour et de redémarrage reste à vérifier sur un poste Windows réel. Le contrôle utilise l’empreinte de l’API GitHub via HTTPS ; aucune signature privée n’est configurée.

## Refonte 1.1.0

52 tests moteur locaux (53 Windows), 16 tests d’interface du nouveau parcours. Création sans écriture, persistance, sources multiples, application/annulation, modification du pack actif, collision avec un pack extérieur, aperçu périmé, suppression réversible et refus des destinations ambiguës sont vérifiés. Compilation croisée Windows réussie. Les captures 1.1.0 utilisent des fixtures de présentation. Les essais interactifs et en jeu restent à réaliser.

## Navigation 1.1.1

18 tests d’interface vérifient les étapes et leur absence de débordement, la pagination des longues listes et les commandes aux trois tailles 390 × 350, 540 × 460 et 800 × 600. Compilation croisée Windows réussie. Le moteur de la 1.1.0 est conservé. Captures actualisées dans docs/screenshots/v1.1.1.

## Apparence 1.2.0

25 tests d’interface réussis : parcours fichiers, confirmation et annulation, erreurs, pagination et absence de débordement, palettes, persistance après rechargement, conservation du brouillon, réglage des animations et icônes SVG. Les douze palettes sont parcourues à 390 × 350. Compilation croisée Windows réussie. Audits npm/RustSec sans vulnérabilité connue ; les avertissements transitifs de maintenance restent présents. Les 52 tests moteur locaux de la refonte sont conservés (53 sous Windows). Une galerie de 34 captures de démonstration est fournie. Les essais interactifs Windows et les essais en jeu restent à réaliser.

Le contrôle final de la 1.2.0 ajoute le scénario d’erreur à 390 × 350 et vérifie le retour au nom saisi. Les 25 tests d’interface passent.

Le dernier scénario vérifie la localisation d’un autre jeu alors que FiveM est déjà détecté, sa sélection et l’absence de débordement à 390 × 350. Les 25 tests d’interface passent.

## Reconnaissance 1.3.0

55 tests moteur locaux, 56 sous Windows et 28 tests d’interface. Nouveaux scénarios : dossier citizen, profil mixte FiveM et audio GTA, calque PNG valide avec chemins ReShade configurés, techniques préservées, annulation exacte, réimport du pack enregistré et refus des exécutables. La frontière du dossier de données reste protégée ; seul l’export temporaire produit par le moteur peut être réimporté. Compilation croisée Windows vérifiée. Aucune installation automatique de ReShade absent ni exécution graphique réelle n’est revendiquée.

## 1.4.0

62 tests moteur locaux et un contrôle croisé Windows vérifient les transactions et les nouveaux scénarios ReShade : staging sans écriture de jeu, installation des octets embarqués, édition, réouverture, annulation, dépendance modifiée, configuration partielle, mode GPU incompatible et PNG invalide. 29 tests UI retirent les anciens rôles prédits et vérifient l’application directe quand seuls des ajouts sont prévus ; les remplacements gardent leur confirmation. Voir docs/COMPATIBILITY-1.4.0.md pour la provenance et les limites des essais de jeu.

## 1.4.2

Le sélecteur Windows commun utilise IFileOpenDialog, avec sélection mixte via GetSelectedItems et le bouton natif Ajouter la sélection. La compilation croisée vérifie les interfaces COM, les événements, la libération mémoire et le shell. L’interaction native Windows n’a pas été exécutée dans le cloud. Le repli non Windows sélectionne les fichiers ; les dossiers peuvent être déposés.

Les tests d’interface vérifient le bouton unique avec un résultat mixte simulé, le centrage sans profil à 1720 × 1080, l’action près de la liste remplie, les proportions des miniatures en plein écran et la mise en page sans défilement aux différentes tailles.

## 1.4.3

32 tests d’interface passent, dont la vérification des vrais panneaux, du bouton d’importation, des icônes, de la feuille de style partagée et de l’absence de texte dans les miniatures HTML isolées. Les 4 tests concernés ont aussi été relancés après le réglage final des tons clairs/sombres et de la taille des miniatures. Compilation croisée Windows vérifiée. Aucune image de capture ne sert d’aperçu dans les paramètres.

Le raffinement final 1.4.3 vérifie le remplissage intégral des cartes et le layout adaptatif à 900 × 350, 800 × 600 et 1720 × 1080. Les quatre tests des palettes passent après cette modification.

## 1.5.0

70 tests moteur locaux et 37 tests d’interface passent. Les nouveaux scénarios vérifient les trois caches autorisés, les données préservées, les modifications après aperçu, les jetons invalides, les liens sous Unix, les dossiers gérés par un profil, la relocalisation du client et un autre jeu indisponible. Windows ajoute un scénario de cache verrouillé. La confirmation et la sélection du client tiennent sans défilement à 390 × 350. Compilation croisée Windows vérifiée. Le retour en jeu et le temps de reconstruction des ressources restent à vérifier sur un client FiveM réel.

## 1.6.0 — Profils et dépôts mixtes

- 77 tests du moteur sous Linux et 48 tests de l’interface sous Chromium. La suite Playwright simule les réponses de l’application.
- Test complémentaire de l’interface reliée au moteur sur disque avec deux profils graphiques, puis deux profils mixtes, en dossier et en ZIP. [Captures et protocole](docs/screenshots/v1.6.0/README.md).
- Le test Rust `mixed_drop_survives_restart_and_undo_restores_both_games` vérifie un même dossier contenant Citizen, BloodFX, un RPF client et une archive audio. Il supprime les sources après enregistrement, contrôle les deux installations et l’édition Enhanced témoin, rouvre le moteur et annule.
- Avant diffusion de packs réels, contrôler le rendu graphique et audio en jeu sur Windows avec des archives préparées pour la version du client.

Après publication, quatre scénarios supplémentaires portent la suite Linux à 81 tests. Exécuter `cargo test --locked -p modshift-engine` à la racine du dépôt.

| Scénario | Contrôle |
| --- | --- |
| `wrapped_zip_keeps_gta_audio_beside_citizen` | Le ZIP avec sous-dossier conserve les deux destinations et l’audio original reste intact pendant l’aperçu. |
| `mixed_switch_rechecks_audio_before_touching_citizen` | Une modification externe après l’aperçu bloque aussi l’écriture graphique. |
| `mixed_profiles_toggle_together_without_duplicate_backups` | Six bascules changent les deux fichiers et réutilisent les sauvegardes. |
| `mixed_undo_after_restart_restores_the_previous_profile` | Après réouverture, l’annulation rétablit les fichiers et le profil actif. |

Le [build Windows publié](https://github.com/7Myo/ModShift/actions/runs/52414161626) a passé 79 tests moteur. La [suite d’interface](https://github.com/7Myo/ModShift/actions/runs/52414161620) a passé 48 tests. Le SHA-256 de l’installateur téléchargé correspond à celui du build et du fichier de contrôle publié.
