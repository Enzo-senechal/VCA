//! Accueil : solde, jours de la semaine, accès au match.
use super::avancement::nom_du_jour;
use crate::client;
use crate::commun::{Chargement, Erreur};
use chrono::NaiveDate;
use leptos::prelude::*;
use shared::{JourDisponible, MonEtat};

async fn charger() -> Result<(MonEtat, Vec<JourDisponible>), client::ErreurClient> {
    Ok((client::moi().await?, client::jours().await?))
}

#[component]
pub fn Accueil(aller: Callback<Option<NaiveDate>>, au_match: Callback<()>) -> impl IntoView {
    let donnees = LocalResource::new(charger);
    view! {
        <h1>"Mes 5 minutes"</h1>
        {move || match donnees.get() {
            None => view! { <Chargement /> }.into_any(),
            Some(Err(erreur)) => {
                let reessayer = Callback::new(move |()| donnees.refetch());
                view! { <Erreur erreur reessayer /> }.into_any()
            }
            Some(Ok((etat, jours))) => view! {
                <Solde etat=etat.clone() />
                <Jours jours aujourdhui=etat.aujourdhui aller />
                <p class="pile"><button on:click=move |_| au_match.run(())>"Aller au match"</button></p>
            }
            .into_any(),
        }}
    }
}

#[component]
fn Solde(etat: MonEtat) -> impl IntoView {
    view! {
        <p class="carte">
            <strong>{etat.solde} " munitions"</strong>
            <br />
            {etat.gagnees_semaine} " gagnées cette semaine (maximum 300)"
        </p>
    }
}

fn libelle(jour: &JourDisponible, aujourdhui: NaiveDate) -> String {
    let nom = if jour.jour == aujourdhui {
        "aujourd'hui".to_string()
    } else {
        nom_du_jour(jour.jour)
    };
    let etat = if jour.terminee {
        "✔ terminée"
    } else {
        "▶ à faire"
    };
    format!("{etat} : {nom}")
}

#[component]
fn Jours(
    jours: Vec<JourDisponible>,
    aujourdhui: NaiveDate,
    aller: Callback<Option<NaiveDate>>,
) -> impl IntoView {
    if jours.is_empty() {
        return view! { <p>"Aucune séance disponible pour l'instant."</p> }.into_any();
    }
    view! {
        <h2>"Séances de la semaine"</h2>
        <div class="pile">
            {jours
                .into_iter()
                .map(|jour| {
                    let date = jour.jour;
                    view! {
                        <button
                            class:principal=!jour.terminee
                            disabled=jour.terminee
                            on:click=move |_| aller.run(Some(date))
                        >
                            {libelle(&jour, aujourdhui)}
                        </button>
                    }
                })
                .collect_view()}
        </div>
    }
    .into_any()
}
