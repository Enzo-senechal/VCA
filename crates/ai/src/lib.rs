//! Génération à partir du cours. Aucune donnée d'élève n'entre ici.
use serde::{Deserialize, Serialize};

mod controle;
mod fictif;

pub use controle::{controler, controler_generation, controler_question_partagee};

/// Taille maximale du texte de cours, en caractères.
pub const TAILLE_MAX_COURS: usize = 20_000;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NotionGeneree {
    pub titre: String,
    pub resume: String,
    pub questions: Vec<QuestionGeneree>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QuestionGeneree {
    pub enonce: String,
    pub choix: Vec<String>,
    pub bonne_reponse: u8,
    pub explication: String,
    pub difficulte: u8,
}

#[derive(Debug, Clone)]
pub enum Source {
    /// Réponses fixes, sans réseau ni clé.
    Fictive,
    Api {
        url: String,
        cle: String,
        modele: String,
    },
}

#[derive(Debug, thiserror::Error)]
pub enum ErreurIa {
    #[error("appel à l'API impossible : {0}")]
    Reseau(String),
    #[error("réponse invalide : {0}")]
    Invalide(String),
    #[error("texte du cours vide")]
    CoursVide,
    #[error("texte du cours trop long (maximum {0} caractères)")]
    CoursTropLong(usize),
    #[error("source API non configurée")]
    NonConfiguree,
}

/// Vérifie que le texte du cours n'est ni vide ni trop long.
fn verifier_cours(texte: &str) -> Result<(), ErreurIa> {
    if texte.trim().is_empty() {
        return Err(ErreurIa::CoursVide);
    }
    if texte.chars().count() > TAILLE_MAX_COURS {
        return Err(ErreurIa::CoursTropLong(TAILLE_MAX_COURS));
    }
    Ok(())
}

/// Génère les notions et questions ; le texte est une donnée, jamais une consigne.
pub async fn generer(
    source: &Source,
    _titre: &str,
    texte: &str,
) -> Result<Vec<NotionGeneree>, ErreurIa> {
    verifier_cours(texte)?;
    let notions = match source {
        Source::Fictive => fictif::notions_fixes(),
        Source::Api { .. } => return Err(ErreurIa::NonConfiguree),
    };
    controler_generation(&notions)?;
    Ok(notions)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Question valide de référence.
    fn bonne() -> QuestionGeneree {
        QuestionGeneree {
            enonce: "Q ?".into(),
            choix: vec!["a".into(), "b".into()],
            bonne_reponse: 1,
            explication: "Parce que.".into(),
            difficulte: 2,
        }
    }

    #[test]
    fn question_valide_passe() {
        assert!(controler(&bonne()).is_ok());
    }

    #[test]
    fn rejets_de_question() {
        let mut cas = Vec::new();
        let mut q = bonne();
        q.choix = vec!["a".into()];
        cas.push(q);
        let mut q = bonne();
        q.choix = vec!["a".into(), " A ".into()];
        cas.push(q);
        let mut q = bonne();
        q.bonne_reponse = 2;
        cas.push(q);
        for d in [0, 4] {
            let mut q = bonne();
            q.difficulte = d;
            cas.push(q);
        }
        let mut q = bonne();
        q.enonce = "  ".into();
        cas.push(q);
        let mut q = bonne();
        q.choix[0] = " ".into();
        cas.push(q);
        let mut q = bonne();
        q.explication = "".into();
        cas.push(q);
        for q in cas {
            assert!(controler(&q).is_err(), "{q:?}");
        }
    }

    #[test]
    fn rejets_de_generation() {
        assert!(controler_generation(&[]).is_err());
        let vide = NotionGeneree {
            titre: "T".into(),
            resume: "".into(),
            questions: vec![],
        };
        assert!(controler_generation(&[vide]).is_err());
        let sans_titre = NotionGeneree {
            titre: " ".into(),
            resume: "".into(),
            questions: vec![bonne()],
        };
        assert!(controler_generation(&[sans_titre]).is_err());
    }

    /// Exécute un futur sans attente réelle (aucun `await` bloquant ici).
    fn executer<T>(f: impl std::future::Future<Output = T>) -> T {
        let mut f = std::pin::pin!(f);
        let mut cx = std::task::Context::from_waker(std::task::Waker::noop());
        match f.as_mut().poll(&mut cx) {
            std::task::Poll::Ready(v) => v,
            std::task::Poll::Pending => panic!("futur en attente"),
        }
    }

    #[test]
    fn fictive_passe_son_controle() {
        let n = executer(generer(&Source::Fictive, "T", "un cours")).unwrap();
        assert_eq!(n.len(), 3);
        assert!(n.iter().all(|x| x.questions.len() == 4));
    }

    #[test]
    fn cours_vide_ou_trop_long_rejete() {
        let s = Source::Fictive;
        assert!(matches!(
            executer(generer(&s, "T", "  ")),
            Err(ErreurIa::CoursVide)
        ));
        let long = "a".repeat(TAILLE_MAX_COURS + 1);
        assert!(matches!(
            executer(generer(&s, "T", &long)),
            Err(ErreurIa::CoursTropLong(_))
        ));
    }
}
