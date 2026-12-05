//! Règles pures d'édition d'une question : modification détectée et vérification avant envoi.
use shared::Question;

/// Vrai si le contenu édité diffère de l'original (statut et identifiants ignorés).
pub fn est_modifiee(origine: &Question, courante: &Question) -> bool {
    origine.enonce != courante.enonce
        || origine.choix != courante.choix
        || origine.bonne_reponse != courante.bonne_reponse
        || origine.explication != courante.explication
        || origine.difficulte != courante.difficulte
}

/// Vérifie qu'une question est complète ; renvoie un message clair sinon.
pub fn verifier_question(q: &Question) -> Result<(), String> {
    if q.enonce.trim().is_empty() {
        return Err("L'énoncé est vide.".into());
    }
    if q.choix.len() < 2 {
        return Err("Il faut au moins deux choix.".into());
    }
    if q.choix.iter().any(|c| c.trim().is_empty()) {
        return Err("Chaque choix doit être rempli.".into());
    }
    if usize::from(q.bonne_reponse) >= q.choix.len() {
        return Err("La bonne réponse doit être l'un des choix.".into());
    }
    if q.explication.trim().is_empty() {
        return Err("L'explication est vide.".into());
    }
    if !(1..=3).contains(&q.difficulte) {
        return Err("La difficulté doit être comprise entre 1 et 3.".into());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use shared::StatutQuestion;

    fn question() -> Question {
        Question {
            id: 1,
            notion_id: 2,
            enonce: "Combien font 2 + 2 ?".into(),
            choix: vec!["3".into(), "4".into()],
            bonne_reponse: 1,
            explication: "Addition.".into(),
            difficulte: 2,
            statut: StatutQuestion::Brouillon,
        }
    }

    #[test]
    fn question_valide() {
        assert_eq!(verifier_question(&question()), Ok(()));
    }

    #[test]
    fn enonce_vide() {
        let q = Question {
            enonce: "  ".into(),
            ..question()
        };
        assert_eq!(verifier_question(&q), Err("L'énoncé est vide.".into()));
    }

    #[test]
    fn un_seul_choix() {
        let q = Question {
            choix: vec!["a".into()],
            bonne_reponse: 0,
            ..question()
        };
        assert!(verifier_question(&q).is_err());
    }

    #[test]
    fn choix_vide() {
        let q = Question {
            choix: vec!["a".into(), " ".into()],
            ..question()
        };
        assert_eq!(
            verifier_question(&q),
            Err("Chaque choix doit être rempli.".into())
        );
    }

    #[test]
    fn bonne_reponse_hors_choix() {
        let q = Question {
            bonne_reponse: 2,
            ..question()
        };
        assert!(verifier_question(&q).is_err());
    }

    #[test]
    fn explication_vide() {
        let q = Question {
            explication: "".into(),
            ..question()
        };
        assert_eq!(verifier_question(&q), Err("L'explication est vide.".into()));
    }

    #[test]
    fn difficulte_hors_bornes() {
        for d in [0, 4] {
            let q = Question {
                difficulte: d,
                ..question()
            };
            assert!(verifier_question(&q).is_err());
        }
    }

    #[test]
    fn identique_non_modifiee() {
        assert!(!est_modifiee(&question(), &question()));
    }

    #[test]
    fn chaque_champ_modifie() {
        let o = question();
        assert!(est_modifiee(
            &o,
            &Question {
                enonce: "x".into(),
                ..question()
            }
        ));
        assert!(est_modifiee(
            &o,
            &Question {
                choix: vec!["3".into(), "5".into()],
                ..question()
            }
        ));
        assert!(est_modifiee(
            &o,
            &Question {
                bonne_reponse: 0,
                ..question()
            }
        ));
        assert!(est_modifiee(
            &o,
            &Question {
                explication: "x".into(),
                ..question()
            }
        ));
        assert!(est_modifiee(
            &o,
            &Question {
                difficulte: 3,
                ..question()
            }
        ));
    }

    #[test]
    fn statut_ignore() {
        let c = Question {
            statut: StatutQuestion::Validee,
            ..question()
        };
        assert!(!est_modifiee(&question(), &c));
    }
}
