# Validation et périmètre de la version 1.0

La version 1.0 stabilise le gestionnaire local de fichiers. Elle ne prétend pas installer tous les formats de mods ni reconstituer des originaux absents. Les limites de formats, de Vanilla et de validation en jeu sont celles du README.

Contrôles locaux : 44 tests moteur, compilation croisée Windows, 20 tests d’interface, audit npm et RustSec sans vulnérabilité connue. Quatre dépendances transitives restent non maintenues. La CI Windows ajoute un test de fichier verrouillé et compile l’installateur NSIS. Les tests de copie/restauration utilisent de vrais fichiers synthétiques sur disque. Les captures utilisent l’adaptateur de test de l’interface.

Corrections : boutons conformes à la version des sauvegardes GTA, contrôle de version à la confirmation, conservation de l’annulation sans changement, confirmation sans fausse annonce de sauvegarde et suppression des statuts permanents.

Les essais manuels Windows (Explorateur, WebView2, composition, installateur sur poste utilisateur) et les essais avec des jeux réels restent à effectuer. Le binaire n’est pas signé Authenticode. L’attestation de build ne remplace ni cette signature ni ces essais. Aucun engagement d’absence totale de bogue n’est revendiqué.
