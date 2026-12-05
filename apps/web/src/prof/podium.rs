//! Podium de la semaine, lisible sur grand écran.
use leptos::prelude::*;
use shared::LignePodium;

/// Podium de la semaine : les trois premiers, le premier au centre.
#[component]
pub fn Podium() -> impl IntoView {
    let donnees = LocalResource::new(crate::client::podium);
    view! {
        <section class="podium-page">
            {move || match donnees.get() {
                None => view! { <p>"Chargement…"</p> }.into_any(),
                Some(Err(e)) => view! { <p class="erreur">{e.0}</p> }.into_any(),
                Some(Ok(p)) => affichage(p.top3).into_any(),
            }}
        </section>
    }
}

/// Podium ou message d'absence, avec la légende des points.
fn affichage(top3: Vec<LignePodium>) -> impl IntoView {
    let vide = top3.is_empty();
    view! {
        {if vide {
            view! {
                <p class="muet">
                    "Personne sur le podium cette semaine : les élèves choisissent d'y apparaître."
                </p>
            }
            .into_any()
        } else {
            view! { <div class="podium">{ordre_affichage(top3).into_iter().map(bloc).collect_view()}</div> }
                .into_any()
        }}
        <p class="muet">
            "Le podium récompense la régularité : 10 points par séance, 5 par erreur corrigée."
        </p>
    }
}

/// Un bloc du podium : rang, pseudo et points.
fn bloc(ligne: LignePodium) -> impl IntoView {
    view! {
        <div class=format!("marche rang{}", ligne.rang)>
            <span class="rang">{ligne.rang}</span>
            <span class="pseudo">{ligne.pseudo}</span>
            <span class="points">{format!("{} pts", ligne.points)}</span>
        </div>
    }
}

/// Ordre visuel du podium : 2e, 1er, 3e (les rangs absents sont ignorés).
fn ordre_affichage(mut top3: Vec<LignePodium>) -> Vec<LignePodium> {
    let position = |rang: u8| match rang {
        2 => 0,
        1 => 1,
        _ => 2,
    };
    top3.sort_by_key(|l| position(l.rang));
    top3
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ligne(rang: u8) -> LignePodium {
        LignePodium {
            rang,
            pseudo: format!("p{rang}"),
            points: 10,
        }
    }

    #[test]
    fn place_le_premier_au_centre() {
        let rangs: Vec<u8> = ordre_affichage(vec![ligne(1), ligne(2), ligne(3)])
            .iter()
            .map(|l| l.rang)
            .collect();
        assert_eq!(rangs, [2, 1, 3]);
    }

    #[test]
    fn accepte_une_liste_vide_ou_partielle() {
        assert!(ordre_affichage(vec![]).is_empty());
        assert_eq!(ordre_affichage(vec![ligne(1)]).len(), 1);
    }
}
