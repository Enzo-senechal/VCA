//! État du compte courant (partie 2).
use crate::commun::{Compte, Erreur};
use crate::etat::AppState;
use crate::horloge::{aujourdhui, debut_semaine};
use axum::extract::State;
use axum::routing::get;
use axum::{Json, Router};
use shared::{Id, MonEtat};

pub fn routes() -> Router<AppState> {
    Router::new().route("/api/moi", get(moi))
}

/// Total des munitions gagnées (hors dépenses) depuis `depuis` (inclus), ou depuis toujours.
async fn gagnees(etat: &AppState, id: Id, depuis: Option<&str>) -> Result<u32, Erreur> {
    let (total,): (i64,) = sqlx::query_as(
        "SELECT COALESCE(SUM(ABS(montant)), 0) FROM munitions \
         WHERE utilisateur_id = ? AND motif != 'depense' AND jour >= ?",
    )
    .bind(id)
    .bind(depuis.unwrap_or(""))
    .fetch_one(&etat.db)
    .await?;
    Ok(u32::try_from(total).unwrap_or(0))
}

/// Total des munitions dépensées par le compte.
async fn depensees(etat: &AppState, id: Id) -> Result<u32, Erreur> {
    let (total,): (i64,) = sqlx::query_as(
        "SELECT COALESCE(SUM(ABS(montant)), 0) FROM munitions \
         WHERE utilisateur_id = ? AND motif = 'depense'",
    )
    .bind(id)
    .fetch_one(&etat.db)
    .await?;
    Ok(u32::try_from(total).unwrap_or(0))
}

/// Renvoie l'état du compte courant : date, gains de la semaine et solde.
async fn moi(State(etat): State<AppState>, Compte(moi): Compte) -> Result<Json<MonEtat>, Erreur> {
    let jour = aujourdhui(&etat);
    let lundi = debut_semaine(jour).to_string();
    let gagnees_semaine = gagnees(&etat, moi.id, Some(&lundi)).await?;
    let solde = gagnees(&etat, moi.id, None)
        .await?
        .saturating_sub(depensees(&etat, moi.id).await?);
    Ok(Json(MonEtat {
        moi,
        aujourdhui: jour,
        gagnees_semaine,
        solde,
    }))
}

#[cfg(test)]
mod tests {
    use crate::test_util::{app_test, requete};
    use axum::http::StatusCode;

    #[tokio::test]
    async fn moi_renvoie_le_compte() {
        let (app, _db) = app_test().await;
        let (statut, json) = requete(app, "GET", "/api/moi", Some(2), None).await;
        assert_eq!(statut, StatusCode::OK);
        assert_eq!(json["moi"]["id"], 2);
        assert!(json["moi"]["pseudo"].is_string());
        assert_eq!(json["solde"], 0);
    }

    #[tokio::test]
    async fn moi_sans_entete_est_interdit() {
        let (app, _db) = app_test().await;
        let (statut, _) = requete(app, "GET", "/api/moi", None, None).await;
        assert_eq!(statut, StatusCode::FORBIDDEN);
    }

    #[tokio::test]
    async fn moi_compte_inconnu_est_interdit() {
        let (app, _db) = app_test().await;
        let (statut, _) = requete(app, "GET", "/api/moi", Some(9999), None).await;
        assert_eq!(statut, StatusCode::FORBIDDEN);
    }
}
