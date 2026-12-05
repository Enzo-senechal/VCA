//! Routes réservées à la démo (montées uniquement avec `DEMO=1`).
use crate::etat::AppState;
use crate::horloge::avancer_jour;
use axum::Router;
use axum::extract::State;
use axum::http::StatusCode;
use axum::routing::post;

pub fn routes() -> Router<AppState> {
    Router::new().route("/api/demo/jour-suivant", post(jour_suivant))
}

/// Avance la date de l'API d'un jour (204).
async fn jour_suivant(State(etat): State<AppState>) -> StatusCode {
    avancer_jour(&etat);
    StatusCode::NO_CONTENT
}

#[cfg(test)]
mod tests {
    use crate::test_util::{app_test, requete};
    use axum::http::StatusCode;
    use chrono::NaiveDate;

    async fn jour(app: axum::Router) -> NaiveDate {
        let (_, json) = requete(app, "GET", "/api/moi", Some(2), None).await;
        json["aujourdhui"].as_str().unwrap().parse().unwrap()
    }

    #[tokio::test]
    async fn jour_suivant_avance_la_date() {
        let (app, _db) = app_test().await;
        let avant = jour(app.clone()).await;
        let (s, _) = requete(app.clone(), "POST", "/api/demo/jour-suivant", None, None).await;
        assert_eq!(s, StatusCode::NO_CONTENT);
        assert_eq!(jour(app).await, avant + chrono::Duration::days(1));
    }

    #[tokio::test]
    async fn jour_suivant_absent_hors_demo() {
        let (_, db) = app_test().await;
        let etat = crate::etat::AppState {
            db,
            source_ia: ia::Source::Fictive,
            demo: false,
            decalage_jours: Default::default(),
        };
        let app = crate::app(etat);
        let (s, _) = requete(app, "POST", "/api/demo/jour-suivant", None, None).await;
        assert_eq!(s, StatusCode::NOT_FOUND);
    }
}
