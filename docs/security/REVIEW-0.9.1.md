# Revue de sécurité 0.9.1

Périmètre : moteur local, journal, import ZIP, IPC Tauri, persistance, chemins et interface. Revue interne du code ; aucune certification externe.

## Constats corrigés

- Des commandes de l’ancienne interface permettaient encore de modifier les installations ou de lancer le nettoyage depuis l’IPC. Elles sont retirées du shell desktop. La restauration des anciens fichiers reste une commande dédiée sans destination arbitraire.
- Un chemin interne nécessaire à l’annulation pouvait être changé par l’ancienne API. Une destination référencée par l’annulation est maintenant protégée.
- Un journal JSON avec un compteur incohérent pouvait indexer hors de sa liste de pas. Le catalogue et le journal sont validés au chargement ; les données sont conservées en cas d’erreur.
- Une sauvegarde manquante pouvait n’être détectée qu’après le début d’une transaction. Toutes les cibles et toutes les sauvegardes sont maintenant vérifiées avant la première écriture.
- Un catalogue modifié ne doit pas permettre d’utiliser le dossier de données de ModShift comme destination. Le contrôle est répété au moment de la résolution des chemins.
- La lecture du catalogue est bornée à 64 Mio.

Les tests couvrent les régressions et les protections précédentes. Les fichiers importés ne sont jamais exécutés par ModShift. Le logiciel n’est pas un antivirus : installer un mod contenant du code implique toujours de faire confiance à son auteur.

Limite : les vérifications de chemins ne constituent pas une isolation face à un processus malveillant disposant déjà du même compte système et capable de remplacer des répertoires pendant une écriture. Aucun fonctionnement en administrateur n’est requis.
