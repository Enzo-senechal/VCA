//! Coquille (partie 4). Les parties 5 et 6 exposent chacune un composant `Page`.
mod client;
mod eleve;
mod jeu;
mod prof;

use leptos::prelude::*;

#[derive(Clone, Copy, PartialEq)]
enum Ecran {
    Eleve,
    Prof,
    Match,
}

#[component]
fn App() -> impl IntoView {
    let (ecran, aller) = signal(Ecran::Eleve);
    view! {
        <nav>
            <button on:click=move |_| aller.set(Ecran::Eleve)>"Élève"</button>
            <button on:click=move |_| aller.set(Ecran::Match)>"Match"</button>
            <button on:click=move |_| aller.set(Ecran::Prof)>"Prof"</button>
        </nav>
        <main>
            {move || match ecran.get() {
                Ecran::Eleve => view! { <eleve::Page /> }.into_any(),
                Ecran::Prof => view! { <prof::Page /> }.into_any(),
                Ecran::Match => view! { <jeu::Page /> }.into_any(),
            }}
        </main>
    }
}

fn main() {
    leptos::mount::mount_to_body(App);
}
