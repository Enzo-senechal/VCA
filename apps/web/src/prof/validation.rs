//! Relecture et validation des questions (maquette).
use crate::client::{ErreurClient, questions};
use leptos::prelude::*;
use shared::{Id, Question, StatutQuestion};

/// Charge les questions du cours et affiche une carte par question.
#[component]
pub fn Validation(cours: Option<Id>) -> impl IntoView {
    let Some(id) = cours else {
        return view! { <p class="muet">"Importez d'abord un cours pour relire ses questions."</p> }
            .into_any();
    };
    let liste = LocalResource::new(move || questions(id));
    view! {
        <Suspense fallback=|| view! { <p>"Chargement…"</p> }>
            {move || Suspend::new(async move {
                match liste.await {
                    Ok(qs) => view! { <ListeQuestions questions=qs /> }.into_any(),
                    Err(ErreurClient(m)) => view! { <p class="erreur">{m}</p> }.into_any(),
                }
            })}
        </Suspense>
    }
    .into_any()
}

/// Liste de cartes de questions.
#[component]
fn ListeQuestions(questions: Vec<Question>) -> impl IntoView {
    view! {
        <section class="questions">
            {questions.into_iter().map(|q| view! { <CarteQuestion question=q /> }).collect_view()}
        </section>
    }
}

/// Carte éditable d'une question, avec ses signaux locaux.
#[component]
fn CarteQuestion(question: Question) -> impl IntoView {
    let id = question.id;
    let enonce = RwSignal::new(question.enonce);
    let explication = RwSignal::new(question.explication);
    let difficulte = RwSignal::new(question.difficulte.to_string());
    let bonne = RwSignal::new(question.bonne_reponse);
    view! {
        <article class="question">
            <p>"Statut : " {libelle_statut(question.statut)}</p>
            <label for=format!("enonce-{id}")>"Énoncé"</label>
            <textarea id=format!("enonce-{id}") bind:value=enonce></textarea>
            <Choix id choix=question.choix bonne />
            <label for=format!("explication-{id}")>"Explication"</label>
            <textarea id=format!("explication-{id}") bind:value=explication></textarea>
            <SelectDifficulte id difficulte />
            <button type="button">"Valider"</button>
            <button type="button">"Laisser en brouillon"</button>
        </article>
    }
}

/// Libellé français d'un statut.
fn libelle_statut(statut: StatutQuestion) -> &'static str {
    match statut {
        StatutQuestion::Brouillon => "Brouillon",
        StatutQuestion::Validee => "Validée",
    }
}

/// Choix de réponse éditables, avec la bonne réponse cochée.
#[component]
fn Choix(id: Id, choix: Vec<String>, bonne: RwSignal<u8>) -> impl IntoView {
    view! {
        <fieldset>
            <legend>"Choix (cocher la bonne réponse)"</legend>
            {choix
                .into_iter()
                .enumerate()
                .map(|(i, texte)| view! { <LigneChoix id indice=i as u8 texte bonne /> })
                .collect_view()}
        </fieldset>
    }
}

/// Une ligne : radio « bonne réponse » et texte du choix.
#[component]
fn LigneChoix(id: Id, indice: u8, texte: String, bonne: RwSignal<u8>) -> impl IntoView {
    let texte = RwSignal::new(texte);
    view! {
        <div class="choix">
            <input
                type="radio"
                name=format!("bonne-{id}")
                aria-label=format!("Bonne réponse : choix {}", indice + 1)
                prop:checked=move || bonne.get() == indice
                on:change=move |_| bonne.set(indice)
            />
            <input type="text" aria-label=format!("Choix {}", indice + 1) bind:value=texte />
        </div>
    }
}

/// Sélecteur de difficulté de 1 à 3.
#[component]
fn SelectDifficulte(id: Id, difficulte: RwSignal<String>) -> impl IntoView {
    view! {
        <label for=format!("difficulte-{id}")>"Difficulté"</label>
        <select id=format!("difficulte-{id}") bind:value=difficulte>
            <option value="1">"1"</option>
            <option value="2">"2"</option>
            <option value="3">"3"</option>
        </select>
    }
}
