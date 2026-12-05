#[derive(Clone)]
pub struct AppState {
    #[allow(dead_code)]
    pub db: sqlx::SqlitePool,
    #[allow(dead_code)]
    pub source_ia: ia::Source,
}
