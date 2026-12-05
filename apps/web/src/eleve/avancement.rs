//! Réponses déjà données dans une séance, mémorisées pour reprendre après rechargement.
//! `Seance` ne les indique pas : elles sont gardées dans ce navigateur.
use chrono::{Datelike, NaiveDate};
use shared::{Id, QuestionEleve};

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Faite {
    pub question_id: Id,
    pub munitions: u32,
}

pub fn cle(compte: Id, jour: NaiveDate) -> String {
    format!("seance:{compte}:{jour}")
}

pub fn ecrire(faites: &[Faite]) -> String {
    let lignes: Vec<String> = faites
        .iter()
        .map(|f| format!("{}:{}", f.question_id, f.munitions))
        .collect();
    lignes.join(",")
}

/// Les entrées illisibles sont ignorées.
pub fn lire(texte: &str) -> Vec<Faite> {
    texte
        .split(',')
        .filter_map(|ligne| {
            let (id, munitions) = ligne.split_once(':')?;
            Some(Faite {
                question_id: id.parse().ok()?,
                munitions: munitions.parse().ok()?,
            })
        })
        .collect()
}

/// Position de la première question sans réponse.
pub fn suivante(questions: &[QuestionEleve], faites: &[Faite]) -> Option<usize> {
    questions
        .iter()
        .position(|q| faites.iter().all(|f| f.question_id != q.id))
}

/// Date lisible, par exemple « lundi 07/12 ».
pub fn nom_du_jour(jour: NaiveDate) -> String {
    const NOMS: [&str; 7] = [
        "lundi", "mardi", "mercredi", "jeudi", "vendredi", "samedi", "dimanche",
    ];
    let nom = NOMS[jour.weekday().num_days_from_monday() as usize];
    format!("{nom} {:02}/{:02}", jour.day(), jour.month())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn question(id: Id) -> QuestionEleve {
        QuestionEleve {
            id,
            enonce: String::new(),
            choix: Vec::new(),
        }
    }

    fn faite(question_id: Id) -> Faite {
        Faite {
            question_id,
            munitions: 10,
        }
    }

    #[test]
    fn relit_ce_qui_est_ecrit() {
        let faites = vec![faite(1), faite(4)];
        assert_eq!(lire(&ecrire(&faites)), faites);
    }

    #[test]
    fn ignore_le_texte_abime() {
        assert_eq!(lire(""), vec![]);
        assert_eq!(lire("x,3:a,2:10"), vec![faite(2)]);
    }

    #[test]
    fn reprend_a_la_premiere_question_sans_reponse() {
        let questions = [question(1), question(2)];
        assert_eq!(suivante(&questions, &[]), Some(0));
        assert_eq!(suivante(&questions, &[faite(1)]), Some(1));
        assert_eq!(suivante(&questions, &[faite(1), faite(2)]), None);
    }

    #[test]
    fn nomme_le_jour_en_francais() {
        let jour = NaiveDate::from_ymd_opt(2026, 12, 7).unwrap_or_default();
        assert_eq!(nom_du_jour(jour), "lundi 07/12");
    }
}
