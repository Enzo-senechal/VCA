//! Moteur de progression : fonctions pures, la date est toujours un paramètre.
//! PROVISOIRE : les corps ci-dessous évitent de bloquer les autres parties.
//! La partie 1 les remplace sans changer les signatures.
#![allow(unused_variables)]
use chrono::NaiveDate;
use shared::Id;

pub const MUNITIONS_REUSSITE: u32 = 10;
pub const MUNITIONS_RATTRAPEE: u32 = 15;
pub const PLAFOND_SEMAINE: u32 = 300;
pub const QUESTIONS_PAR_SEANCE: usize = 5;
pub const POINTS_SEANCE: u32 = 10;
pub const POINTS_ERREUR_CORRIGEE: u32 = 5;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ProgresNotion {
    pub niveau: u8, // 1 à 3
    pub reussites_suite: u8,
    pub echecs_suite: u8,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct EtatQuestion {
    pub deja_reussie: bool,
    pub ratee: bool, // dernière réponse fausse
    pub a_revoir_le: Option<NaiveDate>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Effet {
    pub progres: ProgresNotion,
    pub etat: EtatQuestion,
    pub munitions: u32,
}

pub struct Candidate {
    pub question_id: Id,
    pub difficulte: u8,
    pub etat: EtatQuestion,
}

pub fn appliquer_reponse(
    progres: ProgresNotion,
    etat: EtatQuestion,
    correcte: bool,
    gagnees_semaine: u32,
    jour: NaiveDate,
) -> Effet {
    // PROVISOIRE : ni difficulté, ni plafond, ni retour des erreurs.
    let munitions = if correcte { MUNITIONS_REUSSITE } else { 0 };
    Effet {
        progres,
        etat,
        munitions,
    }
}

/// Révisions dues d'abord, puis questions jamais réussies proches du niveau.
pub fn composer_seance(candidates: &[Candidate], niveau: u8, jour: NaiveDate) -> Vec<Id> {
    // PROVISOIRE : les premières candidates.
    candidates
        .iter()
        .take(QUESTIONS_PAR_SEANCE)
        .map(|c| c.question_id)
        .collect()
}

/// Du lundi de la semaine en cours jusqu'à aujourd'hui inclus.
pub fn jours_rattrapables(aujourdhui: NaiveDate) -> Vec<NaiveDate> {
    // PROVISOIRE : aujourd'hui seulement.
    vec![aujourdhui]
}

pub fn points_podium(seances_terminees: u32, erreurs_corrigees: u32) -> u32 {
    seances_terminees * POINTS_SEANCE + erreurs_corrigees * POINTS_ERREUR_CORRIGEE
}
