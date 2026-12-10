# Reconnaissance et limites — 1.3.0

Le guide fourni par l’utilisateur distingue les ressources FiveM `citizen`, les packs client `mods`, et les sons dans le GTA original. L’image OpenIV montre aussi une édition interne d’archive, différente d’une copie de RPF complet. Aucun exécutable du lien HTTP de cette image n’a été téléchargé ou lancé.

Sources consultées :
- [Chargement des bibliothèques graphiques FiveM et restrictions ReShade](https://github.com/citizenfx/fivem/blob/master/code/components/rage-graphics-five/src/ReShadeFixups.cpp) : dossier plugins, versions bloquées et acquittement spécifique à la machine. ModShift ne l’ajoute pas.
- [Installateur officiel ReShade](https://github.com/crosire/reshade/blob/main/setup/MainWindow.xaml.cs) : configuration, chemins, CLI et archive de bibliothèques embarquée. Ce code n’est pas une preuve de compatibilité de la dernière version avec FiveM.
- [Runtime ReShade](https://github.com/crosire/reshade/blob/main/source/runtime.cpp) et [version 4.9.1](https://github.com/crosire/reshade/blob/v4.9.1/source/runtime.cpp) : chemins de textures, effets et techniques de preset.
- [Layer de SweetFX](https://github.com/CeeJayDK/SweetFX/blob/master/Shaders/SweetFX/Layer.fx) : LAYER_SOURCE, Layer.png, technique Layer. Le shader tiers n’est pas redistribué.

Le support du calque vise ce contrat existant : configuration ReShade et bibliothèque dxgi présentes, shader Layer.fx compatible installé, PNG valide et chemins dans le jeu. Le nom ou une forte transparence indique un calque probable. L’application utilise le chemin de textures et LAYER_SOURCE configurés, conserve les autres techniques du preset et sauvegarde les fichiers avant écriture. Elle ne prétend pas avoir testé leur rendu en jeu.

Le runtime ReShade absent n’est pas installé automatiquement. Le site officiel a refusé les requêtes de ce cloud avec HTTP 403 ; aucune installation silencieuse non vérifiée n’est proposée et aucune restriction FiveM n’est contournée. Les presets seuls, shaders personnalisés, chemins de textures externes et ressources à insérer dans un RPF demandent encore une prise en charge dédiée. Aucun fichier importé n’est exécuté.

Les tests synthétiques vérifient les copies réelles et leur annulation, un profil mixte FiveM/GTA audio, les racines de dossiers, l’édition des sources enregistrées et la préservation des réglages du preset. Ils ne remplacent pas un essai Windows avec le crosshair réel et la version ReShade de l’utilisateur.

Si plusieurs GTA correspondent, ModShift privilégie une sélection explicite ou le lien IVPath du client FiveM sélectionné. Des liens concurrents restent ambigus : aucun premier résultat arbitraire n’est installé.
