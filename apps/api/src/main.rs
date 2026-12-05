mod commun;
mod demo;
mod etat;
#[allow(dead_code)]
mod horloge;
mod routes;
#[cfg(test)]
mod test_util;

use tower_http::services::{ServeDir, ServeFile};

/// Construit le routeur complet avec son état (routes de démo si `etat.demo`).
pub fn app(etat: etat::AppState) -> axum::Router {
    let mut api = routes::routes();
    if etat.demo {
        api = api.merge(routes::demo_routes::routes());
    }
    api.with_state(etat)
}

/// Sert les fichiers du front (`WEB_DIST`) avec repli sur `index.html` pour la SPA.
fn avec_front(api: axum::Router) -> axum::Router {
    let dist = std::env::var("WEB_DIST").unwrap_or_else(|_| "apps/web/dist".into());
    let index = ServeFile::new(format!("{dist}/index.html"));
    api.fallback_service(ServeDir::new(dist).fallback(index))
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let url = std::env::var("DATABASE_URL").unwrap_or_else(|_| "sqlite://demo.db?mode=rwc".into());
    let db = sqlx::SqlitePool::connect(&url).await?;
    sqlx::migrate!("./migrations").run(&db).await?;
    if std::env::args().nth(1).as_deref() == Some("reset-demo") {
        demo::reinitialiser(&db).await?;
        println!("Données de démo réinitialisées.");
        return Ok(());
    }
    let demo = std::env::var("DEMO").is_ok_and(|v| v == "1");
    if demo {
        demo::semer(&db).await?;
    }
    let etat = etat::AppState {
        db,
        source_ia: ia::Source::Fictive,
        demo,
        decalage_jours: Default::default(),
    };
    let app = avec_front(app(etat));
    let ecoute = tokio::net::TcpListener::bind("127.0.0.1:3000").await?;
    axum::serve(ecoute, app).await?;
    Ok(())
}
