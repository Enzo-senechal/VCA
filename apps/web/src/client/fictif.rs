//! Fausses données en mémoire : elles repartent à zéro au rechargement.
use super::{CONFLIT, ErreurClient, Res};
use chrono::{Days, NaiveDate};
use shared::*;
use std::cell::RefCell;

#[derive(Default)]
struct Etat {
    jours_passes: u64,
    repondues: Vec<(NaiveDate, Id)>,
    gagnees: u32,
    visible: bool,
}

thread_local! {
    static ETAT: RefCell<Etat> = RefCell::default();
}

/// Énoncé, deux choix (le premier est juste), explication.
const QUESTIONS: [(&str, &str, &str, &str); 5] = [
    (
        "Quel gaz la plante absorbe-t-elle ?",
        "Le dioxyde de carbone",
        "L'azote",
        "La photosynthèse utilise le dioxyde de carbone.",
    ),
    (
        "Quel gaz la plante rejette-t-elle à la lumière ?",
        "Le dioxygène",
        "L'hélium",
        "La photosynthèse libère du dioxygène.",
    ),
    (
        "D'où vient l'énergie de la photosynthèse ?",
        "De la lumière",
        "Du vent",
        "La lumière apporte l'énergie.",
    ),
    (
        "Dans quel organite a-t-elle lieu ?",
        "Le chloroplaste",
        "Le noyau",
        "Les chloroplastes contiennent la chlorophylle.",
    ),
    (
        "Par où l'eau entre-t-elle surtout ?",
        "Les racines",
        "Les fleurs",
        "Les racines puisent l'eau du sol.",
    ),
];

fn aujourdhui() -> NaiveDate {
    let depart = NaiveDate::from_ymd_opt(2026, 12, 7).unwrap_or_default();
    let passes = ETAT.with_borrow(|e| e.jours_passes);
    depart.checked_add_days(Days::new(passes)).unwrap_or(depart)
}

fn compte(id: Id, pseudo: &str, role: Role) -> Utilisateur {
    Utilisateur {
        id,
        pseudo: pseudo.into(),
        role,
        equipe: (role == Role::Eleve).then_some(Equipe::A),
        visible_podium: ETAT.with_borrow(|e| e.visible),
    }
}

fn notion() -> Notion {
    Notion {
        id: 1,
        cours_id: 1,
        titre: "La photosynthèse".into(),
        resume: "Les plantes fabriquent leur matière grâce à la lumière.".into(),
        ordre: 1,
    }
}

/// La bonne réponse change de place d'une question à l'autre.
fn bonne_reponse(id: Id) -> u8 {
    u8::from(id % 2 == 0)
}

fn choix(id: Id, juste: &str, faux: &str) -> Vec<String> {
    let mut choix = vec![juste.to_string(), faux.to_string()];
    if bonne_reponse(id) == 1 {
        choix.reverse();
    }
    choix
}

fn toutes() -> Vec<Question> {
    (1..)
        .zip(QUESTIONS)
        .map(|(id, (enonce, juste, faux, explication))| Question {
            id,
            notion_id: 1,
            enonce: enonce.into(),
            choix: choix(id, juste, faux),
            bonne_reponse: bonne_reponse(id),
            explication: explication.into(),
            difficulte: 1,
            statut: StatutQuestion::Brouillon,
        })
        .collect()
}

fn terminee(jour: NaiveDate) -> bool {
    ETAT.with_borrow(|e| e.repondues.iter().filter(|r| r.0 == jour).count() == QUESTIONS.len())
}

pub async fn comptes() -> Res<Vec<Utilisateur>> {
    Ok(vec![
        compte(1, "Prof démo", Role::Prof),
        compte(2, "Élève démo", Role::Eleve),
    ])
}

pub async fn moi() -> Res<MonEtat> {
    let gagnees = ETAT.with_borrow(|e| e.gagnees);
    Ok(MonEtat {
        moi: compte(2, "Élève démo", Role::Eleve),
        aujourdhui: aujourdhui(),
        gagnees_semaine: gagnees,
        solde: gagnees,
    })
}

pub async fn definir_podium(visible: bool) -> Res<()> {
    ETAT.with_borrow_mut(|e| e.visible = visible);
    Ok(())
}

pub async fn jours() -> Res<Vec<JourDisponible>> {
    let jour = aujourdhui();
    Ok(vec![JourDisponible {
        jour,
        terminee: terminee(jour),
    }])
}

pub async fn seance(jour: NaiveDate) -> Res<Seance> {
    let questions = toutes()
        .into_iter()
        .map(|q| QuestionEleve {
            id: q.id,
            enonce: q.enonce,
            choix: q.choix,
        })
        .collect();
    Ok(Seance {
        jour,
        notion: notion(),
        questions,
    })
}

pub async fn repondre(jour: NaiveDate, reponse: ReponseRequete) -> Res<ReponseResultat> {
    let question = toutes()
        .into_iter()
        .find(|q| q.id == reponse.question_id)
        .ok_or_else(|| ErreurClient("Question introuvable.".into()))?;
    let correcte = reponse.choix == question.bonne_reponse;
    let gain = if correcte { 10 } else { 0 };
    let total = ETAT.with_borrow_mut(|e| {
        if e.repondues.contains(&(jour, question.id)) {
            return Err(ErreurClient(CONFLIT.into()));
        }
        e.repondues.push((jour, question.id));
        e.gagnees += gain;
        Ok(e.gagnees)
    })?;
    Ok(ReponseResultat {
        correcte,
        bonne_reponse: question.bonne_reponse,
        explication: question.explication,
        munitions_gagnees: gain,
        total_semaine: total,
    })
}

pub async fn podium() -> Res<Podium> {
    Ok(Podium {
        top3: vec![LignePodium {
            rang: 1,
            pseudo: "Comète".into(),
            points: 45,
        }],
        mes_points: 20,
    })
}

pub async fn tableau() -> Res<TableauProf> {
    Ok(TableauProf {
        par_notion: vec![Taux {
            libelle: notion().titre,
            reponses: 12,
            reussites: 5,
        }],
        par_eleve: vec![Taux {
            libelle: "Élève démo".into(),
            reponses: 5,
            reussites: 3,
        }],
        bloquantes: vec![1],
    })
}

pub async fn importer(_cours: ImportCours) -> Res<CoursImporte> {
    Ok(CoursImporte {
        cours_id: 1,
        notions: vec![notion()],
        questions: toutes(),
    })
}

pub async fn questions(_cours_id: Id) -> Res<Vec<Question>> {
    Ok(toutes())
}

pub async fn modifier_question(question: Question) -> Res<Question> {
    Ok(question)
}

pub async fn depenser(depense: Depense) -> Res<Solde> {
    let gagnees = ETAT.with_borrow(|e| e.gagnees);
    Ok(Solde {
        solde: gagnees.saturating_sub(depense.munitions),
    })
}

pub async fn jour_suivant() -> Res<()> {
    ETAT.with_borrow_mut(|e| e.jours_passes += 1);
    Ok(())
}
