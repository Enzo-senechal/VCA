//! Appels à l'API. PROVISOIRE : fausses données, pour que personne n'attende.
//! La partie 4 remplace les corps par de vrais appels sans changer les signatures.
#![allow(dead_code, unused_variables)]
use chrono::NaiveDate;
use shared::*;

#[derive(Debug, Clone)]
pub struct ErreurClient(pub String);

type Res<T> = Result<T, ErreurClient>;

fn jour() -> NaiveDate {
    NaiveDate::from_ymd_opt(2026, 12, 7).unwrap_or_default()
}

fn compte() -> Utilisateur {
    Utilisateur {
        id: 2,
        pseudo: "Élève démo".into(),
        role: Role::Eleve,
        equipe: Some(Equipe::A),
        visible_podium: false,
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

fn question() -> Question {
    Question {
        id: 1,
        notion_id: 1,
        enonce: "Quel gaz la plante absorbe-t-elle pour la photosynthèse ?".into(),
        choix: vec!["Le dioxyde de carbone".into(), "L'azote".into()],
        bonne_reponse: 0,
        explication: "La photosynthèse utilise le dioxyde de carbone.".into(),
        difficulte: 1,
        statut: StatutQuestion::Brouillon,
    }
}

pub async fn comptes() -> Res<Vec<Utilisateur>> {
    Ok(vec![compte()])
}

pub async fn moi() -> Res<MonEtat> {
    Ok(MonEtat {
        moi: compte(),
        aujourdhui: jour(),
        gagnees_semaine: 40,
        solde: 40,
    })
}

pub async fn definir_podium(visible: bool) -> Res<()> {
    Ok(())
}

pub async fn jours() -> Res<Vec<JourDisponible>> {
    Ok(vec![JourDisponible {
        jour: jour(),
        terminee: false,
    }])
}

pub async fn seance(jour: NaiveDate) -> Res<Seance> {
    let q = question();
    Ok(Seance {
        jour,
        notion: notion(),
        questions: vec![QuestionEleve {
            id: q.id,
            enonce: q.enonce,
            choix: q.choix,
        }],
    })
}

pub async fn repondre(jour: NaiveDate, reponse: ReponseRequete) -> Res<ReponseResultat> {
    let correcte = reponse.choix == 0;
    Ok(ReponseResultat {
        correcte,
        bonne_reponse: 0,
        explication: question().explication,
        munitions_gagnees: if correcte { 10 } else { 0 },
        total_semaine: 50,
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
            libelle: compte().pseudo,
            reponses: 5,
            reussites: 3,
        }],
        bloquantes: vec![1],
    })
}

pub async fn importer(cours: ImportCours) -> Res<CoursImporte> {
    Ok(CoursImporte {
        cours_id: 1,
        notions: vec![notion()],
        questions: vec![question()],
    })
}

pub async fn questions(cours_id: Id) -> Res<Vec<Question>> {
    Ok(vec![question()])
}

pub async fn modifier_question(question: Question) -> Res<Question> {
    Ok(question)
}

pub async fn depenser(depense: Depense) -> Res<Solde> {
    Ok(Solde {
        solde: 40u32.saturating_sub(depense.munitions),
    })
}

pub async fn jour_suivant() -> Res<()> {
    Ok(())
}
