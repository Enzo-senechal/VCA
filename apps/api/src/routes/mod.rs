mod comptes;
mod prof_cours;

use crate::etat::AppState;
use axum::Router;

pub fn routes() -> Router<AppState> {
    Router::new()
        .merge(comptes::routes())
        .merge(prof_cours::routes())
}
