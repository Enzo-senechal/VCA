#[derive(Clone)]
pub struct AppState {
    pub db: sqlx::SqlitePool,
    #[allow(dead_code)]
    pub source_ia: ia::Source,
    pub demo: bool,
}
