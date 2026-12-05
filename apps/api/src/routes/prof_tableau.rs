//! Tableau de bord du prof : taux de réussite et notions bloquantes (partie 2).
use crate::commun::{Erreur, Prof};
use crate::etat::AppState;
use axum::extract::State;
use axum::routing::get;
use axum::{Json, Router};
use shared::{Id, TableauProf, Taux};

/// Nombre minimal de réponses pour qu'une notion puisse être bloquante.
const MIN_REPONSES: u32 = 5;

pub fn routes() -> Router<AppState> {
    Router::new().route("/api/prof/tableau", get(tableau))
}

/// Vrai si le taux de réussite est inférieur à 50 % sur assez de réponses.
fn est_bloquante(t: &Taux) -> bool {
    t.reponses >= MIN_REPONSES && t.reussites * 2 < t.reponses
}

/// Convertit une ligne SQL (libellé, réponses, réussites) en `Taux`.
fn taux((libelle, reponses, reussites): (String, i64, i64)) -> Taux {
    Taux {
        libelle,
        reponses: u32::try_from(reponses).unwrap_or(0),
        reussites: u32::try_from(reussites).unwrap_or(0),
    }
}

/// Taux de réussite par notion, avec l'id de chaque notion.
async fn par_notion(etat: &AppState) -> Result<Vec<(Id, Taux)>, Erreur> {
    let lignes: Vec<(Id, String, i64, i64)> = sqlx::query_as(
        "SELECT n.id, n.titre, COUNT(r.id), COALESCE(SUM(r.correcte), 0) \
         FROM notions n LEFT JOIN questions q ON q.notion_id = n.id \
         LEFT JOIN reponses r ON r.question_id = q.id \
         GROUP BY n.id ORDER BY n.ordre, n.id",
    )
    .fetch_all(&etat.db)
    .await?;
    Ok(lignes
        .into_iter()
        .map(|(id, t, a, b)| (id, taux((t, a, b))))
        .collect())
}

/// Taux de réussite par élève.
async fn par_eleve(etat: &AppState) -> Result<Vec<Taux>, Erreur> {
    let lignes: Vec<(String, i64, i64)> = sqlx::query_as(
        "SELECT u.pseudo, COUNT(r.id), COALESCE(SUM(r.correcte), 0) \
         FROM utilisateurs u LEFT JOIN reponses r ON r.utilisateur_id = u.id \
         WHERE u.role = 'eleve' GROUP BY u.id ORDER BY u.pseudo",
    )
    .fetch_all(&etat.db)
    .await?;
    Ok(lignes.into_iter().map(taux).collect())
}

/// Renvoie le tableau de bord du prof.
async fn tableau(State(etat): State<AppState>, _prof: Prof) -> Result<Json<TableauProf>, Erreur> {
    let notions = par_notion(&etat).await?;
    let bloquantes = notions
        .iter()
        .filter(|(_, t)| est_bloquante(t))
        .map(|(id, _)| *id)
        .collect();
    Ok(Json(TableauProf {
        par_notion: notions.into_iter().map(|(_, t)| t).collect(),
        par_eleve: par_eleve(&etat).await?,
        bloquantes,
    }))
}

#[cfg(test)]
mod tests {
    use crate::test_util::{app_test, requete};
    use axum::http::StatusCode;

    /// Vide les réponses puis insère `total` réponses (dont `bonnes` correctes) sur la notion 1.
    async fn preparer(db: &sqlx::SqlitePool, total: i64, bonnes: i64) {
        sqlx::query("DELETE FROM reponses")
            .execute(db)
            .await
            .unwrap();
        let q: i64 = sqlx::query_scalar("SELECT id FROM questions WHERE notion_id = 1 LIMIT 1")
            .fetch_one(db)
            .await
            .unwrap();
        for i in 0..total {
            sqlx::query(
                "INSERT INTO reponses (utilisateur_id, question_id, jour_seance, repondu_le, \
                 choix, correcte) VALUES (2, ?, '2026-01-01', ?, 0, ?)",
            )
            .bind(q)
            .bind(format!("t{i}"))
            .bind(i64::from(i < bonnes))
            .execute(db)
            .await
            .unwrap();
        }
    }

    async fn bloquantes(total: i64, bonnes: i64) -> usize {
        let (app, db) = app_test().await;
        preparer(&db, total, bonnes).await;
        let (s, json) = requete(app, "GET", "/api/prof/tableau", Some(1), None).await;
        assert_eq!(s, StatusCode::OK);
        json["bloquantes"].as_array().unwrap().len()
    }

    #[tokio::test]
    async fn eleve_refuse_et_prof_accepte() {
        let (app, _db) = app_test().await;
        let (s, _) = requete(app.clone(), "GET", "/api/prof/tableau", Some(2), None).await;
        assert_eq!(s, StatusCode::FORBIDDEN);
        let (s, _) = requete(app, "GET", "/api/prof/tableau", Some(1), None).await;
        assert_eq!(s, StatusCode::OK);
    }

    #[tokio::test]
    async fn bloquante_a_cinq_reponses_dont_deux_bonnes() {
        assert_eq!(bloquantes(5, 2).await, 1);
    }

    #[tokio::test]
    async fn pas_bloquante_a_quatre_reponses() {
        assert_eq!(bloquantes(4, 1).await, 0);
    }
}
