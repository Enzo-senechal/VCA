//! Contrat commun. Toute modification se décide à 6.
use chrono::NaiveDate;
use serde::{Deserialize, Serialize};

pub type Id = i64;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Role {
    Eleve,
    Prof,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Equipe {
    A,
    B,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum StatutQuestion {
    Brouillon,
    Validee,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Utilisateur {
    pub id: Id,
    pub pseudo: String,
    pub role: Role,
    pub equipe: Option<Equipe>,
    pub visible_podium: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Notion {
    pub id: Id,
    pub cours_id: Id,
    pub titre: String,
    pub resume: String,
    pub ordre: u32,
}

/// Version complète : serveur et prof uniquement.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Question {
    pub id: Id,
    pub notion_id: Id,
    pub enonce: String,
    pub choix: Vec<String>,
    pub bonne_reponse: u8,
    pub explication: String,
    pub difficulte: u8, // 1 à 3
    pub statut: StatutQuestion,
}

/// Version envoyée à l'élève : jamais la réponse.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QuestionEleve {
    pub id: Id,
    pub enonce: String,
    pub choix: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Seance {
    pub jour: NaiveDate,
    pub notion: Notion,
    pub questions: Vec<QuestionEleve>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JourDisponible {
    pub jour: NaiveDate,
    pub terminee: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReponseRequete {
    pub question_id: Id,
    pub choix: u8,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReponseResultat {
    pub correcte: bool,
    pub bonne_reponse: u8,
    pub explication: String,
    pub munitions_gagnees: u32,
    pub total_semaine: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MonEtat {
    pub moi: Utilisateur,
    pub aujourdhui: NaiveDate,
    pub gagnees_semaine: u32,
    pub solde: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LignePodium {
    pub rang: u8, // 1 à 3
    pub pseudo: String,
    pub points: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Podium {
    pub top3: Vec<LignePodium>,
    pub mes_points: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImportCours {
    pub titre: String,
    pub texte: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CoursImporte {
    pub cours_id: Id,
    pub notions: Vec<Notion>,
    pub questions: Vec<Question>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Taux {
    pub libelle: String, // titre de notion ou pseudo
    pub reponses: u32,
    pub reussites: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TableauProf {
    pub par_notion: Vec<Taux>,
    pub par_eleve: Vec<Taux>,
    pub bloquantes: Vec<Id>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Depense {
    pub munitions: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Solde {
    pub solde: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VisiblePodium {
    pub visible: bool,
}
