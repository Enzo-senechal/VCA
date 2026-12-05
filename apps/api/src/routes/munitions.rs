//! Dépense de munitions (partie 2).
use crate::commun::{Compte, Erreur};
use crate::etat::AppState;
use crate::horloge::aujourdhui;
use axum::extract::State;
use axum::routing::post;
use axum::{Json, Router};
use shared::{Depense, Id, Solde};
use sqlx::{Sqlite, Transaction};

pub fn routes() -> Router<AppState> {
    Router::new().route("/api/match/depense", post(depenser))
}

/// Solde du compte : gains moins dépenses (valeurs absolues).
async fn solde(tx: &mut Transaction<'_, Sqlite>, id: Id) -> Result<i64, Erreur> {
    let (total,): (i64,) = sqlx::query_as(
        "SELECT COALESCE(SUM(CASE WHEN motif = 'depense' THEN -ABS(montant) \
         ELSE ABS(montant) END), 0) FROM munitions WHERE utilisateur_id = ?",
    )
    .bind(id)
    .fetch_one(&mut **tx)
    .await?;
    Ok(total.max(0))
}

/// Débite des munitions : 400 si montant nul, 409 si solde insuffisant.
async fn depenser(
    State(etat): State<AppState>,
    Compte(moi): Compte,
    Json(req): Json<Depense>,
) -> Result<Json<Solde>, Erreur> {
    if req.munitions == 0 {
        return Err(Erreur::Invalide);
    }
    let mut tx = etat.db.begin().await?;
    let reste = solde(&mut tx, moi.id).await? - i64::from(req.munitions);
    if reste < 0 {
        return Err(Erreur::Conflit);
    }
    sqlx::query(
        "INSERT INTO munitions (utilisateur_id, montant, jour, motif) VALUES (?, ?, ?, 'depense')",
    )
    .bind(moi.id)
    .bind(i64::from(req.munitions))
    .bind(aujourdhui(&etat).to_string())
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;
    let solde = u32::try_from(reste).map_err(|_| Erreur::Interne)?;
    Ok(Json(Solde { solde }))
}

#[cfg(test)]
mod tests {
    use crate::test_util::{app_test, requete};
    use axum::http::StatusCode;
    use serde_json::json;

    async fn gagner(db: &sqlx::SqlitePool, montant: i64) {
        sqlx::query(
            "INSERT INTO munitions (utilisateur_id, montant, jour, motif) \
             VALUES (2, ?, '2026-01-01', 'reussite')",
        )
        .bind(montant)
        .execute(db)
        .await
        .unwrap();
    }

    async fn depenser(app: axum::Router, n: u32) -> (StatusCode, serde_json::Value) {
        let corps = json!({"munitions": n});
        requete(app, "POST", "/api/match/depense", Some(2), Some(corps)).await
    }

    #[tokio::test]
    async fn depense_superieure_au_solde_donne_409() {
        let (app, db) = app_test().await;
        gagner(&db, 3).await;
        assert_eq!(depenser(app, 5).await.0, StatusCode::CONFLICT);
    }

    #[tokio::test]
    async fn gagner_dix_puis_depenser_cinq_laisse_cinq() {
        let (app, db) = app_test().await;
        gagner(&db, 10).await;
        let (s, j) = depenser(app.clone(), 5).await;
        assert_eq!((s, j["solde"].as_u64()), (StatusCode::OK, Some(5)));
        let (_, moi) = requete(app, "GET", "/api/moi", Some(2), None).await;
        assert_eq!(moi["solde"], 5);
    }

    #[tokio::test]
    async fn depense_nulle_donne_400() {
        let (app, db) = app_test().await;
        gagner(&db, 10).await;
        assert_eq!(depenser(app, 0).await.0, StatusCode::BAD_REQUEST);
    }
}
