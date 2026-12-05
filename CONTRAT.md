# Contrat commun : 5 minutes par jour, une bataille par semaine

À lire par chaque agent avant sa partie. Un changement de ce contrat se décide à 6.

## Projet

- Hackathon Arena 1 « Education of Tomorrow » : 36 h, équipe de 6.
- Notation : originalité, rendu, qualité du code.
- Élève : chaque jour, une notion et quelques questions. Les réussites donnent des munitions pour un match 2D hebdomadaire à la peinture.
- Prof : importe un cours, valide les questions, voit les notions bloquantes.
- Podium : les 3 premiers de la semaine.

## Stack (Rust)

| Rôle | Choix |
| --- | --- |
| Front web mobile (PWA) | Leptos 0.8 en mode CSR, construit avec Trunk |
| Back | Axum 0.8 + Tokio |
| Base | SQLite + SQLx 0.9 |
| Jeu | Règles en Rust pur, dessin sur canvas avec web-sys |
| IA | API LLM appelée par le back seulement, réponses lues avec serde puis contrôlées |
| Qualité | cargo fmt, clippy, cargo test, GitHub Actions |

## Dépôt et propriétaires

Un agent ne modifie que ses dossiers.

| Partie | Dossiers |
| --- | --- |
| 1. Socle et moteur | `crates/core`, `crates/shared`, `.github`, `README.md`, `Cargo.toml` racine |
| 2. Données et API | `apps/api` sauf `src/routes/prof_cours.rs` |
| 3. Import et IA | `crates/ai`, `apps/api/src/routes/prof_cours.rs` |
| 4. App élève | `apps/web` sauf `src/prof` et `src/jeu` |
| 5. App prof | `apps/web/src/prof` |
| 6. Jeu | `crates/game`, `apps/web/src/jeu` |

Le dossier `crates/core` contient le paquet `moteur`, `crates/ai` le paquet `ia`, `crates/game` le paquet `jeu`.

Une dépendance à ajouter dans le dossier d'un autre : le demander à son propriétaire.

## Travailler à 6 en même temps

Aucune partie n'en attend une autre pour commencer. Une seule action vient avant : mettre le squelette dans un dépôt partagé (environ 15 minutes).

| Besoin venant d'une autre partie | Remplacement provisoire déjà posé | Remplacé par |
| --- | --- | --- |
| Règles du moteur | Corps simples dans `crates/core` | 1 |
| Génération IA | Source fictive dans `crates/ai` | 3 |
| Erreurs, compte courant, rôle prof | `apps/api/src/commun.rs` | 2 (le maintient) |
| Comptes de démo (prof 1, élève 2) | `apps/api/src/demo.rs`, avec `DEMO=1` | 2 |
| API vue par le front | Fausses données dans `apps/web/src/client.rs` | 4 |
| Navigation du front | Coquille dans `apps/web/src/main.rs` | 4 |

**Règle d'or :** on remplace le contenu, jamais les signatures.

Autres fichiers déjà posés : types dans `crates/shared`, schéma dans `apps/api/migrations/0001_init.sql`.

### Branchements

| Heure | Ce qu'on branche | Qui |
| --- | --- | --- |
| H+8 | Vrai moteur dans l'API | 1 et 2 |
| H+10 | Vrais appels à la place des fausses données | 4 et 2 |
| H+12 | Import et validation de bout en bout | 3, 5 et 4 |
| H+14 | Dépense de munitions du match | 6, 2 et 4 |

### Lancer le projet

- Serveur : `DEMO=1 cargo run -p api`
- Front, une fois : `rustup target add wasm32-unknown-unknown` puis `cargo install trunk --locked`
- Front : `cd apps/web && trunk serve`

Les parties 4, 5 et 6 installent ces outils dès le début.

Vérifié sur Linux avec Rust 1.97 : format, clippy, tests (aucun test écrit) et route `/api/comptes`.
**Non vérifié : la compilation WebAssembly, Trunk et l'affichage du front.** La partie 4 teste cela dans la première heure et prévient les parties 5 et 6.

## Règles du jeu

- Séance : 1 notion, 5 questions (moins s'il n'y en a pas assez).
- Une seule réponse par question et par jour.
- Première réussite d'une question : 10 munitions.
- Réussite d'une question ratée auparavant : 15 munitions au lieu de 10.
- Question déjà réussie : 0 munition.
- Plafond : 300 munitions gagnées par semaine (lundi à dimanche), selon la date réelle de la réponse.
- Difficulté de 1 à 3, par notion : monte après 3 réussites de suite, baisse après 2 échecs de suite. Les compteurs repartent à zéro après un changement de niveau ; une réussite remet les échecs à zéro, et inversement.
- Une question ratée revient le lendemain.
- Les jours manqués sont rattrapables dans la semaine en cours.
- Podium : 10 points par séance terminée, 5 par erreur corrigée, sur la semaine. Top 3 seulement, plus ses propres points. Ex aequo départagés par pseudo.

## Vie privée

- Le podium est désactivé par défaut : chaque élève choisit d'y apparaître.
- Le podium mesure la régularité, jamais le niveau ni le taux de réussite.
- Aucun élève ne voit le niveau, les réponses ou les munitions d'un autre.
- Comptes fictifs : un pseudo, rien d'autre.
- Aucune donnée d'élève envoyée à l'IA. Les explications sont générées avec les questions.
- Aucune clé d'API dans le dépôt ni dans le front.

## API

Tous les corps sont en JSON et utilisent les types de `shared`.
En démo, l'en-tête `X-Utilisateur-Id` désigne le compte. **Ce n'est pas une vraie authentification** : à dire au jury, et ne pas mettre en ligne avec de vraies données.
Les routes `/api/prof/*` répondent 403 à un élève.

| Méthode et chemin | Entrée | Sortie | Partie |
| --- | --- | --- | --- |
| GET `/api/comptes` | | `Vec<Utilisateur>` | 2 |
| GET `/api/moi` | | `MonEtat` | 2 |
| PUT `/api/moi/podium` | `VisiblePodium` | 204 | 2 |
| GET `/api/seances` | | `Vec<JourDisponible>` | 2 |
| GET `/api/seances/{jour}` | | `Seance` | 2 |
| POST `/api/seances/{jour}/reponses` | `ReponseRequete` | `ReponseResultat` | 2 |
| GET `/api/podium` | | `Podium` | 2 |
| GET `/api/prof/tableau` | | `TableauProf` | 2 |
| POST `/api/prof/cours` | `ImportCours` | `CoursImporte` | 3 |
| GET `/api/prof/cours/{id}/questions` | | `Vec<Question>` | 3 |
| PUT `/api/prof/questions/{id}` | `Question` | `Question` | 3 |
| POST `/api/match/depense` | `Depense` | `Solde` | 2 |
| POST `/api/demo/jour-suivant` | | 204 | 2 |

Erreurs : 400 entrée invalide, 403 interdit, 404 absent, 409 déjà répondu ou solde insuffisant.
Les routes `/api/demo/*` n'existent que si `DEMO=1`.

## Variables d'environnement (back)

`DATABASE_URL`, `DEMO`, `LLM_API_URL`, `LLM_API_KEY`, `LLM_MODEL`. Sans clé : source IA fictive.

## Jalons

| Heure | Attendu |
| --- | --- |
| H+0 | Dépôt partagé, tout le monde commence |
| H+2 | CI verte, build web testé |
| H+16 | Parcours complet, même moche, avec des questions écrites à la main |
| H+28 | Gel des fonctionnalités |
| H+32 | Vidéo de secours enregistrée, puis répétitions |

Après le gel, et seulement s'il reste du temps avant : boss de classe, puis multijoueur en temps réel.

## Git

Une branche par partie, petites demandes de fusion, fusion dès que la CI passe. Fusionner au moins toutes les 4 h.

## Consignes pour Claude Code

1. Lis ce contrat, puis le fichier de ta partie.
2. Pose tes questions.
3. Propose le détail de l'étape 1 avant de coder.
4. Avance une étape à la fois, lance les tests et attends la validation.
5. Ne modifie rien hors de tes dossiers. Si le contrat bloque, signale-le.
6. Avant de rendre une étape : `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`.
