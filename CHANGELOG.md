# Historique

## 1.6.0 — Installation par dépôt et changement de profil
- Création automatique du profil depuis l’accueil et bascule en un clic entre les fichiers gérés.
- Accès séparé aux détails et indication du dernier profil appliqué dans la capsule.
- Aperçu du jeu et du dossier avant remplacement d’un original.
- Conservation des archives audio et des effets dans les packs mixtes Citizen et GTA V.

## 1.5.0 — Nettoyage des caches FiveM
- Option dédiée dans les paramètres, avec taille des caches et confirmation.
- Avertissement sur le retéléchargement des ressources et les ralentissements possibles.
- Protection des fichiers du jeu, des réglages, des mods et des profils.
- Contrôle du jeu fermé, des liens et des changements intervenus après l’aperçu.

## 1.4.3 — Amélioration des thèmes
- Miniatures HTML des vrais composants de l’application et feuille de style partagée.
- Textes remplacés par des traits neutres ; vrais panneaux, capsules, icônes et boutons.
- Isolation des aperçus et libération à la fermeture des palettes.

## 1.4.2 — Profils et sélecteur commun
- Action de création centrée sans profil et rapprochée de la liste lorsqu’elle est remplie.
- Un seul bouton et sélecteur Windows natif commun pour fichiers et dossiers.
- Miniatures de palettes proportionnées même dans une fenêtre maximisée.

## 1.4.1 — Fenêtre plus confortable
- Ouverture centrée en 800 × 600 pixels logiques au lieu de 540 × 460.
- Redimensionnement et disposition à deux panneaux conservés.

## 1.4.0 — Installation Layer et fichiers lisibles
- Installation locale silencieuse et annulable de ReShade 4.9.1 x64 sur FiveM Legacy sans configuration graphique existante.
- Ajout du shader Layer absent dans un ReShade configuré, sans remplacer de shader inconnu.
- Retrait des prédictions de rôle des fichiers ; noms, chemins et formats conservés.
- Tests de staging, persistance, édition, annulation et refus des changements externes.

## 1.3.1 — Icône de l’installateur
- Logo ModShift explicitement intégré au fichier EXE de l’installateur NSIS.

## 0.8.0 — Refonte des surfaces
- Remplacement complet du tableau de bord par deux panneaux à dimensions animées.
- Thèmes système, contraste sobre, réduction des animations et de la transparence.
- Profils associés à un dossier, sélection persistante et édition contextuelle.
- Installation directe utilisant le staging ZIP sécurisé et le journal de restauration existants.

## 0.8.1 — Sécurité et interactions natives
- Confirmation liée aux empreintes des fichiers cibles ; refus si les cibles changent.
- Annulation persistante, conservation après un dépôt composé uniquement de doublons.
- Sélecteurs natifs, dépôt Tauri, dossiers et menus contextuels raccordés.
- Mica Windows optionnel, repli opaque, navigation clavier et tests des deux thèmes.
- 16 tests Rust réussis, dont 3 nouveaux tests des profils et installations directes.

## 0.9.0 — Livraison Liquid Glass
- Vérification croisée du shell Tauri pour Windows GNU réussie.
- Tests additionnels de migration des anciens catalogues, extraction ZIP multi-fichiers, conflits et erreurs persistantes.
- Captures claires/sombres inspectées ; ajustement du partage continu des dimensions et du nom suggéré depuis un dossier mods.
- Suppression des anciennes ressources visuelles, formatage des sources et README réécrit.
- Workflows de compilation Windows/NSIS et tests d’interface sur les pull requests.
- Dernière vérification : refus d’ouvrir un dossier de profil remplacé par un fichier ; 19 tests moteur et 7 tests d’interface réussis.
- Vérification de l’empreinte de l’original pendant sa sauvegarde avant remplacement.

## 0.9.1 — Revue de sécurité
- IPC réduit aux fonctions utilisées et restauration legacy bornée.
- Validation du catalogue et du journal ; limite de lecture du catalogue.
- Vérification préalable des sauvegardes et protection des chemins d’annulation.
- Suppression des commentaires du code source.
- 21 tests moteur et contrôle de compilation Windows réussis.

## 0.9.2 — Audit de sécurité
- Neuf avis RustSec corrigés par les mises à jour de serde_json et zip ; versions serde retirées remplacées.
- ZIP prévalidés avant allocation, politique CSP renforcée et actions GitHub verrouillées sur SHA.
- Distribution restreinte aux builds de confiance avec vérification d’attestation.
- 22 tests moteur réussis ; zéro vulnérabilité connue détectée par npm audit et cargo audit. Quatre avertissements de maintenance transitifs restent documentés.

## 0.9.3 — Cohérence de l’interface
- Suppression du numéro de version et du compteur décoratif dans la fenêtre.
- Pluriels naturels, détails des conflits, erreurs de formulaire conservées sur place et état de récupération explicite.
- Actions désactivées pendant une écriture, sans bloquer la fenêtre ni confondre sélection et progression.
- Duplication avec nom disponible, sélection immédiate et conservation de la destination d’annulation après un changement de dossier.
- 23 tests moteur et 11 tests d’interface réussis ; nouvelles captures inspectées.

## 0.9.4 — Scénarios de mods synthétiques
- 18 scénarios réels sur disque couvrant tracers, bloodfx, armes, sons, graphismes et textures dans trois arborescences de jeu.
- Routage des packs FiveM reconnus vers mods à la racine du client ; refus des destinations de jeu incompatibles.
- Conflits de ressources déclarées contrôlés entre nouveaux packs et packs RPF voisins reconnus.
- Formats RAR, 7z et OIV refusés explicitement ; limite de ressources déclarées.
- 31 tests moteur réussis. Capture de formulaire reprise après la fin de la transition.

## 0.9.5 — GitHub officiel et captures
- Bouton discret vers https://github.com/7Myo, ouvert via la commande native à URL fixe.
- Logo officiel mark-github-16 de primer/octicons, tracé inchangé et licence conservée.
- Focus du formulaire ajusté et duplication respectant les caractères Unicode.
- 12 tests d’interface réussis, contrôle de compilation Windows réussi, cinq captures renouvelées et inspectées.

## 0.9.6 — Documentation et livraison
- README réécrit autour des actions utilisateur, avec captures actualisées et formats pris en charge.
- Limites des scénarios synthétiques, données conservées, restauration legacy et sécurité expliquées clairement.
- Versions alignées, vérification des commentaires source, rapports de validation et liens locaux contrôlés.
- 31 tests moteur locaux et 12 tests d’interface réussis ; compilation de contrôle Windows et audit des dépendances réussis.
- Publication de l’installateur avec contrôle d’attestation et empreinte SHA-256.

## 0.9.7 — Logo B et états Vanilla
- Logo B décliné en SVG et icônes Windows/macOS/PNG, intégré en haut à gauche.
- Profils Vanilla protégés pour les installations reconnues, jamais certifiés depuis un état inconnu.
- Référence propre versionnée, sauvegardes de configuration, aperçu puis restauration avec sauvegarde préalable.
- Conservation des réglages, sauvegardes personnelles et caches ; distinction des sauvegardes partielles.
- 35 tests moteur et 14 tests d’interface réussis, contrôle de compilation Windows et captures renouvelées.
- Licence MIT existante conservée et explicitée.

## 0.9.8 — Configuration préexistante et références officielles
- Recherche documentée : vérification des launchers, cache Cfx versionné et distinction entre état initial et Vanilla.
- Sauvegarde complète de la configuration inventoriée sans la certifier propre ; contrôle de place libre.
- Proposition de sauvegarde dans la création de profil et liens fixes vers les aides officielles.
- Contrôle de version GTA V répété avant restauration ; catalogue borné aussi à l’enregistrement.
- Boutons Vanilla réorganisés et aide repliable ; 37 tests moteur et 16 tests d’interface réussis.

## 0.9.9 — Profils depuis Vanilla et inventaire
- Nouveaux profils de jeu construits depuis une référence Vanilla, sans héritage du pack actif.
- Ajout à une configuration uniquement depuis l’action explicite Mettre à jour.
- Activation transactionnelle avec aperçu, sauvegarde préalable et annulation persistante.
- Inventaire recherchable : ajouts, modifications, retraits, chemins, format, rôle probable et preuves.
- Boutons et liste de profils simplifiés, détails repliables, thèmes et dimensions compactes vérifiés.
- Contrôle de version des sauvegardes GTA et normalisation des chemins Windows sans collisions ambiguës.
- 42 tests moteur locaux et 19 tests d’interface ; Windows ajoute le test de fichier verrouillé.

## 1.0.0 — Stabilisation et présentation
- Suppression du statut permanent au repos ; espace des panneaux stable entre les notifications.
- Restauration indisponible pour les sauvegardes GTA d’une autre version, y compris dans les boutons.
- Confirmation adaptée aux configurations déjà appliquées, sans fausse promesse de sauvegarde.
- Tests de changement de version après aperçu et de préservation de l’annulation sans changement.
- 44 tests moteur locaux, 45 sur Windows et 20 tests d’interface ; galerie de treize captures et documentation actualisée.

## 1.0.1 — Mise à jour depuis GitHub
- Bouton conditionnel dans l’en-tête : nouvelle release installable ou code non publié.
- Téléchargement Windows borné, SHA-256 obligatoire issu de l’API GitHub, source officielle imposée.
- Installation NSIS silencieuse sur clic, redémarrage et verrouillage du moteur pendant le lancement.
- Vérification périodique discrète, fonctionnement hors ligne préservé.
- Tests de versions, manifeste hostile, empreinte manquante, taille excessive et actions du bouton.

## 1.1.0 — Profils constitués de fichiers
- Collecte multi-emplacements, nom puis création sans écriture dans le jeu.
- Actions explicites Appliquer, Modifier, Supprimer et retour aux fichiers.
- Application transactionnelle, aperçu lié aux fichiers et annulation cohérente des packs.
- Profils de base masqués sans suppression des données ; sauvegarde actuelle proposée.
- Palette minérale, grain léger et relief des boutons, animation des deux panneaux conservée.
- 52 tests moteur locaux et 16 tests d’interface adaptés au nouveau parcours.

## 1.1.1 — Navigation sans défilement
- Listes paginées selon la hauteur disponible, y compris les longues collections.
- Destination, sauvegarde et confirmation dans des étapes dédiées.
- Détails et textes longs accessibles par pages, sans barre de défilement.
- 18 tests d’interface, dont contrôles de débordement à 390 × 350, 540 × 460 et 800 × 600.

## 1.2.0 — Paramètres d’apparence
- Douze palettes avec miniatures du squelette de la fenêtre et sélection persistante.
- Thème système et préférence d’animations réduites, sans perdre les fichiers en cours.
- Icônes SVG, logo sans fond et icônes d’application régénérées.
- Police Inter locale sous OFL et transitions de couleurs sans éclaircissement transitoire.
- 25 tests d’interface, dont toutes les palettes à 390 × 350 et les vues après application.
- README et galerie de 34 captures actualisés.

- Contrôle final 1.2.0 : erreurs paginées en petite fenêtre sans perte du brouillon et contraste des textes secondaires renforcé.

- Une autre installation peut être localisée même lorsqu’un jeu est déjà détecté ; elle est sélectionnée sans perte du brouillon.

## 1.3.0 — Dossiers et reconnaissance
- Sélecteur natif multi-dossiers, mélangé avec les fichiers et dépôts existants.
- Routage par arborescence et formats : citizen, effets, timecycle, HUD, RPF client et audio GTA.
- Profils multi-destinations, lien GTA/FiveM et absence de question générique quand le routage est déterminé.
- Calque PNG avec Layer.fx/ReShade existants : texture, activation du preset, réglages conservés et annulation.
- Documentation non installée et édition des packs enregistrés corrigée.
- SVG dédié aux paramètres ; 55 tests moteur locaux et 28 tests d’interface.
- Runtime ReShade absent et édition interne OpenIV non automatisés ; limites explicites.
