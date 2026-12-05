//! Moteur de progression : munitions, niveau, révisions, séances et podium.
//! Fonctions pures uniquement : la date est toujours un paramètre.
//! Le moteur ne lit jamais l'horloge, la base de données ni le réseau.
use chrono::{Datelike, Duration, NaiveDate};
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
    let mut dues: Vec<&Candidate> = candidates.iter().filter(|c| est_due(c, jour)).collect();
    dues.sort_by_key(|c| (c.etat.a_revoir_le, c.question_id));
    let mut nouvelles: Vec<&Candidate> = candidates.iter().filter(|c| est_nouvelle(c)).collect();
    nouvelles.sort_by_key(|c| (c.difficulte.abs_diff(niveau), c.question_id));
    let mut ids: Vec<Id> = Vec::new();
    for c in dues.into_iter().chain(nouvelles) {
        if ids.len() == QUESTIONS_PAR_SEANCE {
            break;
        }
        if !ids.contains(&c.question_id) {
            ids.push(c.question_id);
        }
    }
    ids
}

/// Vrai si la révision de la question est due au plus tard ce jour.
fn est_due(c: &Candidate, jour: NaiveDate) -> bool {
    c.etat.a_revoir_le.is_some_and(|d| d <= jour)
}

/// Vrai si la question n'a jamais été réussie et n'attend aucune révision.
fn est_nouvelle(c: &Candidate) -> bool {
    !c.etat.deja_reussie && c.etat.a_revoir_le.is_none()
}

/// Du lundi de la semaine en cours jusqu'à aujourd'hui inclus.
pub fn jours_rattrapables(aujourdhui: NaiveDate) -> Vec<NaiveDate> {
    let ecart = i64::from(aujourdhui.weekday().num_days_from_monday());
    let lundi = aujourdhui - Duration::days(ecart);
    lundi.iter_days().take_while(|d| *d <= aujourdhui).collect()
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

    /// Candidate de test.
    fn cand(
        id: Id,
        difficulte: u8,
        deja_reussie: bool,
        a_revoir_le: Option<NaiveDate>,
    ) -> Candidate {
        Candidate {
            question_id: id,
            difficulte,
            etat: EtatQuestion {
                deja_reussie,
                ratee: a_revoir_le.is_some(),
                a_revoir_le,
            },
        }
    }

    /// Séance de test au 5 décembre 2026, niveau 2.
    fn seance(c: &[Candidate]) -> Vec<Id> {
        composer_seance(c, 2, date(2026, 12, 5))
    }

    #[test]
    fn revisions_dues_puis_niveau_puis_voisins() {
        let c = vec![
            cand(1, 3, false, None),
            cand(2, 2, false, None),
            cand(3, 1, true, Some(date(2026, 12, 5))),
            cand(4, 2, false, Some(date(2026, 12, 4))),
            cand(5, 1, false, None),
        ];
        assert_eq!(seance(&c), vec![4, 3, 2, 1, 5]);
    }

    #[test]
    fn deja_reussie_sans_revision_exclue() {
        let c = vec![cand(1, 2, true, None), cand(2, 2, false, None)];
        assert_eq!(seance(&c), vec![2]);
    }

    #[test]
    fn question_ratee_revient_demain_pas_aujourdhui() {
        let c = vec![cand(1, 2, false, Some(date(2026, 12, 6)))];
        assert!(seance(&c).is_empty());
        assert_eq!(composer_seance(&c, 2, date(2026, 12, 6)), vec![1]);
    }

    #[test]
    fn seance_limitee_a_5_questions() {
        let c: Vec<Candidate> = (1..=8).map(|id| cand(id, 2, false, None)).collect();
        assert_eq!(seance(&c), vec![1, 2, 3, 4, 5]);
    }

    #[test]
    fn ordre_d_entree_sans_effet() {
        let mut c = vec![
            cand(7, 1, false, None),
            cand(3, 3, false, None),
            cand(5, 2, false, Some(date(2026, 12, 1))),
            cand(1, 2, false, None),
            cand(9, 2, false, None),
            cand(2, 1, false, None),
        ];
        let attendu = seance(&c);
        c.reverse();
        assert_eq!(seance(&c), attendu);
        c.swap(0, 3);
        assert_eq!(seance(&c), attendu);
    }

    #[test]
    fn lundi_donne_seulement_lundi() {
        assert_eq!(
            jours_rattrapables(date(2026, 11, 30)),
            vec![date(2026, 11, 30)]
        );
    }

    #[test]
    fn dimanche_donne_7_jours() {
        let jours = jours_rattrapables(date(2026, 12, 6));
        assert_eq!(jours.len(), 7);
        assert_eq!(jours[0], date(2026, 11, 30));
        assert_eq!(jours[6], date(2026, 12, 6));
    }

    #[test]
    fn semaine_a_cheval_sur_deux_mois() {
        let attendu = vec![date(2024, 9, 30), date(2024, 10, 1), date(2024, 10, 2)];
        assert_eq!(jours_rattrapables(date(2024, 10, 2)), attendu);
    }

    #[test]
    fn semaine_a_cheval_sur_deux_annees() {
        let jours = jours_rattrapables(date(2025, 1, 2));
        assert_eq!(jours.first(), Some(&date(2024, 12, 30)));
        assert_eq!(jours.len(), 4);
    }

    #[test]
    fn points_podium_2_seances_3_erreurs() {
        assert_eq!(points_podium(2, 3), 35);
    }
}
