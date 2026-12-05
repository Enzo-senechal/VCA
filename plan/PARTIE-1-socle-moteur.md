# Partie 1 : socle et moteur de progression

Lis d'abord `CONTRAT.md`.

**Mission :** un dépôt sain pour tous, et les règles du jeu en fonctions pures et testées.
**Dossiers :** `crates/core`, `crates/shared`, `.github`, `README.md`, `Cargo.toml` racine.
**Démarrage :** immédiat. Les corps provisoires du moteur sont à remplacer avant H+8.

## Étapes

1. **Socle (dès le début).** Pousser le squelette (les autres commencent aussitôt), vérifier que la CI passe, protéger la branche principale, écrire un README (installation, lancement, variables).
2. **Réponses.** Écrire `appliquer_reponse` : munitions, plafond, difficulté, retour le lendemain. Retirer `#![allow(unused_variables)]` et les mentions PROVISOIRE quand tout est écrit.
3. **Séance.** Écrire `composer_seance` : révisions dues d'abord, puis questions du niveau, puis niveaux voisins. Même entrée, même résultat.
4. **Rattrapage et podium.** Écrire `jours_rattrapables` et `points_podium`.
5. **Appui.** Relire les fusions, aider à l'intégration, tenir le jalon H+16.

## Critères d'acceptation

Un test pour chacun de ces cas :

- [ ] Première réussite : 10 munitions.
- [ ] Réussite après un échec : 15 munitions.
- [ ] Question déjà réussie : 0.
- [ ] À 295 munitions dans la semaine, une réussite n'en donne que 5.
- [ ] 3 réussites de suite montent le niveau, sans dépasser 3.
- [ ] 2 échecs de suite le baissent, sans passer sous 1.
- [ ] Une question ratée est due le lendemain.
- [ ] Un lundi, seul le lundi est disponible ; un dimanche, les 7 jours.
- [ ] Changement de mois et d'année dans la même semaine.

Le moteur ne lit jamais l'horloge, la base ni le réseau.
