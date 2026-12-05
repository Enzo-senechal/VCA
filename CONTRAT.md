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

## Code déjà posé

- Types échangés : `crates/shared/src/lib.rs`.
- Signatures du moteur : `crates/core/src/lib.rs` (corps à écrire).
- Interface IA : `crates/ai/src/lib.rs` (corps à écrire).
- Schéma de base : `apps/api/migrations/0001_init.sql`.

Vérifié sur Linux avec Rust 1.97 : format, clippy, tests (aucun test encore) et démarrage du serveur.
**Non vérifié : la compilation WebAssembly et Trunk.** À tester dès la première heure (partie 4).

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
| H+2 | Dépôt partagé, CI verte, build web testé |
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
