mod commun;
mod demo;
mod etat;
mod routes;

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
    };
    let app = routes::routes().with_state(etat);
    let ecoute = tokio::net::TcpListener::bind("127.0.0.1:3000").await?;
    axum::serve(ecoute, app).await?;
    Ok(())
}
