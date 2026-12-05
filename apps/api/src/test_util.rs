//! Utilitaires de test : application sur SQLite en mémoire.

use axum::{Router, body::Body, http::Request, http::StatusCode};
use http_body_util::BodyExt;
use tower::ServiceExt;

/// Construit l'application de test (base en mémoire, migrations, démo semée).
pub async fn app_test() -> (Router, sqlx::SqlitePool) {
    let db = sqlx::sqlite::SqlitePoolOptions::new()
        .max_connections(1)
        .connect("sqlite::memory:")
        .await
        .unwrap();
    sqlx::migrate!("./migrations").run(&db).await.unwrap();
    crate::demo::semer(&db).await.unwrap();
    let etat = crate::etat::AppState {
        db: db.clone(),
        source_ia: ia::Source::Fictive,
        demo: true,
        decalage_jours: Default::default(),
    };
    (crate::app(etat), db)
}

/// Envoie une requête et renvoie le statut et le corps JSON (`Null` si vide).
pub async fn requete(
    app: Router,
    method: &str,
    uri: &str,
    user_id: Option<i64>,
    body: Option<serde_json::Value>,
) -> (StatusCode, serde_json::Value) {
    let mut req = Request::builder().method(method).uri(uri);
    if let Some(id) = user_id {
        req = req.header("X-Utilisateur-Id", id.to_string());
    }
    if body.is_some() {
        req = req.header("content-type", "application/json");
    }
    let corps = body.map_or_else(Body::empty, |b| Body::from(b.to_string()));
    let rep = app.oneshot(req.body(corps).unwrap()).await.unwrap();
    let statut = rep.status();
    let octets = rep.into_body().collect().await.unwrap().to_bytes();
    (statut, serde_json::from_slice(&octets).unwrap_or_default())
}

#[tokio::test]
async fn comptes_renvoie_onze_utilisateurs() {
    let (app, _db) = app_test().await;
    let (statut, json) = requete(app, "GET", "/api/comptes", None, None).await;
    assert_eq!(statut, StatusCode::OK);
    assert_eq!(json.as_array().unwrap().len(), 11);
}
