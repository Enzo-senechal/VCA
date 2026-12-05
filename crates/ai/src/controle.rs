//! Contrôle des questions : tout contenu généré passe ici avant d'être gardé.
use crate::{ErreurIa, NotionGeneree, QuestionGeneree};

/// Refuse un texte vide (espaces compris) avec un message clair.
fn exiger(valeur: &str, nom: &str) -> Result<(), ErreurIa> {
    if valeur.trim().is_empty() {
        return Err(ErreurIa::Invalide(format!("{nom} vide")));
    }
    Ok(())
}

/// Refuse deux choix identiques (espaces et casse ignorés).
fn sans_doublon(choix: &[String]) -> Result<(), ErreurIa> {
    let mut vus: Vec<String> = Vec::new();
    for c in choix {
        let norme = c.trim().to_lowercase();
        if vus.contains(&norme) {
            return Err(ErreurIa::Invalide("choix en double".into()));
        }
        vus.push(norme);
    }
    Ok(())
}

/// Règles communes à toute question, générée ou partagée.
fn controler_champs(
    enonce: &str,
    choix: &[String],
    bonne: u8,
    explication: &str,
    difficulte: u8,
) -> Result<(), ErreurIa> {
    exiger(enonce, "énoncé")?;
    exiger(explication, "explication")?;
    if choix.len() < 2 {
        return Err(ErreurIa::Invalide("au moins 2 choix requis".into()));
    }
    for c in choix {
        exiger(c, "choix")?;
    }
    sans_doublon(choix)?;
    if usize::from(bonne) >= choix.len() {
        return Err(ErreurIa::Invalide("bonne réponse hors des choix".into()));
    }
    if !(1..=3).contains(&difficulte) {
        return Err(ErreurIa::Invalide("difficulté hors de 1 à 3".into()));
    }
    Ok(())
}

/// Contrôle une question générée.
pub fn controler(question: &QuestionGeneree) -> Result<(), ErreurIa> {
    controler_champs(
        &question.enonce,
        &question.choix,
        question.bonne_reponse,
        &question.explication,
        question.difficulte,
    )
}

/// Contrôle une question de l'application (ex. modification par le prof).
pub fn controler_question_partagee(q: &shared::Question) -> Result<(), ErreurIa> {
    controler_champs(
        &q.enonce,
        &q.choix,
        q.bonne_reponse,
        &q.explication,
        q.difficulte,
    )
}

/// Contrôle toutes les notions : titre non vide, au moins une question valide.
pub fn controler_generation(notions: &[NotionGeneree]) -> Result<(), ErreurIa> {
    if notions.is_empty() {
        return Err(ErreurIa::Invalide("aucune notion générée".into()));
    }
    for n in notions {
        exiger(&n.titre, "titre de notion")?;
        if n.questions.is_empty() {
            return Err(ErreurIa::Invalide("notion sans question".into()));
        }
        n.questions.iter().try_for_each(controler)?;
    }
    Ok(())
}
