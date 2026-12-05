# API (partie 2 : données et API)

Serveur Axum 0.8 et SQLite (SQLx). Il garde les données, applique le moteur de progression et sert aussi le front construit.

## Lancer

- Prérequis : Rust 1.94 ou plus récent (édition 2024).
- Serveur avec données de démo : `DEMO=1 cargo run -p api`, puis ouvrir `http://127.0.0.1:3000`.
- Remettre la démo à zéro : `cargo run -p api -- reset-demo` (vide les tables de données, puis rejoue la démo).
- Variables d'environnement :
  - `DATABASE_URL` : base SQLite. Défaut `sqlite://demo.db?mode=rwc`.
  - `DEMO` : `1` active les comptes de démo et les routes `/api/demo/*`.
  - `WEB_DIST` : dossier du front construit. Défaut `apps/web/dist`.
- Écoute sur `127.0.0.1:3000` uniquement.
- Les variables `LLM_API_URL`, `LLM_API_KEY` et `LLM_MODEL` sont prévues, mais le serveur utilise pour l'instant la source IA fictive.

## Comptes de démo

- Prof : id 1 (« Mme Martin »).
- Élève démo : id 2, équipe A.
- Élèves : ids 3 à 11, en équipes A et B.
- Un cours, 3 notions et 30 questions validées, écrits à la main.
- Le compte se désigne par l'en-tête `X-Utilisateur-Id`. **Ce n'est pas une vraie authentification** : sans l'en-tête, ou hors mode démo, la réponse est 403. Ne pas mettre en ligne avec de vraies données.

## Routes

| Méthode et chemin | Rôle |
| --- | --- |
| GET `/api/comptes` | Liste des comptes de démo. |
| GET `/api/moi` | État du compte courant : solde, progrès, podium. |
| PUT `/api/moi/podium` | Choisir d'apparaître ou non au podium (204). |
| GET `/api/seances` | Jours disponibles de la semaine. |
| GET `/api/seances/{jour}` | Séance du jour, sans bonne réponse ni explication. |
| POST `/api/seances/{jour}/reponses` | Enregistrer une réponse, avec ses gains. |
| GET `/api/podium` | Top 3 de la semaine, plus le compte courant. |
| GET `/api/prof/tableau` | Réussite par notion et par élève (prof seulement). |
| POST `/api/match/depense` | Dépenser des munitions pour un match. |
| POST `/api/demo/jour-suivant` | Avancer la date du serveur d'un jour (`DEMO=1` seulement, 204). |

Les routes d'import de cours (`/api/prof/cours…`) viennent de la partie 3 et ne sont pas encore dans ce dossier.

Codes d'erreur : 400 entrée invalide, 403 interdit, 404 absent, 409 déjà répondu ou solde insuffisant, 500 erreur interne.

## Conventions

- Toutes les dates passent par `src/horloge.rs` (`aujourdhui`, `debut_semaine`, `jour_valide`). Aucun autre code ne lit l'heure.
- Munitions : les montants sont stockés positifs. Le sens est donné par le motif : `reussite`, `rattrapage` ou `depense`.
- Composition d'une séance : stockée dans `seances.questions_json`. Recharger la page ne change donc pas les questions.
- Réponse, progrès et munitions sont écrits dans une seule transaction.
- Les requêtes SQL sont toujours paramétrées.
- Moteur provisoire : `crates/core` contient encore des corps simples, avec les mêmes signatures. La partie 1 les remplacera.

## Tester

- `cargo test -p api` : tests d'intégration sur une base SQLite en mémoire (`src/test_util.rs`).
- Avant de rendre une étape : `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`.
