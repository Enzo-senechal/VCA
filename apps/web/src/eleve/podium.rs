//! Podium : top 3, mes points, choix d'y apparaître.
use crate::client::{self, ErreurClient};
use crate::commun::{Chargement, Erreur};
use leptos::prelude::*;
use leptos::task::spawn_local;
use shared::LignePodium;

async fn charger() -> Result<(shared::Podium, bool), ErreurClient> {
    let visible = client::moi().await?.moi.visible_podium;
    Ok((client::podium().await?, visible))
}

#[component]
pub fn Podium() -> impl IntoView {
    let donnees = LocalResource::new(charger);
    view! {
        <h2>"Podium de la semaine"</h2>
        {move || match donnees.get() {
            None => view! { <Chargement /> }.into_any(),
            Some(Err(erreur)) => {
                let reessayer = Callback::new(move |()| donnees.refetch());
                view! { <Erreur erreur reessayer /> }.into_any()
            }
            Some(Ok((podium, visible))) => view! {
                <Classement lignes=podium.top3 />
                <p>"Mes points : " <strong>{podium.mes_points}</strong></p>
                <Visibilite visible recharger=Callback::new(move |()| donnees.refetch()) />
            }
            .into_any(),
        }}
    }
}

#[component]
fn Classement(lignes: Vec<LignePodium>) -> impl IntoView {
    if lignes.is_empty() {
        return view! { <p>"Personne sur le podium pour l'instant."</p> }.into_any();
    }
    view! {
        <ul class="carte">
            {lignes
                .into_iter()
                .map(|l| view! { <li>"N° " {l.rang} " : " {l.pseudo} " (" {l.points} " points)"</li> })
                .collect_view()}
        </ul>
    }
    .into_any()
}

/// Case décochée tant que l'élève n'a pas choisi d'apparaître.
#[component]
fn Visibilite(visible: bool, recharger: Callback<()>) -> impl IntoView {
    let coche = RwSignal::new(visible);
    let en_cours = RwSignal::new(false);
    let erreur = RwSignal::new(None);
    let envoyer = Callback::new(move |voulu: bool| {
        en_cours.set(true);
        erreur.set(None);
        coche.set(voulu);
        spawn_local(async move {
            match client::definir_podium(voulu).await {
                Ok(()) => {
                    recharger.try_run(());
                }
                Err(e) => {
                    coche.try_set(!voulu);
                    erreur.try_set(Some((e, voulu)));
                }
            }
            en_cours.try_set(false);
        });
    });
    view! {
        <label>
            <input
                type="checkbox"
                prop:checked=move || coche.get()
                disabled=move || en_cours.get()
                on:change=move |ev| envoyer.run(event_target_checked(&ev))
            />
            "Apparaître au podium"
        </label>
        {move || erreur.get().map(|(erreur, voulu)| view! {
            <Erreur erreur reessayer=Callback::new(move |()| envoyer.run(voulu)) />
        })}
    }
}
