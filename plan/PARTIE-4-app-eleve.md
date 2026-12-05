# Partie 4 : application élève

Lis d'abord `CONTRAT.md`.

**Mission :** une séance de 5 minutes agréable sur téléphone, et le podium.
**Dossiers :** `apps/web` sauf `src/prof` et `src/jeu`.
**Dépend de :** les types `shared` (déjà posés). Utiliser de fausses réponses tant que l'API n'est pas prête.

## Étapes

1. **Build web (avant H+2, prioritaire).** Installer la cible `wasm32-unknown-unknown` et Trunk, afficher une page Leptos, configurer le renvoi de `/api` vers le serveur local. Signaler tout de suite si une dépendance de `apps/web` ne compile pas en WebAssembly.
2. **Coquille.** Navigation, choix du compte de démo, client API qui ajoute l'en-tête. Réserver les entrées vers les écrans prof et jeu, et publier le client pour les parties 5 et 6.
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
