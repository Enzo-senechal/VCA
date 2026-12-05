//! Tableau de bord de la classe.
use leptos::prelude::*;
use shared::Taux;

use super::calcul::{est_bloquante, pourcentage, trier};

/// Tableau de bord de la classe : taux de réussite par notion et par élève.
#[component]
pub fn Tableau() -> impl IntoView {
    let donnees = LocalResource::new(crate::client::tableau);
    view! {
        <section class="tableau">
            <h2>"Tableau de bord"</h2>
            {move || match donnees.get() {
                None => view! { <p>"Chargement…"</p> }.into_any(),
                Some(Err(e)) => view! { <p class="erreur">{e.0}</p> }.into_any(),
                Some(Ok(t)) => view! {
                    <Section titre="Par notion" taux=t.par_notion />
                    <Section titre="Par élève" taux=t.par_eleve />
                }
                .into_any(),
            }}
        </section>
    }
}

/// Une section du tableau : titre et lignes triées.
#[component]
fn Section(titre: &'static str, taux: Vec<Taux>) -> impl IntoView {
    let lignes = trier(&taux).into_iter().map(ligne).collect_view();
    view! {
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
