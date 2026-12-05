//! Tableau de bord de la classe.
use leptos::prelude::*;
use shared::Taux;

use super::calcul::{MIN_REPONSES, SEUIL_BLOQUANT, bloquantes, est_bloquante, pourcentage, trier};

/// Tableau de bord de la classe : taux de réussite par notion et par élève.
#[component]
pub fn Tableau() -> impl IntoView {
    let donnees = LocalResource::new(crate::client::tableau);
    view! {
        <section class="tableau">
            {move || match donnees.get() {
                None => view! { <p>"Chargement…"</p> }.into_any(),
                Some(Err(e)) => view! { <p class="erreur">{e.0}</p> }.into_any(),
                Some(Ok(t)) => view! {
                    {resume(&t.par_notion)}
                    <div class="tableaux">
                        <Section titre="Par notion" taux=t.par_notion />
                        <Section titre="Par élève" taux=t.par_eleve />
                    </div>
                }
                .into_any(),
            }}
        </section>
    }
}

/// Résumé en tête : les notions à reprendre en classe.
fn resume(par_notion: &[Taux]) -> impl IntoView + use<> {
    let a_reprendre = bloquantes(par_notion);
    if a_reprendre.is_empty() {
        view! { <p class="resume">"Aucune notion bloquante pour l'instant."</p> }.into_any()
    } else {
        view! {
            <p class="resume">
                "À reprendre en classe : " <strong>{a_reprendre.join(", ")}</strong>
            </p>
        }
        .into_any()
    }
}

/// Une section du tableau : titre et lignes triées.
#[component]
fn Section(titre: &'static str, taux: Vec<Taux>) -> impl IntoView {
    let lignes = trier(&taux).into_iter().map(ligne).collect_view();
    view! {
        <div>
        <h3>{titre}</h3>
        <table class="taux">
            <thead>
                <tr>
                    <th>"Libellé"</th>
                    <th>"Réussite"</th>
                    <th>"Réponses"</th>
                    <th>"Alerte"</th>
                </tr>
            </thead>
            <tbody>{lignes}</tbody>
        </table>
        <p class="muet">
            {format!(
                "Bloquante : moins de {SEUIL_BLOQUANT} % de réussite. Sous {MIN_REPONSES} réponses : pas assez de données."
            )}
        </p>
        </div>
    }
}

/// Une ligne du tableau pour un taux.
fn ligne(t: Taux) -> impl IntoView {
    let reussite = match pourcentage(&t) {
        Some(p) => format!("{p} %"),
        None => "pas assez de données".to_string(),
    };
    let muet = pourcentage(&t).is_none();
    let alerte = est_bloquante(&t).then(|| view! { <span class="bloquante">"Bloquante"</span> });
    view! {
        <tr>
            <td>{t.libelle}</td>
            <td class:muet=muet>{reussite}</td>
            <td>{t.reponses}</td>
            <td>{alerte}</td>
        </tr>
    }
}
