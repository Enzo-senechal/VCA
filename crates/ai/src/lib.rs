//! Génération à partir du cours. Aucune donnée d'élève n'entre ici.
// À retirer quand les fonctions sont écrites.
#![allow(unused_variables)]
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

pub async fn generer(
    source: &Source,
    titre: &str,
    texte: &str,
) -> Result<Vec<NotionGeneree>, ErreurIa> {
    todo!()
}
