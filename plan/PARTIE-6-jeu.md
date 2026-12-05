# Partie 6 : le match à la peinture

Lis d'abord `CONTRAT.md`.

**Mission :** un match 2D vu de dessus, court et lisible : un joueur et des bots.
**Dossiers :** `crates/game`, `apps/web/src/jeu`.
**Démarrage :** immédiat. Les règles dans `crates/game` n'ont besoin de rien d'autre. L'écran est `jeu::Page`, déjà relié ; le solde vient de `crate::client`.

L'univers, les personnages et le style doivent être originaux : ne pas imiter un jeu de peinture existant.

## Étapes

1. **Règles.** Dans `crates/game`, sans affichage : grille, déplacements, tirs, cases peintes, score A contre B, fin du match. Hasard à graine fixe.
2. **Bots.** Comportement simple. Nombre égal de joueurs par équipe.
3. **Affichage.** Canvas avec web-sys, boucle d'animation, arrêt propre en quittant l'écran.
4. **Commandes.** Tactile d'abord, clavier pour la démo.
5. **Munitions.** Chaque tir consomme une munition ; la dépense est envoyée à l'API en fin de match. Définir quoi faire si l'envoi échoue.
6. **Rendu.** Couleurs, effets, écran de résultat.

## Équilibrage à proposer à l'équipe

Fixer un nombre maximum de munitions utilisables par match, pour qu'un élève très en avance n'écrase pas la partie. Prévoir aussi une action à 0 munition (se déplacer, capturer lentement) pour que personne ne soit exclu.

## Critères d'acceptation

- [ ] Un match dure environ 90 secondes.
- [ ] Même graine et mêmes commandes : même résultat (testé).
- [ ] Impossible de tirer sans munition.
- [ ] Les deux équipes se distinguent autrement que par la couleur.
- [ ] Fluide sur un téléphone de milieu de gamme.
