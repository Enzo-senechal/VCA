//! Formulaire d'import d'un cours (maquette).
use leptos::prelude::*;

/// Formulaire d'import d'un cours : titre et texte collé.
#[component]
pub fn Import() -> impl IntoView {
    let titre = RwSignal::new(String::new());
    let texte = RwSignal::new(String::new());
    view! {
        <form class="import">
            <label for="cours-titre">"Titre du cours"</label>
            <input id="cours-titre" type="text" bind:value=titre />
            <label for="cours-texte">"Texte du cours"</label>
            <textarea id="cours-texte" rows="20" cols="80" bind:value=texte></textarea>
            <button type="button">"Importer"</button>
        </form>
    }
}
