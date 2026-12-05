//! Podium hebdomadaire et consentement (partie 2).
use crate::commun::{Compte, Erreur};
use crate::etat::AppState;
use crate::horloge::{aujourdhui, debut_semaine};
use axum::extract::State;
use axum::http::StatusCode;
use axum::routing::{get, put};
use axum::{Json, Router};
use shared::{Id, LignePodium, Podium, VisiblePodium};

/// Points par séance terminée et par erreur corrigée.
const POINTS_SEANCE: u32 = 10;
const POINTS_RATTRAPAGE: u32 = 5;

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/api/podium", get(podium))
        .route("/api/moi/podium", put(consentir))
}

/// Enregistre le consentement du compte courant (204).
async fn consentir(
    State(etat): State<AppState>,
    Compte(moi): Compte,
    Json(req): Json<VisiblePodium>,
) -> Result<StatusCode, Erreur> {
    sqlx::query("UPDATE utilisateurs SET visible_podium = ? WHERE id = ?")
        .bind(req.visible)
        .bind(moi.id)
        .execute(&etat.db)
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Points de chaque élève sur la semaine : (id, pseudo, consentement, points).
async fn points_eleves(
    etat: &AppState,
    (lundi, auj): (String, String),
) -> Result<Vec<(Id, String, bool, u32)>, Erreur> {
    let lignes: Vec<(Id, String, bool, i64, i64)> = sqlx::query_as(
        "SELECT u.id, u.pseudo, u.visible_podium, \
         (SELECT COUNT(*) FROM seances s WHERE s.utilisateur_id = u.id \
            AND s.jour BETWEEN ?1 AND ?2 AND json_array_length(s.questions_json) > 0 \
            AND (SELECT COUNT(*) FROM reponses r WHERE r.utilisateur_id = u.id \
                 AND r.jour_seance = s.jour) >= json_array_length(s.questions_json)), \
         (SELECT COUNT(*) FROM reponses r WHERE r.utilisateur_id = u.id \
            AND r.corrige_erreur = 1 AND r.repondu_le BETWEEN ?1 AND ?2) \
         FROM utilisateurs u WHERE u.role = 'eleve'",
    )
    .bind(lundi)
    .bind(auj)
    .fetch_all(&etat.db)
    .await?;
    Ok(lignes
        .into_iter()
        .map(|(id, pseudo, visible, seances, rattrapages)| {
            let points =
                seances * i64::from(POINTS_SEANCE) + rattrapages * i64::from(POINTS_RATTRAPAGE);
            (id, pseudo, visible, u32::try_from(points).unwrap_or(0))
        })
        .collect())
}

/// Top 3 des élèves consentants (égalités par pseudo) et points du compte.
async fn podium(State(etat): State<AppState>, Compte(moi): Compte) -> Result<Json<Podium>, Erreur> {
    let auj = aujourdhui(&etat);
    let lundi = debut_semaine(auj).to_string();
    let eleves = points_eleves(&etat, (lundi, auj.to_string())).await?;
    let mes_points = eleves.iter().find(|e| e.0 == moi.id).map_or(0, |e| e.3);
    let mut visibles: Vec<_> = eleves.into_iter().filter(|e| e.2 && e.3 > 0).collect();
    visibles.sort_by(|a, b| b.3.cmp(&a.3).then_with(|| a.1.cmp(&b.1)));
    let top3 = visibles
        .into_iter()
        .zip(1u8..=3)
        .map(|((_, pseudo, _, points), rang)| LignePodium {
            rang,
            pseudo,
            points,
        })
        .collect();
    Ok(Json(Podium { top3, mes_points }))
}

#[cfg(test)]
mod tests {
    use crate::horloge::aujourdhui;
    use crate::test_util::{app_test, requete};
    use axum::http::StatusCode;
    use serde_json::json;
    use sqlx::SqlitePool;

    /// Donne `n` erreurs corrigées (5 points chacune) à l'élève, aujourd'hui.
    async fn points(db: &SqlitePool, id: i64, n: i64) {
        let etat = crate::etat::AppState {
            db: db.clone(),
            source_ia: ia::Source::Fictive,
            demo: true,
            decalage_jours: Default::default(),
        };
        let jour = aujourdhui(&etat).to_string();
        for i in 0..n {
            sqlx::query(
                "INSERT INTO reponses (utilisateur_id, question_id, jour_seance, repondu_le, \
                 choix, correcte, corrige_erreur) VALUES (?, ?, ?, ?, 0, 1, 1)",
            )
            .bind(id)
            .bind(i + 1)
            .bind(&jour)
            .bind(&jour)
            .execute(db)
            .await
            .unwrap();
        }
    }

    async fn consentir(db: &SqlitePool, id: i64, v: bool) {
        sqlx::query("UPDATE utilisateurs SET visible_podium = ? WHERE id = ?")
            .bind(v)
            .bind(id)
            .execute(db)
            .await
            .unwrap();
    }

    async fn lire(app: axum::Router, id: i64) -> serde_json::Value {
        requete(app, "GET", "/api/podium", Some(id), None).await.1
    }

    #[tokio::test]
    async fn non_consentant_absent_mais_ses_points_visibles() {
        let (app, db) = app_test().await;
        points(&db, 2, 2).await;
        consentir(&db, 2, false).await;
        let j = lire(app, 2).await;
        assert_eq!(j["top3"].as_array().unwrap().len(), 0);
        assert_eq!(j["mes_points"], 10);
    }

    #[tokio::test]
    async fn consentant_apparait() {
        let (app, db) = app_test().await;
        points(&db, 2, 1).await;
        consentir(&db, 2, true).await;
        let j = lire(app, 3).await;
        assert_eq!(j["top3"][0]["points"], 5);
        assert_eq!(j["top3"][0]["rang"], 1);
        assert_eq!(j["mes_points"], 0);
    }

    #[tokio::test]
    async fn egalite_departagee_par_pseudo() {
        let (app, db) = app_test().await;
        for id in [2, 3] {
            points(&db, id, 1).await;
            consentir(&db, id, true).await;
        }
        let j = lire(app, 2).await;
        let p: Vec<&str> = j["top3"]
            .as_array()
            .unwrap()
            .iter()
            .map(|l| l["pseudo"].as_str().unwrap())
            .collect();
        let mut tries = p.clone();
        tries.sort();
        assert_eq!((p.len(), p), (2, tries));
    }

    #[tokio::test]
    async fn put_podium_renvoie_204_et_se_reflete() {
        let (app, _db) = app_test().await;
        let corps = json!({"visible": true});
        let (s, _) = requete(app.clone(), "PUT", "/api/moi/podium", Some(2), Some(corps)).await;
        assert_eq!(s, StatusCode::NO_CONTENT);
        let (_, moi) = requete(app, "GET", "/api/moi", Some(2), None).await;
        assert_eq!(moi["moi"]["visible_podium"], true);
    }
}
