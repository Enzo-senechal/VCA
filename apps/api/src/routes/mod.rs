mod comptes;
pub mod demo_routes;
mod moi;
mod munitions;
mod podium;
mod prof_cours;
mod prof_tableau;
mod reponses;
mod seances;

use crate::etat::AppState;
use axum::Router;

pub fn routes() -> Router<AppState> {
    Router::new()
        .merge(comptes::routes())
        .merge(moi::routes())
        .merge(munitions::routes())
        .merge(podium::routes())
        .merge(seances::routes())
        .merge(reponses::routes())
        .merge(prof_cours::routes())
        .merge(prof_tableau::routes())
}
