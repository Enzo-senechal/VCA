//! Écrans prof (partie 5).
mod calcul;
mod import;
mod tableau;
mod validation;

use leptos::prelude::*;

#[derive(Clone, Copy, PartialEq)]
enum Onglet {
    Import,
    Validation,
    Tableau,
}

/// Espace prof : import d'un cours, validation des questions, tableau de bord.
#[component]
pub fn Page() -> impl IntoView {
    let (onglet, choisir) = signal(Onglet::Import);
    view! {
        <h1>"Espace prof"</h1>
        <nav>
            <button on:click=move |_| choisir.set(Onglet::Import)>"Importer"</button>
            <button on:click=move |_| choisir.set(Onglet::Validation)>"Valider"</button>
            <button on:click=move |_| choisir.set(Onglet::Tableau)>"Tableau de bord"</button>
        </nav>
        {move || match onglet.get() {
            Onglet::Import => view! { <import::Import /> }.into_any(),
            Onglet::Validation => view! { <validation::Validation /> }.into_any(),
            Onglet::Tableau => view! { <tableau::Tableau /> }.into_any(),
        }}
    }
}
