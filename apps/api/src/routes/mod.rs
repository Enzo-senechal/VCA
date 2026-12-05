mod comptes;
mod moi;
mod prof_cours;
mod reponses;
mod seances;

use crate::etat::AppState;
use axum::Router;

pub fn routes() -> Router<AppState> {
    Router::new()
        .merge(comptes::routes())
        .merge(moi::routes())
        .merge(seances::routes())
        .merge(reponses::routes())
        .merge(prof_cours::routes())
}
