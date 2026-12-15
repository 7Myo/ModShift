# Nettoyage des caches FiveM

L’option sert à dépanner des problèmes de ressources locales. Elle ne garantit aucune amélioration de FPS et n’est pas un entretien périodique recommandé. Les caches évitent des téléchargements répétés ; leur reconstruction peut allonger les connexions et le chargement des textures, avec des saccades temporaires. Un problème de serveur, de pilote ou de pack ne sera pas forcément résolu par ce nettoyage.

## Sources consultées

Le code public de FiveM, révision `723bd13328f98daeabe08b4faf442d7d509e28f3`, permet de distinguer les emplacements et leur rôle :

- [ViabilityChecks.cpp](https://github.com/citizenfx/fivem/blob/723bd13328f98daeabe08b4faf442d7d509e28f3/code/client/launcher/ViabilityChecks.cpp) : la migration sépare `data/cache`, `data/server-cache`, `data/server-cache-priv`, `data/game-storage` et `data/nui-storage`.
- [CachedResourceMounter.cpp](https://github.com/citizenfx/fivem/blob/723bd13328f98daeabe08b4faf442d7d509e28f3/code/components/citizen-resources-client/src/CachedResourceMounter.cpp) : stockage des ressources dans `data/server-cache`.
- [ResourceCache.cpp](https://github.com/citizenfx/fivem/blob/723bd13328f98daeabe08b4faf442d7d509e28f3/code/components/citizen-resources-client/src/ResourceCache.cpp) : base de cache et ressources locales.
- [ResourceCacheDeviceV2.cpp](https://github.com/citizenfx/fivem/blob/723bd13328f98daeabe08b4faf442d7d509e28f3/code/components/citizen-resources-client/src/ResourceCacheDeviceV2.cpp) : téléchargement, vérification et récupération des ressources manquantes ou corrompues.
- [GameCache.cpp](https://github.com/citizenfx/fivem/blob/723bd13328f98daeabe08b4faf442d7d509e28f3/code/client/launcher/GameCache.cpp) : `data/game-storage` contient des fichiers du jeu et n’est pas inclus dans cette opération.

Ces sources décrivent le fonctionnement des caches ; elles ne prouvent pas qu’un nettoyage améliore les performances de tous les utilisateurs.

## Périmètre de ModShift

Après validation de l’installation FiveM et vérification des processus du jeu, l’aperçu inventorie uniquement le contenu des trois dossiers autorisés : `data/cache`, `data/server-cache` et `data/server-cache-priv`. Le sous-dossier historique `data/cache/game` est préservé. Les autres caches, réglages, sessions d’interface, fichiers du jeu et profils ne sont pas inclus.

L’aperçu est lié à une installation, un jeton et un inventaire de chemins, tailles, types et dates de modification. Le nettoyage revérifie l’installation et l’inventaire avant la première suppression. Les liens, points de jonction, fichiers spéciaux et collisions de chemins sont refusés. Les données ModShift, dossiers de profils et fichiers gérés ne peuvent pas être nettoyés comme des caches.

Les suppressions restent dans les emplacements autorisés. Elles ne sont pas sauvegardées dans les blobs des profils et ne peuvent pas être annulées. Un verrou ou un changement pendant l’opération peut interrompre un nettoyage partiel ; l’erreur précise le nombre de fichiers déjà supprimés. Les données d’activation et d’annulation des profils ne sont pas modifiées.

## Vérification

Les tests créent et suppriment de vrais fichiers dans des arborescences FiveM synthétiques. Ils couvrent les trois emplacements, les données préservées, la confirmation, les changements après aperçu, les liens sous Unix, les fichiers verrouillés sous Windows, les destinations de profils et le déplacement de l’installation. Les tests d’interface vérifient l’avertissement, l’annulation, les caches vides, les erreurs, plusieurs clients et la localisation manuelle.

Aucun jeu ni aucune connexion à un serveur FiveM n’a été exécuté dans le cloud. Les durées de reconstruction, le rendu des textures et les effets sur une session réelle ne sont donc pas mesurés ici.
