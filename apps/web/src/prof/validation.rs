//! Relecture et validation des questions (maquette).
use super::edition::{est_modifiee, verifier_question};
use crate::client::{ErreurClient, modifier_question, questions};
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

/// Liste de cartes de questions, avec le compteur de questions validées.
#[component]
fn ListeQuestions(questions: Vec<Question>) -> impl IntoView {
    let total = questions.len();
    let origines: Vec<RwSignal<Question>> = questions.into_iter().map(RwSignal::new).collect();
    let validees = {
        let origines = origines.clone();
        move || {
            let est_validee =
                |o: &RwSignal<Question>| o.with(|q| q.statut == StatutQuestion::Validee);
            origines.iter().filter(|o| est_validee(o)).count()
        }
    };
    view! {
        <p class="compteur">{move || format!("{} / {} questions validées", validees(), total)}</p>
        <section class="questions">
            {origines.into_iter().map(|o| view! { <CarteQuestion origine=o /> }).collect_view()}
        </section>
    }
}

/// Carte éditable d'une question, avec ses signaux locaux.
#[component]
fn CarteQuestion(origine: RwSignal<Question>) -> impl IntoView {
    let q = origine.get_untracked();
    let id = q.id;
    let enonce = RwSignal::new(q.enonce);
    let explication = RwSignal::new(q.explication);
    let difficulte = RwSignal::new(q.difficulte.to_string());
    let bonne = RwSignal::new(q.bonne_reponse);
    let choix = RwSignal::new(q.choix);
    let courante = Callback::new(move |statut| {
        let o = origine.get_untracked();
        Question {
            enonce: enonce.get(),
            choix: choix.get(),
            bonne_reponse: bonne.get(),
            explication: explication.get(),
            difficulte: difficulte.get().parse().unwrap_or(0),
            statut,
            ..o
        }
    });
    view! {
        <article class="question">
            <Statut origine />
            <label for=format!("enonce-{id}")>"Énoncé"</label>
            <textarea id=format!("enonce-{id}") bind:value=enonce></textarea>
            <Choix id choix bonne />
            <label for=format!("explication-{id}")>"Explication"</label>
            <textarea id=format!("explication-{id}") bind:value=explication></textarea>
            <div><SelectDifficulte id difficulte /></div>
            <Enregistrement origine courante />
        </article>
    }
}

/// Badge du dernier statut enregistré.
#[component]
fn Statut(origine: RwSignal<Question>) -> impl IntoView {
    let classe = move || match origine.with(|q| q.statut) {
        StatutQuestion::Validee => "statut validee",
        StatutQuestion::Brouillon => "statut brouillon",
    };
    view! { <p><span class=classe>{move || libelle_statut(origine.with(|q| q.statut))}</span></p> }
}

/// Avis de modification, boutons d'enregistrement et erreurs d'une carte.
#[component]
fn Enregistrement(
    origine: RwSignal<Question>,
    courante: Callback<StatutQuestion, Question>,
) -> impl IntoView {
    let invalide = RwSignal::new(None::<String>);
    let action = Action::new_local(|q: &Question| modifier_question(q.clone()));
    let en_cours = action.pending();
    Effect::new(move |_| {
        if let Some(Ok(q)) = action.value().get() {
            origine.set(q);
        }
    });
    let enregistrer = move |statut| {
        let q = courante.run(statut);
        match verifier_question(&q) {
            Ok(()) if !en_cours.get_untracked() => {
                invalide.set(None);
                action.dispatch_local(q);
            }
            Ok(()) => {}
            Err(m) => invalide.set(Some(m)),
        }
    };
    let modifiee = move || est_modifiee(&origine.get(), &courante.run(origine.get().statut));
    view! {
        {move || modifiee().then(|| view! { <p class="non-enregistre" role="status">"Modifications non enregistrées"</p> })}
        <div class="actions">
            <button type="button" disabled=en_cours on:click=move |_| enregistrer(StatutQuestion::Validee)>
                "Valider"
            </button>
            <button type="button" disabled=en_cours on:click=move |_| enregistrer(StatutQuestion::Brouillon)>
                "Enregistrer en brouillon"
            </button>
        </div>
        {move || {
            let erreur = match action.value().get() {
                Some(Err(ErreurClient(m))) => Some(m),
                _ => None,
            };
            invalide.get().or(erreur).map(|m| view! { <p class="erreur" role="alert">{m}</p> })
        }}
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
fn Choix(id: Id, choix: RwSignal<Vec<String>>, bonne: RwSignal<u8>) -> impl IntoView {
    let nombre = choix.with_untracked(Vec::len);
    view! {
        <fieldset>
            <legend>"Choix (cocher la bonne réponse)"</legend>
            {(0..nombre)
                .map(|i| view! { <LigneChoix id indice=i as u8 choix bonne /> })
                .collect_view()}
        </fieldset>
    }
}

/// Une ligne : radio « bonne réponse » et texte du choix.
#[component]
fn LigneChoix(
    id: Id,
    indice: u8,
    choix: RwSignal<Vec<String>>,
    bonne: RwSignal<u8>,
) -> impl IntoView {
    let texte = move || choix.with(|c| c.get(usize::from(indice)).cloned().unwrap_or_default());
    let saisir = move |e| {
        choix.update(|c| {
            if let Some(t) = c.get_mut(usize::from(indice)) {
                *t = event_target_value(&e);
            }
        });
    };
    view! {
        <div class="choix">
            <input
                type="radio"
                name=format!("bonne-{id}")
                aria-label=format!("Bonne réponse : choix {}", indice + 1)
                prop:checked=move || bonne.get() == indice
                on:change=move |_| bonne.set(indice)
            />
            <input
                type="text"
                aria-label=format!("Choix {}", indice + 1)
                prop:value=texte
                on:input=saisir
            />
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
