# Audit interne 0.9.2

Date : 9 décembre 2026. Ce rapport décrit une revue interne et des contrôles automatisés, pas un audit indépendant ni une garantie d’absence de failles.

## Menaces considérées

Archives et fichiers malformés, chemins traversants, doublons, liens, métadonnées excessives, changement d’un fichier entre confirmation et installation, catalogue endommagé, sauvegarde manquante, interruption du processus, injection de texte dans l’interface et provenance d’un installateur publié.

## Contrôles

- Les ZIP classiques sont prévalidés avant la construction du catalogue ZIP : 6 000 entrées au maximum, table centrale de 16 Mio au maximum, bornes et tailles cohérentes. ZIP64 et multi-volumes sont refusés. Les limites de décompression restent 4 Gio au total et 2 Gio par fichier, avec un ratio maximal et une profondeur maximale.
- Les chemins sont relatifs, sans noms réservés Windows, flux alternatifs, composants traversants ou liens. Les cibles sont vérifiées avant les transactions et avant chaque écriture.
- Les originaux et les copies sont identifiés par SHA-256. Une confirmation périmée ou une modification externe bloque le remplacement ou l’annulation.
- Le WebView charge uniquement les scripts et ressources locaux. La CSP interdit les cadres, objets, URL de base et soumissions de formulaire externes. Le texte provenant des profils et fichiers est inséré via textContent.
- Les actions GitHub sont verrouillées sur des SHA de commit. Les identifiants de checkout ne restent pas dans le dépôt. Les pull requests ne produisent pas d’attestation de distribution.
- La publication vérifie un build réussi du même dépôt, issu d’un push ou déclenchement manuel, le code et le workflow Windows identiques au tag, puis l’attestation de l’installateur. Les paramètres du workflow passent par des variables citées et le tag est validé.

## Résultats automatisés

`npm audit` : aucune vulnérabilité connue. `cargo audit` a initialement signalé neuf avis, concernant serde_json 1.0.154 et zip 4.6.1. Après migration vers serde_json 1.0.157, zip 9.9.0 et serde 1.0.230 (les versions serde 1.0.229 étaient retirées du registre), le relevé ne signale plus de vulnérabilité connue ni de version retirée.

Quatre avertissements de maintenance persistent : chrono, zbus_names, zvariant et zvariant_derive, dépendances transitives de Tauri et de ses dialogues. Ce sont des avertissements de maintenance, pas une preuve d’exploitation. Ils sont conservés sans masquage dans le rapport JSON ; leur remplacement dépend des versions amont.

Les résultats avant et après correction sont joints dans ce dossier. Les tests de non-régression couvrent les nouvelles bornes ZIP et les corrections 0.9.1.

## Limites

Un mod peut contenir du code chargé plus tard par le jeu : copier un fichier n’atteste pas de son innocuité. ModShift ne lance aucun fichier importé. Aucun antivirus ou bac à sable pour les mods n’est fourni.

Un processus malveillant disposant du même compte système peut altérer les fichiers et les répertoires ; les contrôles ne sont pas une frontière de sécurité contre ce processus. L’application ne demande pas les droits administrateur.

Les tests synthétiques ne démontrent ni le rendu d’un mod en jeu ni sa compatibilité avec un serveur FiveM. Les essais Windows interactifs, la signature Authenticode et les tests en jeu restent hors de la validation cloud.
