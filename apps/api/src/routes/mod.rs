mod prof_cours;

use crate::etat::AppState;
use axum::Router;

pub fn routes() -> Router<AppState> {
    Router::new().merge(prof_cours::routes())
}
