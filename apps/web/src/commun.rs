//! Éléments partagés par les écrans élève et la coquille.
use crate::client::ErreurClient;
use leptos::prelude::*;

/// Message d'erreur avec un bouton pour réessayer.
#[component]
pub fn Erreur(erreur: ErreurClient, reessayer: Callback<()>) -> impl IntoView {
    view! {
        <div class="erreur pile" role="alert">
            <p>"⚠ " {erreur.0}</p>
            <button on:click=move |_| reessayer.run(())>"Réessayer"</button>
        </div>
    }
}

#[component]
pub fn Chargement() -> impl IntoView {
    view! { <p role="status">"Chargement…"</p> }
}
