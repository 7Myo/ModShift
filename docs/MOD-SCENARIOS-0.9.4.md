# Essais synthétiques FiveM et GTA V — 0.9.4

Ces tests exécutent de vraies copies, sauvegardes et restaurations dans des dossiers temporaires. Aucun fichier propriétaire du jeu n’est distribué. Les fichiers RPF, exécutables repères, configurations et sauvegardes sont entièrement synthétiques.

## Matrice observée

Chaque ligne vérifie : confirmation avant remplacement, contenu exact après copie et empreinte, doublon ignoré, profil restauré après redémarrage, annulation persistante, originaux, repères du jeu et sauvegarde personnelle préservés.

| Pack synthétique | Arborescence | Résultat |
|---|---|---|
| bloodfx | Enhanced | Réussi |
| bloodfx | FiveM | Réussi |
| bloodfx | Legacy | Réussi |
| graphics | Enhanced | Réussi |
| graphics | FiveM | Réussi |
| graphics | Legacy | Réussi |
| soundpack | Enhanced | Réussi |
| soundpack | FiveM | Réussi |
| soundpack | Legacy | Réussi |
| textures | Enhanced | Réussi |
| textures | FiveM | Réussi |
| textures | Legacy | Réussi |
| tracers | Enhanced | Réussi |
| tracers | FiveM | Réussi |
| tracers | Legacy | Réussi |
| weapons | Enhanced | Réussi |
| weapons | FiveM | Réussi |
| weapons | Legacy | Réussi |

## Vérifications complémentaires

- Un pack client FiveM reconnu est placé dans `mods/` si le profil cible directement la racine `FiveM.app`.
- Un pack client FiveM reconnu est refusé pour une racine GTA V identifiable. La restriction des clients FiveM liés à Enhanced reste en vigueur.
- Deux packs déclarant une même ressource sont refusés dans un import ; les archives RPF reconnues déjà présentes dans le même dossier de destination sont également examinées. Ce contrôle n’analyse pas tous les conflits possibles entre mods, notamment les archives chiffrées ou sans manifeste reconnu.
- Les formats RAR, 7z et OIV sont refusés explicitement : un fichier non installé ne produit pas de confirmation de réussite.
- Les collisions de chemins, ZIP hostiles, liens, confirmation périmée, sauvegarde manquante, récupération après arrêt de processus et fichiers verrouillés sous Windows sont couverts par la suite moteur.

## Limites importantes

Ce résultat démontre le fonctionnement des opérations de fichiers, pas la compatibilité des mods dans le moteur du jeu. Les chemins GTA des fixtures sont des exemples de paquets préparés, pas une recette universelle pour tous les auteurs de mods. ModShift ne réécrit pas les entrées internes d’un RPF, ne déchiffre pas les archives Rockstar, ne lance pas OpenIV et ne configure pas automatiquement un chargeur de mods.

Pour modifier un contenu interne à un RPF, fournir une archive de remplacement déjà préparée avec les outils adaptés. Pour les fichiers ordinaires et les ZIP, l’arborescence est conservée à partir du dossier sélectionné. Les règles et restrictions des serveurs FiveM continuent de s’appliquer.

Validation reproductible : `cargo test -p modshift-engine --locked -- --nocapture`. Les six tests `matrix_*` exécutent chacun les trois arborescences. Total observé après cette étape : 31 tests moteur réussis.
