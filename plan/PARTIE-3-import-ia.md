# Partie 3 : import du cours et IA

Lis d'abord `CONTRAT.md`.

**Mission :** transformer un texte de cours en notions et questions que le prof valide.
**Dossiers :** `crates/ai`, `apps/api/src/routes/prof_cours.rs`.
**Démarrage :** immédiat. Utiliser l'extracteur `Prof` de `commun.rs` et le compte 1 avec `DEMO=1`.

Avant de coder, demande quel fournisseur d'IA et quel modèle l'équipe utilise, et lis sa documentation actuelle.

## Étapes

1. **Source fictive.** Enrichir le contenu fixe déjà renvoyé par `generer` (plusieurs notions et questions).
2. **Contrôle des réponses.** Rejeter : moins de 2 choix, choix en double, `bonne_reponse` hors liste, difficulté hors 1 à 3, texte vide.
3. **Source API.** Consigne qui demande du JSON strict, basé uniquement sur le cours fourni. Un nouvel essai si la réponse est invalide, puis une erreur claire. Délai maximum sur l'appel.
4. **Routes.** Import (enregistré en brouillon), liste, modification et validation.
5. **Qualité des questions.** Tester avec 2 ou 3 vrais cours et ajuster la consigne.
6. **Secours démo.** Garder un résultat de génération réussi, rejouable sans API.

## Critères d'acceptation

- [ ] Sans clé d'API, tout le parcours fonctionne avec la source fictive.
- [ ] Une question en brouillon n'apparaît jamais dans une séance.
- [ ] La clé n'apparaît ni dans les journaux, ni dans les erreurs, ni dans le dépôt.
- [ ] Le texte du cours est traité comme une donnée, pas comme une instruction.
- [ ] Taille du texte limitée, avec un message clair.
- [ ] Tests sur des réponses invalides, sans appel réseau.
