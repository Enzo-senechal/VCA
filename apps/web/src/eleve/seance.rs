//! Une séance : questions une par une, correction, explication, munitions.
use super::avancement::{self, Faite};
use crate::client::{self, ErreurClient};
use crate::commun::{Chargement, Erreur};
use crate::stockage;
use chrono::NaiveDate;
use leptos::prelude::*;
use leptos::task::spawn_local;
use shared::{QuestionEleve, ReponseRequete, ReponseResultat};

fn cle(jour: NaiveDate) -> String {
    avancement::cle(stockage::compte().unwrap_or_default(), jour)
}

fn deja_faites(jour: NaiveDate) -> Vec<Faite> {
    avancement::lire(&stockage::lire(&cle(jour)).unwrap_or_default())
}

fn memoriser(jour: NaiveDate, faite: Faite) {
    let mut faites = deja_faites(jour);
    faites.push(faite);
    stockage::ecrire(&cle(jour), &avancement::ecrire(&faites));
}

#[component]
pub fn Seance(jour: NaiveDate, aller: Callback<Option<NaiveDate>>) -> impl IntoView {
    let seance = LocalResource::new(move || client::seance(jour));
    view! {
        <button on:click=move |_| aller.run(None)>"← Accueil"</button>
        {move || match seance.get() {
            None => view! { <Chargement /> }.into_any(),
            Some(Err(erreur)) => {
                let reessayer = Callback::new(move |()| seance.refetch());
                view! { <Erreur erreur reessayer /> }.into_any()
            }
            Some(Ok(seance)) => view! { <Deroule seance aller /> }.into_any(),
        }}
    }
}

/// Enchaîne les questions sans réponse.
#[component]
fn Deroule(seance: shared::Seance, aller: Callback<Option<NaiveDate>>) -> impl IntoView {
    let jour = seance.jour;
    let questions = StoredValue::new(seance.questions);
    let position = move || questions.with_value(|q| avancement::suivante(q, &deja_faites(jour)));
    let courante = RwSignal::new(position());
    let continuer = Callback::new(move |()| courante.set(position()));
    view! {
        <h1>{seance.notion.titre}</h1>
        <p class="carte">{seance.notion.resume}</p>
        {move || match courante.get() {
            None => view! { <Bilan jour aller /> }.into_any(),
            Some(index) => {
                let total = questions.with_value(Vec::len);
                let question = questions.with_value(|q| q[index].clone());
                view! {
                    <p>"Question " {index + 1} " sur " {total}</p>
                    <Question jour question continuer />
                }
                .into_any()
            }
        }}
    }
}

#[derive(Clone, Copy)]
struct Reponse {
    envoi: RwSignal<bool>,
    choisi: RwSignal<Option<u8>>,
    resultat: RwSignal<Option<ReponseResultat>>,
    erreur: RwSignal<Option<ErreurClient>>,
}

impl Reponse {
    fn new() -> Self {
        Self {
            envoi: RwSignal::new(false),
            choisi: RwSignal::new(None),
            resultat: RwSignal::new(None),
            erreur: RwSignal::new(None),
        }
    }

    /// Un second appui pendant l'envoi, ou après la correction, est ignoré.
    fn envoyer(self, jour: NaiveDate, requete: ReponseRequete, passer: Callback<()>) {
        if self.envoi.get_untracked() || self.resultat.with_untracked(Option::is_some) {
            return;
        }
        self.envoi.set(true);
        self.choisi.set(Some(requete.choix));
        self.erreur.set(None);
        spawn_local(async move {
            let question_id = requete.question_id;
            match client::repondre(jour, requete).await {
                Ok(resultat) => {
                    let munitions = resultat.munitions_gagnees;
                    memoriser(
                        jour,
                        Faite {
                            question_id,
                            munitions,
                        },
                    );
                    self.resultat.try_set(Some(resultat));
                }
                // Réponse déjà enregistrée (autre appareil, réponse perdue) : on avance.
                Err(e) if e.0 == client::CONFLIT => {
                    memoriser(
                        jour,
                        Faite {
                            question_id,
                            munitions: 0,
                        },
                    );
                    passer.try_run(());
                }
                Err(e) => {
                    self.erreur.try_set(Some(e));
                }
            }
            self.envoi.try_set(false);
        });
    }
}

/// Classe et repère écrit d'un choix une fois la correction connue.
fn marque(index: u8, choisi: Option<u8>, bonne: Option<u8>) -> (&'static str, &'static str) {
    match bonne {
        Some(b) if b == index => ("juste", "✔ Bonne réponse : "),
        Some(_) if choisi == Some(index) => ("faux", "✘ Ta réponse : "),
        _ => ("", ""),
    }
}

#[component]
fn Question(jour: NaiveDate, question: QuestionEleve, continuer: Callback<()>) -> impl IntoView {
    let reponse = Reponse::new();
    let question_id = question.id;
    let envoyer = Callback::new(move |choix: u8| {
        reponse.envoyer(jour, ReponseRequete { question_id, choix }, continuer);
    });
    let reessayer = Callback::new(move |()| {
        if let Some(choix) = reponse.choisi.get_untracked() {
            envoyer.run(choix);
        }
    });
    view! {
        <h2>{question.enonce}</h2>
        <div class="pile choix">
            {(0u8..)
                .zip(question.choix)
                .map(|(index, texte)| view! { <Choix index texte reponse envoyer /> })
                .collect_view()}
        </div>
        {move || reponse.erreur.get().map(|erreur| view! { <Erreur erreur reessayer /> })}
        {move || reponse.resultat.get().map(|resultat| view! { <Correction resultat continuer /> })}
    }
}

#[component]
fn Choix(index: u8, texte: String, reponse: Reponse, envoyer: Callback<u8>) -> impl IntoView {
    let marquer = move || {
        let bonne = reponse
            .resultat
            .with(|r| r.as_ref().map(|r| r.bonne_reponse));
        marque(index, reponse.choisi.get(), bonne)
    };
    view! {
        <button
            class=move || marquer().0
            disabled=move || reponse.envoi.get() || reponse.resultat.with(Option::is_some)
            on:click=move |_| envoyer.run(index)
        >
            {move || marquer().1}
            {texte}
        </button>
    }
}

#[component]
fn Correction(resultat: ReponseResultat, continuer: Callback<()>) -> impl IntoView {
    let verdict = if resultat.correcte {
        "✔ Bravo !"
    } else {
        "✘ Pas cette fois."
    };
    view! {
        <div class="carte pile" role="status">
            <strong>{verdict}</strong>
            <span>{resultat.explication}</span>
            <span>
                "+" {resultat.munitions_gagnees} " munitions (" {resultat.total_semaine}
                " cette semaine)"
            </span>
            <button class="principal" on:click=move |_| continuer.run(())>"Continuer"</button>
        </div>
    }
}

#[component]
fn Bilan(jour: NaiveDate, aller: Callback<Option<NaiveDate>>) -> impl IntoView {
    let gagnees: u32 = deja_faites(jour).iter().map(|f| f.munitions).sum();
    view! {
        <div class="carte pile" role="status">
            <strong>"✔ Séance terminée"</strong>
            <span>{gagnees} " munitions gagnées pendant cette séance."</span>
            <button class="principal" on:click=move |_| aller.run(None)>"Retour à l'accueil"</button>
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::marque;

    #[test]
    fn la_correction_est_ecrite_pas_seulement_coloree() {
        assert_eq!(marque(0, Some(1), None), ("", ""));
        assert_eq!(marque(0, Some(1), Some(0)).0, "juste");
        assert_eq!(marque(1, Some(1), Some(0)).0, "faux");
        assert!(!marque(1, Some(1), Some(0)).1.is_empty());
        assert_eq!(marque(2, Some(1), Some(0)), ("", ""));
    }
}
