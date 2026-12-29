# ModShift 1.6.0 en images

## Déposer un pack

![Accueil](drop-home.png)

## Changer de pack graphique

Deux dossiers de test nommés Jour et Nuit contiennent chacun un fichier `citizen/common/data/visualsettings.dat` différent. Le premier dépôt crée les sous-dossiers manquants. Le second remplace le fichier déjà géré. Cliquer sur Jour ou Nuit rétablit le contenu du profil correspondant.

![Profils graphiques](live-profiles.png)

## Appliquer des graphismes et des sons ensemble

Dans le second essai, chaque pack contient aussi une archive `WEAPONS_PLAYER.rpf`. Le premier remplacement de l’original GTA V attend une confirmation. Les changements suivants passent directement d’un profil à l’autre.

![Confirmation du premier remplacement](mix-confirm.png)

Les sauvegardes Citizen contiennent uniquement la partie graphique. Pour basculer aussi le son, choisissez le profil complet Jour ou Nuit.

![Profils mixtes](mix-profiles.png)

## Annuler et éviter un conflit

Après Jour → Nuit → Jour, **Revenir en arrière** restaure Nuit dans les deux jeux.

![Retour arrière](mix-undo.png)

Une modification externe de l’archive audio empêche la bascule avant toute écriture. Le chemin temporaire correspond au disque de test Linux.

![Conflit détecté](mix-conflict.png)

## Conditions du test

L’accueil utilise des données de démonstration. Les cinq autres captures proviennent de l’interface dans Chromium reliée au moteur Rust par un adaptateur local de test qui reprend le traitement des requêtes de l’application. Les événements de dépôt sont simulés. Les fichiers sont réellement copiés et relus dans des répertoires temporaires. Le scénario mixte a été rejoué avec des ZIP contenant un dossier intermédiaire.

Ces fichiers synthétiques vérifient les destinations, les changements de contenu et la restauration. Le chargement par les jeux, la qualité des mods et le glisser-déposer natif Windows restent à vérifier sur un PC équipé.
