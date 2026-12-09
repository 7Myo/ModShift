# Validation de ModShift 0.9.0

Date : 9 décembre 2026. Environnement de développement : Debian 13, Node 24, Rust stable 1.100.1.

## Résultats locaux

- `cargo test -p modshift-engine --locked` : 19 tests réussis. Écritures réelles, ZIP, collisions, confirmations périmées, annulation et persistance, anciens catalogues, protections des chemins et récupération après arrêt de processus.
- `cargo check -p modshift --target x86_64-pc-windows-gnu --locked` : réussi. Les ressources Windows ont été compilées par GNU windres (outil extrait dans un dossier utilisateur), avec GCC comme préprocesseur. Il s’agit d’une vérification de compilation, pas d’une exécution Windows ni d’une édition de liens de l’application complète.
- `npm test` : 7 tests réussis sous Chromium avec adaptateur IPC de présentation ; les appels disque réels sont testés séparément dans Rust. Captures dans `artifacts/` (ignorées par Git, conservées comme artefact du workflow Interface).
- Inspection visuelle des deux panneaux en thèmes clair et sombre à 540 × 376 pixels de contenu (la fenêtre native ajoute sa barre de titre). Vérification complémentaire à 390 × 306. Les états de conflit et d’erreur font aussi l’objet de captures.
- `node --check ui/app.js` et formatage Rust.

## Windows et distribution

La pull request déclenche le workflow Windows qui exécute les tests moteur puis `npm run build -- --ci` pour produire l’installateur NSIS. Consulter les résultats et les artefacts du workflow depuis la [pull request](https://github.com/7Myo/ModShift/pull/1).

L’exécution graphique native n’a pas été effectuée dans ce cloud Linux. Restent à vérifier manuellement sur Windows :

- première installation et désinstallation NSIS, démarrage avec WebView2 ;
- dépôt depuis l’Explorateur et sélecteurs natifs ;
- Mica Windows 11, repli sur Windows 10 et transparence désactivée ;
- réduction, fermeture, redimensionnement, changement du thème système et mise à l’échelle ;
- fluidité et consommation mémoire avec les fichiers d’un utilisateur réel.

Aucune signature Authenticode n’est configurée. L’attestation du workflow, lorsqu’elle réussit, ne remplace pas une signature de l’exécutable.
