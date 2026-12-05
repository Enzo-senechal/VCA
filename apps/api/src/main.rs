mod etat;
mod routes;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let url = std::env::var("DATABASE_URL").unwrap_or_else(|_| "sqlite://demo.db?mode=rwc".into());
    let db = sqlx::SqlitePool::connect(&url).await?;
    sqlx::migrate!("./migrations").run(&db).await?;
    let etat = etat::AppState {
        db,
        source_ia: ia::Source::Fictive,
    };
    let app = routes::routes().with_state(etat);
    let ecoute = tokio::net::TcpListener::bind("127.0.0.1:3000").await?;
    axum::serve(ecoute, app).await?;
    Ok(())
}
