# Partie 5 : écrans du prof

Lis d'abord `CONTRAT.md`.

**Mission :** le prof importe, valide et voit où sa classe bloque.
**Dossiers :** `apps/web/src/prof`.
**Démarrage :** immédiat. Écrire dans le composant `prof::Page`, qui est déjà relié, et appeler `crate::client`.

## Étapes

1. **Maquette.** Les trois écrans avec des données fixes.
2. **Import.** Titre, texte collé, état d'attente, erreurs claires.
3. **Validation.** Relire, corriger, valider ou laisser en brouillon, question par question.
4. **Tableau de bord.** Réussite par notion et par élève, notions bloquantes en tête.
5. **Podium et rendu.** Soigner l'affichage sur grand écran pour la démo.

Aucune validation automatique : le prof lit chaque question.

## Critères d'acceptation

- [ ] La bonne réponse est visible et modifiable avant validation.
- [ ] Impossible d'importer deux fois en cliquant vite.
- [ ] Une modification non enregistrée est signalée.
- [ ] Moins de 5 réponses : afficher « pas assez de données » au lieu d'un pourcentage.
- [ ] La logique de tri et de calcul est dans des fonctions testées, hors des composants.
