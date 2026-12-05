# Partie 3 : import du cours et génération IA

Le paquet `ia` (dossier `crates/ai`) transforme le texte d'un cours en notions et questions. Le prof les relit puis les valide. Aucune donnée d'élève n'entre dans ce module.

## Ce qui est fait

- `ia::generer` prend un texte de cours et renvoie des notions, chacune avec ses questions. Le texte est vérifié (non vide, 20 000 caractères au plus, `TAILLE_MAX_COURS`).
- La source fictive (`crates/ai/src/fictif.rs`) renvoie 3 notions de 4 questions chacune, sans réseau et sans clé.
- Le contrôle (`crates/ai/src/controle.rs`) refuse : moins de 2 choix, choix en double (espaces et casse ignorés), `bonne_reponse` hors de la liste, difficulté hors de 1 à 3, énoncé ou choix ou explication vide.
- Les routes de `apps/api/src/routes/prof_cours.rs` enregistrent les questions en brouillon. Un brouillon n'apparaît jamais dans une séance.

## Routes prof

- `POST /api/prof/cours` : importe un cours, génère, enregistre le cours et ses questions en brouillon.
- `GET /api/prof/cours/{id}/questions` : liste toutes les questions du cours, tous statuts confondus.
- `PUT /api/prof/questions/{id}` : modifie une question. Le contenu passe par le même contrôle, puis le statut peut passer à `Validee`.
- Un élève reçoit 403 sur ces trois routes.
- Erreurs, avec un corps `{"erreur": "..."}` :
  - 400 : texte vide ou trop long, question invalide.
  - 404 : cours ou question absent.
  - 502 : appel à l'API impossible.
  - 503 : source IA non configurée.

## Configuration

- Sans `LLM_API_KEY`, la source fictive est utilisée.
- Avec `LLM_API_KEY`, la source API est choisie, mais elle n'est pas encore branchée : la génération renvoie 503 « La génération par IA n'est pas disponible. ».
- Le fournisseur réel (OVHcloud AI) sera branché en fin de projet via `LLM_API_URL`, `LLM_API_KEY` et `LLM_MODEL`.
- La clé n'est jamais écrite dans les journaux ni dans les messages d'erreur, et n'est pas dans le dépôt.
- Le texte du cours est traité comme une donnée, jamais comme une consigne.

## Pas encore fait

- Consigne JSON stricte pour la source API, nouvel essai en cas de réponse invalide, délai maximum sur l'appel.
- Essais sur de vrais cours.

## Tester

- `cargo test -p ia` : contrôle des questions, génération fictive, texte vide ou trop long.
- `cargo test -p api` : routes prof, droits élève, brouillons absents des séances.
