//! Réponse à une question de séance (partie 2).
use crate::commun::{Compte, Erreur};
use crate::etat::AppState;
use crate::horloge::{aujourdhui, debut_semaine, jour_valide};
use axum::extract::{Path, State};
use axum::routing::post;
use axum::{Json, Router};
use chrono::NaiveDate;
use moteur::{EtatQuestion, PLAFOND_SEMAINE, ProgresNotion, appliquer_reponse};
use shared::{Id, ReponseRequete, ReponseResultat};
use sqlx::{Sqlite, Transaction};

type Tx<'a> = Transaction<'a, Sqlite>;

/// Question telle que stockée, avec sa solution.
struct Fiche {
    notion_id: Id,
    nb_choix: usize,
    bonne: u8,
    explication: String,
}

pub fn routes() -> Router<AppState> {
    Router::new().route("/api/seances/{jour}/reponses", post(repondre))
}

/// Valide la requête puis enregistre la réponse en une transaction.
async fn repondre(
    State(etat): State<AppState>,
    Compte(moi): Compte,
    Path(texte): Path<String>,
    Json(req): Json<ReponseRequete>,
) -> Result<Json<ReponseResultat>, Erreur> {
    let jour: NaiveDate = texte.parse().map_err(|_| Erreur::Invalide)?;
    let auj = aujourdhui(&etat);
    if !jour_valide(jour, auj) {
        return Err(Erreur::Invalide);
    }
    let fiche = fiche_de_seance(&etat, moi.id, jour, req.question_id).await?;
    if usize::from(req.choix) >= fiche.nb_choix {
        return Err(Erreur::Invalide);
    }
    let mut tx = etat.db.begin().await?;
    let res = enregistrer(&mut tx, moi.id, jour, auj, &req, &fiche).await?;
    tx.commit().await?;
    Ok(Json(res))
}

/// Fiche de la question si elle appartient à la séance stockée du compte.
async fn fiche_de_seance(
    etat: &AppState,
    id: Id,
    jour: NaiveDate,
    question: Id,
) -> Result<Fiche, Erreur> {
    let ligne: Option<(String,)> =
        sqlx::query_as("SELECT questions_json FROM seances WHERE utilisateur_id = ? AND jour = ?")
            .bind(id)
            .bind(jour.to_string())
            .fetch_optional(&etat.db)
            .await?;
    let ids: Vec<Id> =
        serde_json::from_str(&ligne.ok_or(Erreur::Absent)?.0).map_err(|_| Erreur::Interne)?;
    if !ids.contains(&question) {
        return Err(Erreur::Invalide);
    }
    let (notion_id, choix, bonne, explication): (Id, String, i64, String) = sqlx::query_as(
        "SELECT notion_id, choix_json, bonne_reponse, explication FROM questions WHERE id = ?",
    )
    .bind(question)
    .fetch_one(&etat.db)
    .await?;
    let choix: Vec<String> = serde_json::from_str(&choix).map_err(|_| Erreur::Interne)?;
    let bonne = u8::try_from(bonne).map_err(|_| Erreur::Interne)?;
    Ok(Fiche {
        notion_id,
        nb_choix: choix.len(),
        bonne,
        explication,
    })
}

/// Refuse (409) une seconde réponse à la même question pour ce jour.
async fn verifier_inedite(
    tx: &mut Tx<'_>,
    id: Id,
    jour: NaiveDate,
    question: Id,
) -> Result<(), Erreur> {
    let deja: Option<(i64,)> = sqlx::query_as(
        "SELECT 1 FROM reponses WHERE utilisateur_id = ? AND question_id = ? AND jour_seance = ?",
    )
    .bind(id)
    .bind(question)
    .bind(jour.to_string())
    .fetch_optional(&mut **tx)
    .await?;
    if deja.is_some() {
        return Err(Erreur::Conflit);
    }
    Ok(())
}

/// Calcule l'effet de la réponse via le moteur et l'écrit.
async fn enregistrer(
    tx: &mut Tx<'_>,
    id: Id,
    jour: NaiveDate,
    auj: NaiveDate,
    req: &ReponseRequete,
    fiche: &Fiche,
) -> Result<ReponseResultat, Erreur> {
    verifier_inedite(tx, id, jour, req.question_id).await?;
    let correcte = req.choix == fiche.bonne;
    let avant = etat_question(tx, id, req.question_id).await?;
    let semaine = gagnees_semaine(tx, id, auj).await?;
    let progres = progres(tx, id, fiche.notion_id).await?;
    let effet = appliquer_reponse(progres, avant, correcte, semaine, jour);
    let gain = effet.munitions.min(PLAFOND_SEMAINE.saturating_sub(semaine));
    let corrige = correcte && avant.ratee;
    sauver_reponse(tx, id, (jour, auj), req, (correcte, corrige)).await?;
    terminer_si_complete(tx, id, jour, auj).await?;
    sauver_progres(tx, id, fiche.notion_id, &effet.progres).await?;
    sauver_etat(tx, id, req.question_id, &effet.etat).await?;
    if gain > 0 {
        let motif = if avant.ratee {
            "rattrapage"
        } else {
            "reussite"
        };
        sauver_munitions(tx, id, auj, gain, motif).await?;
    }
    Ok(ReponseResultat {
        correcte,
        bonne_reponse: fiche.bonne,
        explication: fiche.explication.clone(),
        munitions_gagnees: gain,
        total_semaine: semaine + gain,
    })
}

/// État courant de la question pour le compte (vierge par défaut).
async fn etat_question(tx: &mut Tx<'_>, id: Id, question: Id) -> Result<EtatQuestion, Erreur> {
    let ligne: Option<(bool, bool, Option<String>)> = sqlx::query_as(
        "SELECT deja_reussie, ratee, a_revoir_le FROM etats_questions \
         WHERE utilisateur_id = ? AND question_id = ?",
    )
    .bind(id)
    .bind(question)
    .fetch_optional(&mut **tx)
    .await?;
    Ok(
        ligne.map_or_else(EtatQuestion::default, |(deja_reussie, ratee, revoir)| {
            EtatQuestion {
                deja_reussie,
                ratee,
                a_revoir_le: revoir.and_then(|d| d.parse().ok()),
            }
        }),
    )
}

/// Munitions gagnées depuis le lundi de la semaine de `auj`.
async fn gagnees_semaine(tx: &mut Tx<'_>, id: Id, auj: NaiveDate) -> Result<u32, Erreur> {
    let (total,): (i64,) = sqlx::query_as(
        "SELECT COALESCE(SUM(montant), 0) FROM munitions \
         WHERE utilisateur_id = ? AND motif != 'depense' AND jour >= ? AND jour <= ?",
    )
    .bind(id)
    .bind(debut_semaine(auj).to_string())
    .bind(auj.to_string())
    .fetch_one(&mut **tx)
    .await?;
    Ok(u32::try_from(total).unwrap_or(0))
}

/// Progrès du compte sur la notion (niveau 1 par défaut).
async fn progres(tx: &mut Tx<'_>, id: Id, notion: Id) -> Result<ProgresNotion, Erreur> {
    let ligne: Option<(u8, u8, u8)> = sqlx::query_as(
        "SELECT niveau, reussites_suite, echecs_suite FROM progres_notions \
         WHERE utilisateur_id = ? AND notion_id = ?",
    )
    .bind(id)
    .bind(notion)
    .fetch_optional(&mut **tx)
    .await?;
    let (niveau, reussites_suite, echecs_suite) = ligne.unwrap_or((1, 0, 0));
    Ok(ProgresNotion {
        niveau,
        reussites_suite,
        echecs_suite,
    })
}

/// Insère la réponse ; une violation d'unicité devient un conflit (409).
async fn sauver_reponse(
    tx: &mut Tx<'_>,
    id: Id,
    (jour, auj): (NaiveDate, NaiveDate),
    req: &ReponseRequete,
    (correcte, corrige): (bool, bool),
) -> Result<(), Erreur> {
    sqlx::query(
        "INSERT INTO reponses (utilisateur_id, question_id, jour_seance, repondu_le, choix, \
         correcte, corrige_erreur) VALUES (?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(id)
    .bind(req.question_id)
    .bind(jour.to_string())
    .bind(auj.to_string())
    .bind(i64::from(req.choix))
    .bind(correcte)
    .bind(corrige)
    .execute(&mut **tx)
    .await?;
    Ok(())
}

/// Date la fin de la séance quand chacune de ses questions a une réponse.
async fn terminer_si_complete(
    tx: &mut Tx<'_>,
    id: Id,
    jour: NaiveDate,
    auj: NaiveDate,
) -> Result<(), Erreur> {
    sqlx::query(
        "UPDATE seances SET terminee_le = ?1 WHERE utilisateur_id = ?2 AND jour = ?3 \
         AND terminee_le IS NULL AND json_array_length(questions_json) <= \
         (SELECT COUNT(*) FROM reponses WHERE utilisateur_id = ?2 AND jour_seance = ?3)",
    )
    .bind(auj.to_string())
    .bind(id)
    .bind(jour.to_string())
    .execute(&mut **tx)
    .await?;
    Ok(())
}

/// Met à jour (ou crée) le progrès de la notion.
async fn sauver_progres(
    tx: &mut Tx<'_>,
    id: Id,
    notion: Id,
    p: &ProgresNotion,
) -> Result<(), Erreur> {
    sqlx::query(
        "INSERT INTO progres_notions (utilisateur_id, notion_id, niveau, reussites_suite, \
         echecs_suite) VALUES (?1, ?2, ?3, ?4, ?5) ON CONFLICT (utilisateur_id, notion_id) \
         DO UPDATE SET niveau = ?3, reussites_suite = ?4, echecs_suite = ?5",
    )
    .bind(id)
    .bind(notion)
    .bind(i64::from(p.niveau))
    .bind(i64::from(p.reussites_suite))
    .bind(i64::from(p.echecs_suite))
    .execute(&mut **tx)
    .await?;
    Ok(())
}

/// Met à jour (ou crée) l'état de la question pour le compte.
async fn sauver_etat(
    tx: &mut Tx<'_>,
    id: Id,
    question: Id,
    e: &EtatQuestion,
) -> Result<(), Erreur> {
    sqlx::query(
        "INSERT INTO etats_questions (utilisateur_id, question_id, deja_reussie, ratee, \
         a_revoir_le) VALUES (?1, ?2, ?3, ?4, ?5) ON CONFLICT (utilisateur_id, question_id) \
         DO UPDATE SET deja_reussie = ?3, ratee = ?4, a_revoir_le = ?5",
    )
    .bind(id)
    .bind(question)
    .bind(e.deja_reussie)
    .bind(e.ratee)
    .bind(e.a_revoir_le.map(|d| d.to_string()))
    .execute(&mut **tx)
    .await?;
    Ok(())
}

/// Ajoute une ligne de munitions (montant strictement positif).
async fn sauver_munitions(
    tx: &mut Tx<'_>,
    id: Id,
    jour: NaiveDate,
    montant: u32,
    motif: &str,
) -> Result<(), Erreur> {
    sqlx::query("INSERT INTO munitions (utilisateur_id, montant, jour, motif) VALUES (?, ?, ?, ?)")
        .bind(id)
        .bind(i64::from(montant))
        .bind(jour.to_string())
        .bind(motif)
        .execute(&mut **tx)
        .await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use crate::horloge::aujourdhui;
    use crate::test_util::{app_test, requete};
    use axum::Router;
    use axum::http::StatusCode;
    use serde_json::{Value, json};

    fn auj() -> String {
        let etat = crate::etat::AppState {
            db: sqlx::SqlitePool::connect_lazy("sqlite::memory:").unwrap(),
            source_ia: ia::Source::Fictive,
            demo: true,
            decalage_jours: Default::default(),
        };
        aujourdhui(&etat).to_string()
    }

    async fn questions(app: &Router) -> Vec<i64> {
        let uri = format!("/api/seances/{}", auj());
        let (_, s) = requete(app.clone(), "GET", &uri, Some(2), None).await;
        let qs = s["questions"].as_array().unwrap();
        qs.iter().map(|q| q["id"].as_i64().unwrap()).collect()
    }

    async fn repondre(app: &Router, jour: &str, q: i64, choix: u8) -> (StatusCode, Value) {
        let uri = format!("/api/seances/{jour}/reponses");
        let corps = json!({"question_id": q, "choix": choix});
        requete(app.clone(), "POST", &uri, Some(2), Some(corps)).await
    }

    /// Indice de la bonne réponse stockée pour la question.
    async fn bon_choix(db: &sqlx::SqlitePool, q: i64) -> u8 {
        let (b,): (i64,) = sqlx::query_as("SELECT bonne_reponse FROM questions WHERE id = ?")
            .bind(q)
            .fetch_one(db)
            .await
            .unwrap();
        b as u8
    }

    #[tokio::test]
    async fn bonne_reponse_donne_dix_munitions() {
        let (app, db) = app_test().await;
        let q = questions(&app).await[0];
        let (s, r) = repondre(&app, &auj(), q, bon_choix(&db, q).await).await;
        assert_eq!(
            (s, r["munitions_gagnees"].as_u64()),
            (StatusCode::OK, Some(10))
        );
        let (_, moi) = requete(app, "GET", "/api/moi", Some(2), None).await;
        assert_eq!(moi["solde"], 10);
    }

    #[tokio::test]
    async fn la_seance_est_terminee_apres_la_derniere_reponse() {
        let (app, _db) = app_test().await;
        let ids = questions(&app).await;
        for (rang, q) in ids.iter().enumerate() {
            let (_, jours) = requete(app.clone(), "GET", "/api/seances", Some(2), None).await;
            assert_eq!(
                jours.as_array().unwrap().last().unwrap()["terminee"],
                false,
                "avant la réponse {rang}"
            );
            repondre(&app, &auj(), *q, 0).await;
        }
        let (_, jours) = requete(app, "GET", "/api/seances", Some(2), None).await;
        assert_eq!(jours.as_array().unwrap().last().unwrap()["terminee"], true);
    }

    #[tokio::test]
    async fn deuxieme_reponse_donne_409() {
        let (app, _db) = app_test().await;
        let q = questions(&app).await[0];
        repondre(&app, &auj(), q, 0).await;
        assert_eq!(repondre(&app, &auj(), q, 0).await.0, StatusCode::CONFLICT);
    }

    #[tokio::test]
    async fn mauvaise_reponse_ne_rapporte_rien() {
        let (app, db) = app_test().await;
        let q = questions(&app).await[0];
        let faux = (bon_choix(&db, q).await + 1) % 2;
        let (s, r) = repondre(&app, &auj(), q, faux).await;
        assert_eq!(
            (s, r["munitions_gagnees"].as_u64()),
            (StatusCode::OK, Some(0))
        );
        let (n,): (i64,) = sqlx::query_as("SELECT COUNT(*) FROM munitions")
            .fetch_one(&db)
            .await
            .unwrap();
        assert_eq!(n, 0);
    }

    #[tokio::test]
    async fn question_hors_seance_ou_jour_futur_refuse() {
        let (app, _db) = app_test().await;
        let q = questions(&app).await[0];
        assert_eq!(
            repondre(&app, &auj(), 99999, 0).await.0,
            StatusCode::BAD_REQUEST
        );
        let futur = (chrono::NaiveDate::parse_from_str(&auj(), "%Y-%m-%d").unwrap()
            + chrono::Duration::days(1))
        .to_string();
        assert_eq!(
            repondre(&app, &futur, q, 0).await.0,
            StatusCode::BAD_REQUEST
        );
    }

    #[tokio::test]
    async fn echec_de_munitions_annule_la_reponse() {
        let (app, db) = app_test().await;
        let q = questions(&app).await[0];
        sqlx::query("DROP TABLE munitions")
            .execute(&db)
            .await
            .unwrap();
        let (s, _) = repondre(&app, &auj(), q, bon_choix(&db, q).await).await;
        assert_eq!(s, StatusCode::INTERNAL_SERVER_ERROR);
        let (n,): (i64,) = sqlx::query_as("SELECT COUNT(*) FROM reponses")
            .fetch_one(&db)
            .await
            .unwrap();
        assert_eq!(n, 0);
    }
}
