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
    Effet {
        progres: nouveau_progres(progres, correcte),
        etat: nouvel_etat(etat, correcte, jour),
        munitions: munitions_gagnees(etat, correcte, gagnees_semaine),
    }
}

/// Munitions gagnées pour une réponse, plafond hebdomadaire appliqué.
fn munitions_gagnees(etat: EtatQuestion, correcte: bool, gagnees_semaine: u32) -> u32 {
    if !correcte {
        return 0;
    }
    let gain = if etat.deja_reussie {
        0
    } else if etat.ratee {
        MUNITIONS_RATTRAPEE
    } else {
        MUNITIONS_REUSSITE
    };
    gain.min(PLAFOND_SEMAINE.saturating_sub(gagnees_semaine))
}

/// Nouvel état de la question : une question ratée revient le lendemain.
fn nouvel_etat(etat: EtatQuestion, correcte: bool, jour: NaiveDate) -> EtatQuestion {
    if correcte {
        EtatQuestion {
            deja_reussie: true,
            ratee: false,
            a_revoir_le: None,
        }
    } else {
        EtatQuestion {
            deja_reussie: etat.deja_reussie,
            ratee: true,
            a_revoir_le: jour.succ_opt(),
        }
    }
}

/// Met à jour les compteurs et le niveau de la notion.
fn nouveau_progres(progres: ProgresNotion, correcte: bool) -> ProgresNotion {
    if correcte {
        apres_reussite(progres)
    } else {
        apres_echec(progres)
    }
}

/// Après une réussite : le niveau monte (max 3) après 3 réussites de suite.
fn apres_reussite(p: ProgresNotion) -> ProgresNotion {
    let reussites = p.reussites_suite.saturating_add(1);
    if reussites >= 3 {
        return remis_a_zero(p.niveau.saturating_add(1).min(3));
    }
    ProgresNotion {
        niveau: p.niveau,
        reussites_suite: reussites,
        echecs_suite: 0,
    }
}

/// Après un échec : le niveau baisse (min 1) après 2 échecs de suite.
fn apres_echec(p: ProgresNotion) -> ProgresNotion {
    let echecs = p.echecs_suite.saturating_add(1);
    if echecs >= 2 {
        return remis_a_zero(p.niveau.saturating_sub(1).max(1));
    }
    ProgresNotion {
        niveau: p.niveau,
        reussites_suite: 0,
        echecs_suite: echecs,
    }
}

/// Progrès au niveau donné, compteurs remis à zéro.
fn remis_a_zero(niveau: u8) -> ProgresNotion {
    ProgresNotion {
        niveau,
        reussites_suite: 0,
        echecs_suite: 0,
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

#[cfg(test)]
mod tests {
    use super::*;

    /// Date de test.
    fn date(a: i32, m: u32, j: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(a, m, j).unwrap()
    }

    /// Progrès de test.
    fn progres(niveau: u8, reussites_suite: u8, echecs_suite: u8) -> ProgresNotion {
        ProgresNotion {
            niveau,
            reussites_suite,
            echecs_suite,
        }
    }

    /// Réponse au 5 décembre 2026.
    fn repondre(p: ProgresNotion, e: EtatQuestion, ok: bool, gagnees: u32) -> Effet {
        appliquer_reponse(p, e, ok, gagnees, date(2026, 12, 5))
    }

    #[test]
    fn premiere_reussite_donne_10() {
        let effet = repondre(progres(1, 0, 0), EtatQuestion::default(), true, 0);
        assert_eq!(effet.munitions, 10);
    }

    #[test]
    fn reussite_apres_echec_donne_15() {
        let etat = EtatQuestion {
            ratee: true,
            ..Default::default()
        };
        assert_eq!(repondre(progres(1, 0, 0), etat, true, 0).munitions, 15);
    }

    #[test]
    fn question_deja_reussie_donne_0() {
        let etat = EtatQuestion {
            deja_reussie: true,
            ..Default::default()
        };
        assert_eq!(repondre(progres(1, 0, 0), etat, true, 0).munitions, 0);
    }

    #[test]
    fn plafond_a_295_donne_5() {
        let effet = repondre(progres(1, 0, 0), EtatQuestion::default(), true, 295);
        assert_eq!(effet.munitions, 5);
    }

    #[test]
    fn plafond_a_300_donne_0() {
        let effet = repondre(progres(1, 0, 0), EtatQuestion::default(), true, 300);
        assert_eq!(effet.munitions, 0);
    }

    #[test]
    fn mauvaise_reponse_donne_0() {
        let effet = repondre(progres(1, 0, 0), EtatQuestion::default(), false, 0);
        assert_eq!(effet.munitions, 0);
    }

    #[test]
    fn trois_reussites_montent_le_niveau() {
        let effet = repondre(progres(1, 2, 0), EtatQuestion::default(), true, 0);
        assert_eq!(effet.progres, progres(2, 0, 0));
    }

    #[test]
    fn niveau_ne_depasse_pas_3() {
        let effet = repondre(progres(3, 2, 0), EtatQuestion::default(), true, 0);
        assert_eq!(effet.progres, progres(3, 0, 0));
    }

    #[test]
    fn deux_echecs_baissent_le_niveau() {
        let effet = repondre(progres(2, 0, 1), EtatQuestion::default(), false, 0);
        assert_eq!(effet.progres, progres(1, 0, 0));
    }

    #[test]
    fn niveau_ne_descend_pas_sous_1() {
        let effet = repondre(progres(1, 0, 1), EtatQuestion::default(), false, 0);
        assert_eq!(effet.progres, progres(1, 0, 0));
    }

    #[test]
    fn reussite_remet_les_echecs_a_zero() {
        let effet = repondre(progres(2, 0, 1), EtatQuestion::default(), true, 0);
        assert_eq!(effet.progres, progres(2, 1, 0));
    }

    #[test]
    fn echec_remet_les_reussites_a_zero() {
        let effet = repondre(progres(2, 2, 0), EtatQuestion::default(), false, 0);
        assert_eq!(effet.progres, progres(2, 0, 1));
    }

    #[test]
    fn question_ratee_revient_le_lendemain() {
        let effet = repondre(progres(1, 0, 0), EtatQuestion::default(), false, 0);
        assert!(effet.etat.ratee);
        assert_eq!(effet.etat.a_revoir_le, Some(date(2026, 12, 6)));
    }

    #[test]
    fn question_ratee_le_31_decembre_revient_le_1er_janvier() {
        let p = progres(1, 0, 0);
        let effet = appliquer_reponse(p, EtatQuestion::default(), false, 0, date(2026, 12, 31));
        assert_eq!(effet.etat.a_revoir_le, Some(date(2027, 1, 1)));
    }

    #[test]
    fn reussite_efface_la_revision() {
        let etat = EtatQuestion {
            ratee: true,
            a_revoir_le: Some(date(2026, 12, 5)),
            ..Default::default()
        };
        let effet = repondre(progres(1, 0, 0), etat, true, 0);
        assert_eq!(
            effet.etat,
            EtatQuestion {
                deja_reussie: true,
                ratee: false,
                a_revoir_le: None
            }
        );
    }
}
