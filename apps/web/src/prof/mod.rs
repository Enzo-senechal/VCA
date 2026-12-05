//! Écrans prof (partie 5).
mod calcul;
mod edition;
mod import;
mod podium;
mod tableau;
mod validation;

use leptos::prelude::*;
use shared::Id;

#[derive(Clone, Copy, PartialEq)]
enum Onglet {
    Import,
    Validation,
    Tableau,
    Podium,
}

/// Espace prof : import d'un cours, validation des questions, tableau de bord.
#[component]
pub fn Page() -> impl IntoView {
    let (onglet, choisir) = signal(Onglet::Import);
    let cours = RwSignal::new(None::<Id>);
    let importe = Callback::new(move |id| {
        cours.set(Some(id));
        choisir.set(Onglet::Validation);
    });
    view! {
        <div class="prof">
            <style>{include_str!("prof.css")}</style>
            <h1>"Espace prof"</h1>
            <nav>
                <BoutonOnglet libelle="Importer" cible=Onglet::Import actif=onglet choisir />
                <BoutonOnglet libelle="Valider" cible=Onglet::Validation actif=onglet choisir />
                <BoutonOnglet libelle="Tableau de bord" cible=Onglet::Tableau actif=onglet choisir />
                <BoutonOnglet libelle="Podium" cible=Onglet::Podium actif=onglet choisir />
            </nav>
            {move || match onglet.get() {
                Onglet::Import => view! { <import::Import importe /> }.into_any(),
                Onglet::Validation => view! { <validation::Validation cours=cours.get() /> }.into_any(),
                Onglet::Tableau => view! { <tableau::Tableau /> }.into_any(),
                Onglet::Podium => view! { <podium::Podium /> }.into_any(),
            }}
        </div>
    }
}

/// Bouton d'onglet : porte `aria-current="page"` quand il correspond à l'onglet actif.
#[component]
fn BoutonOnglet(
    libelle: &'static str,
    cible: Onglet,
    actif: ReadSignal<Onglet>,
    choisir: WriteSignal<Onglet>,
) -> impl IntoView {
    view! {
        <button
            aria-current=move || (actif.get() == cible).then_some("page")
            on:click=move |_| choisir.set(cible)
        >
            {libelle}
        </button>
    }
}
