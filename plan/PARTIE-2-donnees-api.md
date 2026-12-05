# Partie 2 : données et API

Lis d'abord `CONTRAT.md`.

**Mission :** le serveur qui garde les données et applique le moteur.
**Dossiers :** `apps/api` sauf `src/routes/prof_cours.rs`.
**Démarrage :** immédiat, avec le moteur provisoire. Ne pas tester les règles du jeu avant le vrai moteur.

## Étapes

1. **Base de démo.** Charger 1 prof, 1 classe d'élèves fictifs (équipes A et B), 1 cours, 3 notions et 30 questions validées écrites à la main. Prévoir une commande pour remettre la démo à zéro.
2. **Comptes et état.** `/api/moi`, sur le modèle de `/api/comptes`. Les erreurs et le contrôle du rôle sont dans `commun.rs`.
3. **Séances.** Les trois routes de séance. La composition est enregistrée : recharger la page ne change pas les questions. La notion du jour est la suivante dans l'ordre, puis on recommence au début.
4. **Munitions et podium.** Gains, dépense, `/api/podium`, `/api/moi/podium`.
5. **Tableau prof.** Réussite par notion et par élève. Notion bloquante : moins de 50 % de réussite sur au moins 5 réponses.
6. **Démo.** `/api/demo/jour-suivant` décale la date du serveur. Toute date passe par une seule fonction.
7. **Livraison.** Le serveur sert aussi les fichiers construits du front.

## Critères d'acceptation

- [ ] `Seance` ne contient jamais `bonne_reponse` ni `explication`.
- [ ] Répondre deux fois à une question le même jour : 409.
- [ ] Un jour hors de la semaine ou futur : 400.
- [ ] Réponse, progrès et munitions écrits dans une seule transaction.
- [ ] Dépenser plus que le solde : 409.
- [ ] Un élève sur `/api/prof/tableau` : 403.
- [ ] Un élève non consentant n'apparaît pas au podium.
- [ ] Requêtes SQL toujours paramétrées.
- [ ] Tests d'intégration sur une base SQLite en mémoire.
