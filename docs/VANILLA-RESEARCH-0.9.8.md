# Vanilla, configuration actuelle et sources officielles

Recherche effectuée le 9 décembre 2026.

## Conclusion pour ModShift

Vanilla représente les fichiers d’origine d’une version précise du jeu. L’état présent au premier lancement peut déjà contenir un pack ; il n’est donc jamais utilisé implicitement comme référence propre.

Une sauvegarde actuelle et une référence Vanilla sont deux objets distincts. Avec une référence, seules les différences et fichiers de mods nécessaires sont sauvegardés. Sans référence, une sauvegarde complète des fichiers inventoriés peut préserver les fichiers déjà remplacés avant ModShift ; elle reste marquée « origine non vérifiée », jamais « Vanilla ». Elle peut demander beaucoup d’espace. Les caches et données personnelles exclus de l’inventaire restent préservés.

Une référence fournie par l’utilisateur est contrôlée pour l’édition du jeu et, pour GTA V, l’identité de l’exécutable. Cela détecte une mauvaise version ; cela ne constitue pas une attestation cryptographique de propreté délivrée par Rockstar. Les empreintes de la référence sont conservées et revérifiées avant restauration.

## Sources consultées

- [Epic Games — vérification des fichiers](https://www.epicgames.com/help/en-US/c-Category_EpicGamesStore/c-EpicGamesStore_LauncherSupport/how-do-i-verify-game-files-in-the-epic-games-launcher-a000084923). L’article indique que les fichiers différents ou endommagés sont réparés et que les sauvegardes ne sont pas affectées. Une vérification n’est pas un inventaire de tous les ajouts laissés par des mods.
- [Steam Support — Verify Integrity of Game Files](https://help.steampowered.com/en/faqs/view/0C48-FCBD-DA71-93EB). Page d’aide officielle ouverte pour orienter vers la vérification gérée par Steam. La procédure détaillée n’a pas été extraite depuis le cloud ; l’application ouvre la page officielle dans le navigateur.
- [Rockstar — vérification des fichiers dans le launcher](https://support.rockstargames.com/articles/1LPrvXoriD2629aSKW2gnQ/how-to-verify-game-files-in-the-rockstar-games-launcher). Lien d’aide officiel proposé, sans automatisation du launcher ni déduction de son résultat.
- [Cfx — installation de FiveM](https://docs.fivem.net/docs/client-manual/installing-fivem/). Source d’installation du client ; ModShift n’exécute pas de programme téléchargé et ne supprime pas automatiquement les données du client.
- [Cfx — GameCache.cpp](https://github.com/citizenfx/fivem/blob/master/code/client/launcher/GameCache.cpp), objet Git consulté `1de067bad3ff67036a3b7f6d93248fef297e4635`. Les entrées du cache comportent des noms, empreintes et sources distantes. Ce mécanisme versionné ne constitue pas un manifeste universel de tous les fichiers Vanilla de toutes les installations GTA V et FiveM.

La documentation Cfx distingue également les environnements Legacy et Enhanced. Le contrôle conservateur des packs client RPF7 reconnus ne constitue pas une déclaration selon laquelle FiveM Enhanced n’existerait pas ; les formats ou packs non validés ne sont pas déclarés compatibles par déduction.

La page de protocole Steam sur le wiki Valve était bloquée par un défi anti-bot dans cet environnement ; aucun automatisme fondé sur cette page n’a été ajouté.

## Ce qui est intégré

- Profils Vanilla protégés pour les installations reconnues, avec disponibilité réelle des originaux affichée.
- Sauvegarde séparée d’une installation préexistante, même sans référence Vanilla.
- Proposition de sauvegarde lorsque le dossier choisi pour un nouveau profil correspond à une installation reconnue.
- Liens fixes vers les aides officielles Steam, Epic, Rockstar et FiveM.
- Référence propre distincte, aperçu des changements, sauvegarde automatique de l’état précédent et restauration transactionnelle.

Les originaux GTA V et FiveM ne sont pas redistribués avec ModShift. La licence MIT de l’application ne change pas la licence des fichiers des jeux. L’application n’annonce pas un retour Vanilla complet si elle ne dispose pas des originaux nécessaires.
