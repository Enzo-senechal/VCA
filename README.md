# VCA : 5 minutes par jour, une bataille par semaine

Projet du Hackathon Arena 1 « Education of Tomorrow ».

- Élève : chaque jour, une notion et quelques questions. Les bonnes réponses donnent des munitions pour un match 2D hebdomadaire à la peinture.
- Prof : importe un cours, valide les questions, voit les notions bloquantes.

## Stack

- Front web mobile (PWA) : Leptos 0.8 en mode CSR, construit avec Trunk
- Back : Axum 0.8 et Tokio
- Base : SQLite avec SQLx 0.9
- Jeu : règles en Rust pur, dessin sur canvas avec web-sys
- IA : API LLM appelée par le back seulement, réponses lues avec serde puis contrôlées
- Qualité : cargo fmt, clippy, cargo test, GitHub Actions

## Structure

- `apps/api` : serveur Axum (API, base, comptes de démo)
- `apps/web` : application web (élève, prof, jeu)
- `crates/core` : paquet `moteur`, règles du moteur
- `crates/shared` : types partagés entre le back et le front
- `crates/ai` : paquet `ia`, génération des questions
- `crates/game` : paquet `jeu`, règles du match

## Installation

Prérequis :

- Rust stable
- La cible WebAssembly : `rustup target add wasm32-unknown-unknown`
- Trunk : `cargo install trunk --locked`

## Lancement

Serveur (depuis la racine du dépôt) :

```sh
DEMO=1 cargo run -p api
```

Sous PowerShell :

```powershell
$env:DEMO=1; cargo run -p api
```

Front, dans un second terminal :

```sh
cd apps/web && trunk serve
```

## Variables d'environnement

Elles concernent le back.

| Variable | Rôle |
| --- | --- |
| `DATABASE_URL` | Adresse de la base SQLite |
| `DEMO` | Si `1`, active les comptes de démo et les routes `/api/demo/*` |
| `LLM_API_URL` | Adresse de l'API LLM utilisée pour générer les questions |
| `LLM_API_KEY` | Clé de l'API LLM. Ne jamais la committer |
| `LLM_MODEL` | Modèle LLM demandé. Sans clé, la source IA est fictive |

## Avant une demande de fusion

Lancer les trois commandes à la racine du dépôt. La CI les relance.

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

Une branche par partie, de petites demandes de fusion, fusion dès que la CI passe.

## Avertissement

- En démo, l'en-tête `X-Utilisateur-Id` désigne le compte. Ce n'est pas une vraie authentification.
- Ne pas mettre en ligne cette version avec de vraies données d'élèves.
- Aucune clé d'API dans le dépôt, ni dans le front.

## Documentation

- Contrat commun, règles du jeu et routes API : [CONTRAT.md](CONTRAT.md)
- Plan de chaque partie : [plan/](plan/)
