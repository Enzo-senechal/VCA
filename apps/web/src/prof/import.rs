//! Formulaire d'import d'un cours : collage, attente, erreurs.
use crate::client::{ErreurClient, importer};
use leptos::prelude::*;
use shared::{CoursImporte, Id, ImportCours};

/// Nettoie le titre et le texte ; renvoie un message clair si l'un est vide.
pub fn preparer_import(titre: &str, texte: &str) -> Result<ImportCours, String> {
    let (titre, texte) = (titre.trim(), texte.trim());
    if titre.is_empty() {
        return Err("Donnez un titre au cours.".to_string());
    }
    if texte.is_empty() {
        return Err("Collez le texte du cours.".to_string());
    }
    Ok(ImportCours {
        titre: titre.to_string(),
        texte: texte.to_string(),
    })
}

/// Formulaire d'import d'un cours : titre et texte collé, appelle `importe` en cas de succès.
#[component]
pub fn Import(importe: Callback<Id>) -> impl IntoView {
    let titre = RwSignal::new(String::new());
    let texte = RwSignal::new(String::new());
    let invalide = RwSignal::new(None::<String>);
    let action = Action::new_local(|c: &ImportCours| importer(c.clone()));
    let en_cours = action.pending();
    Effect::new(move |_| {
        if let Some(Ok(c)) = action.value().get() {
            importe.run(c.cours_id);
        }
    });
    let envoyer = move |_| {
        if en_cours.get_untracked() {
            return;
        }
        match preparer_import(&titre.get_untracked(), &texte.get_untracked()) {
            Ok(cours) => {
                invalide.set(None);
                action.dispatch_local(cours);
            }
            Err(m) => invalide.set(Some(m)),
        }
    };
    view! {
        <form class="import" on:submit=|e| e.prevent_default()>
            <label for="cours-titre">"Titre du cours"</label>
            <input id="cours-titre" type="text" bind:value=titre />
            <label for="cours-texte">"Texte du cours"</label>
            <textarea id="cours-texte" rows="20" cols="80" bind:value=texte></textarea>
            <button type="button" disabled=en_cours on:click=envoyer>
                {move || if en_cours.get() { "Import en cours…" } else { "Importer" }}
            </button>
            <Etat action invalide />
        </form>
    }
}

/// Note d'attente, erreurs et résumé de l'import.
#[component]
fn Etat(
    action: Action<ImportCours, Result<CoursImporte, ErreurClient>>,
    invalide: RwSignal<Option<String>>,
) -> impl IntoView {
    move || {
        if action.pending().get() {
            return view! { <p class="muet">"La génération peut prendre une minute."</p> }
                .into_any();
        }
        let message = match action.value().get() {
            _ if invalide.get().is_some() => invalide.get(),
            Some(Err(ErreurClient(m))) => Some(m),
            Some(Ok(c)) => {
                let resume = format!(
                    "{} notions, {} questions à relire.",
                    c.notions.len(),
                    c.questions.len()
                );
                return view! { <p>{resume}</p> }.into_any();
            }
            None => None,
        };
        message
            .map(|m| view! { <p class="erreur" role="alert">{m}</p> }.into_any())
            .unwrap_or_else(|| ().into_any())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn import_valide() {
        let c = preparer_import("Titre", "Texte").unwrap();
        assert_eq!((c.titre.as_str(), c.texte.as_str()), ("Titre", "Texte"));
    }

    #[test]
    fn titre_vide() {
        assert_eq!(
            preparer_import("  ", "Texte").unwrap_err(),
            "Donnez un titre au cours."
        );
    }

    #[test]
    fn texte_blanc() {
        assert_eq!(
            preparer_import("Titre", " \n\t").unwrap_err(),
            "Collez le texte du cours."
        );
    }

    #[test]
    fn valeurs_rognees() {
        let c = preparer_import("  T ", "\n x \n").unwrap();
        assert_eq!((c.titre.as_str(), c.texte.as_str()), ("T", "x"));
    }
}
