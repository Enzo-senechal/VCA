//! Génération à partir du cours. Aucune donnée d'élève n'entre ici.
use serde::{Deserialize, Serialize};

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
}

/// PROVISOIRE : la partie 3 complète la source API et le contenu fictif.
pub async fn generer(
    source: &Source,
    titre: &str,
    texte: &str,
) -> Result<Vec<NotionGeneree>, ErreurIa> {
    match source {
        Source::Fictive => Ok(vec![NotionGeneree {
            titre: titre.to_string(),
            resume: texte.chars().take(200).collect(),
            questions: vec![QuestionGeneree {
                enonce: "Question fictive : combien font 2 + 2 ?".into(),
                choix: vec!["3".into(), "4".into()],
                bonne_reponse: 1,
                explication: "2 + 2 = 4.".into(),
                difficulte: 1,
            }],
        }]),
        Source::Api { .. } => Err(ErreurIa::Reseau("source API pas encore écrite".into())),
    }
}
