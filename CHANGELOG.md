# Historique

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
