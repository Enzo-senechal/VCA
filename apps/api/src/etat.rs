use std::sync::{Arc, atomic::AtomicI64};

#[derive(Clone)]
pub struct AppState {
    pub db: sqlx::SqlitePool,
    #[allow(dead_code)]
    pub source_ia: ia::Source,
    pub demo: bool,
    /// Décalage en jours appliqué à la date locale (démo : "jour suivant").
    pub decalage_jours: Arc<AtomicI64>,
}
