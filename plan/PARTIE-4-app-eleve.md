# Partie 4 : application élève

Lis d'abord `CONTRAT.md`.

**Mission :** une séance de 5 minutes agréable sur téléphone, et le podium.
**Dossiers :** `apps/web` sauf `src/prof` et `src/jeu`.
**Démarrage :** immédiat, avec les fausses données de `client.rs`.

## Étapes

1. **Build web (première heure, prioritaire).** Installer la cible `wasm32-unknown-unknown` et Trunk, afficher une page Leptos, configurer le renvoi de `/api` vers le serveur local. Signaler tout de suite si une dépendance de `apps/web` ne compile pas en WebAssembly.
2. **Coquille.** Compléter la navigation déjà posée avec le choix du compte de démo. Vers H+10, remplacer les fausses données de `client.rs` par de vrais appels qui ajoutent l'en-tête, sans changer les signatures.
3. **Séance.** Questions une par une, correction, explication, munitions gagnées.
4. **Accueil.** Jours de la semaine à rattraper, solde, accès au match.
5. **Podium.** Top 3, mes points, case « apparaître au podium » décochée par défaut.
6. **PWA et finition.** Manifeste, icône, style commun, bouton « jour suivant » en mode démo.

## Critères d'acceptation

- [ ] Utilisable sur un écran de 360 px de large.
- [ ] Un double appui n'envoie pas deux réponses.
- [ ] Erreur réseau : message et bouton pour réessayer.
- [ ] Recharger la page reprend la séance.
- [ ] Gros boutons, contraste lisible, la couleur n'est jamais le seul signal.
- [ ] Pas de vies, pas d'énergie, pas de blocage.
