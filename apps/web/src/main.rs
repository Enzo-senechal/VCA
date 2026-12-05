//! Coquille (partie 4). Les parties 5 et 6 exposent chacune un composant `Page`.
mod client;
mod commun;
mod eleve;
mod jeu;
mod prof;
mod stockage;

use commun::{Chargement, Erreur};
use leptos::prelude::*;
use leptos::task::spawn_local;
use shared::{Id, Role, Utilisateur};

#[derive(Clone, Copy, PartialEq)]
enum Ecran {
    Eleve,
    Prof,
    Match,
}

/// Compte mémorisé s'il existe encore, sinon le premier élève.
fn compte_initial(comptes: &[Utilisateur], memorise: Option<Id>) -> Option<&Utilisateur> {
    comptes
        .iter()
        .find(|c| Some(c.id) == memorise)
        .or_else(|| comptes.iter().find(|c| c.role == Role::Eleve))
        .or_else(|| comptes.first())
}

fn ecran_de(role: Role) -> Ecran {
    match role {
        Role::Eleve => Ecran::Eleve,
        Role::Prof => Ecran::Prof,
    }
}

#[component]
fn App() -> impl IntoView {
    // La liste des comptes n'existe qu'en démo : l'obtenir prouve qu'on y est.
    let comptes = LocalResource::new(client::comptes);
    view! {
        {move || match comptes.get() {
            None => view! { <main><Chargement /></main> }.into_any(),
            Some(Err(erreur)) => {
                let reessayer = Callback::new(move |()| comptes.refetch());
                view! { <main><Erreur erreur reessayer /></main> }.into_any()
            }
            Some(Ok(liste)) => view! { <Coquille comptes=liste /> }.into_any(),
        }}
    }
}

#[component]
fn Coquille(comptes: Vec<Utilisateur>) -> impl IntoView {
    let Some(initial) = compte_initial(&comptes, stockage::compte()).cloned() else {
        return view! { <main><p>"Aucun compte de démo."</p></main> }.into_any();
    };
    stockage::choisir_compte(initial.id);
    let role = RwSignal::new(initial.role);
    let ecran = RwSignal::new(ecran_de(initial.role));
    // Changer cette valeur recharge l'écran affiché.
    let version = RwSignal::new(0u32);
    let recharger = Callback::new(move |()| version.update(|v| *v += 1));
    let choisir = Callback::new(move |compte: (Id, Role)| {
        stockage::choisir_compte(compte.0);
        role.set(compte.1);
        ecran.set(ecran_de(compte.1));
        recharger.run(());
    });
    let au_match = Callback::new(move |()| ecran.set(Ecran::Match));
    view! {
        <header class="pile">
            <ChoixCompte comptes initial=initial.id choisir />
            <Navigation role ecran />
        </header>
        <main>
            {move || {
                version.track();
                match ecran.get() {
                    Ecran::Eleve => view! { <eleve::Page au_match /> }.into_any(),
                    Ecran::Prof => view! { <prof::Page /> }.into_any(),
                    Ecran::Match => view! { <jeu::Page /> }.into_any(),
                }
            }}
            <JourSuivant recharger />
        </main>
    }
    .into_any()
}

#[component]
fn ChoixCompte(
    comptes: Vec<Utilisateur>,
    initial: Id,
    choisir: Callback<(Id, Role)>,
) -> impl IntoView {
    let roles: Vec<(Id, Role)> = comptes.iter().map(|c| (c.id, c.role)).collect();
    let changer = move |evenement| {
        let id = event_target_value(&evenement).parse().ok();
        if let Some(compte) = roles.iter().find(|c| Some(c.0) == id) {
            choisir.run(*compte);
        }
    };
    view! {
        <label>
            "Compte démo"
            <select on:change=changer>
                {comptes
                    .into_iter()
                    .map(|c| view! {
                        <option value=c.id.to_string() selected=c.id == initial>{c.pseudo}</option>
                    })
                    .collect_view()}
            </select>
        </label>
    }
}

#[component]
fn Navigation(role: RwSignal<Role>, ecran: RwSignal<Ecran>) -> impl IntoView {
    let onglet = move |cible: Ecran, nom: &'static str| {
        view! {
            <button
                aria-current=move || (ecran.get() == cible).then_some("page")
                on:click=move |_| ecran.set(cible)
            >
                {nom}
            </button>
        }
    };
    view! {
        <nav>
            {move || match role.get() {
                Role::Eleve => view! { {onglet(Ecran::Eleve, "Réviser")} {onglet(Ecran::Match, "Match")} }.into_any(),
                Role::Prof => view! { {onglet(Ecran::Prof, "Prof")} }.into_any(),
            }}
        </nav>
    }
}

/// Avance la date de démo.
#[component]
fn JourSuivant(recharger: Callback<()>) -> impl IntoView {
    let en_cours = RwSignal::new(false);
    let erreur = RwSignal::new(None);
    let avancer = Callback::new(move |()| {
        if en_cours.get_untracked() {
            return;
        }
        en_cours.set(true);
        erreur.set(None);
        spawn_local(async move {
            match client::jour_suivant().await {
                Ok(()) => recharger.run(()),
                Err(e) => erreur.set(Some(e)),
            }
            en_cours.set(false);
        });
    });
    view! {
        <p>
            <button disabled=move || en_cours.get() on:click=move |_| avancer.run(())>
                "Démo : jour suivant"
            </button>
        </p>
        {move || erreur.get().map(|erreur| view! { <Erreur erreur reessayer=avancer /> })}
    }
}

fn main() {
    leptos::mount::mount_to_body(App);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn compte(id: Id, role: Role) -> Utilisateur {
        Utilisateur {
            id,
            pseudo: format!("c{id}"),
            role,
            equipe: None,
            visible_podium: false,
        }
    }

    #[test]
    fn compte_memorise_sinon_premier_eleve() {
        let comptes = [compte(1, Role::Prof), compte(2, Role::Eleve)];
        let id = |memorise| compte_initial(&comptes, memorise).map(|c| c.id);
        assert_eq!(id(Some(1)), Some(1));
        assert_eq!(id(Some(9)), Some(2));
        assert_eq!(id(None), Some(2));
        assert!(compte_initial(&[], None).is_none());
    }
}
