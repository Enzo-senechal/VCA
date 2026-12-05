//! Écrans élève (partie 4).
mod accueil;
mod avancement;
mod podium;
mod seance;

use chrono::NaiveDate;
use leptos::prelude::*;

const OUVERTE: &str = "seance-ouverte";

/// La séance ouverte est mémorisée : recharger la page la reprend.
fn seance_memorisee() -> Option<NaiveDate> {
    crate::stockage::lire(&cle_ouverte())?.parse().ok()
}

fn cle_ouverte() -> String {
    format!(
        "{OUVERTE}:{}",
        crate::stockage::compte().unwrap_or_default()
    )
}

#[component]
pub fn Page(au_match: Callback<()>) -> impl IntoView {
    let ouverte = RwSignal::new(seance_memorisee());
    let aller = Callback::new(move |jour: Option<NaiveDate>| {
        let texte = jour.map(|j| j.to_string()).unwrap_or_default();
        crate::stockage::ecrire(&cle_ouverte(), &texte);
        ouverte.set(jour);
    });
    view! {
        {move || match ouverte.get() {
            Some(jour) => view! { <seance::Seance jour aller /> }.into_any(),
            None => view! {
                <accueil::Accueil aller au_match />
                <podium::Podium />
            }
            .into_any(),
        }}
    }
}
