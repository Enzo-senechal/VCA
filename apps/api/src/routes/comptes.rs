//! Comptes (partie 2). `/api/comptes` sert d'exemple.
use crate::commun::{Erreur, Ligne, utilisateur};
use crate::etat::AppState;
use axum::extract::State;
use axum::routing::get;
use axum::{Json, Router};
use shared::Utilisateur;

pub fn routes() -> Router<AppState> {
    Router::new().route("/api/comptes", get(comptes))
}

async fn comptes(State(etat): State<AppState>) -> Result<Json<Vec<Utilisateur>>, Erreur> {
    if !etat.demo {
        return Err(Erreur::Absent);
    }
    let lignes: Vec<Ligne> = sqlx::query_as(
        "SELECT id, pseudo, role, equipe, visible_podium FROM utilisateurs ORDER BY id",
    )
    .fetch_all(&etat.db)
    .await?;
    Ok(Json(lignes.into_iter().map(utilisateur).collect()))
}
