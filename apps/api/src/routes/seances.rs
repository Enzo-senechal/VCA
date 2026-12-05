//! Séances du jour et des jours rattrapables (partie 2).
use crate::commun::{Compte, Erreur};
use crate::etat::AppState;
use crate::horloge::{aujourdhui, debut_semaine, jour_valide};
use axum::extract::{Path, State};
use axum::routing::get;
use axum::{Json, Router};
use chrono::{Duration, NaiveDate};
use moteur::{Candidate, EtatQuestion, composer_seance};
use shared::{Id, JourDisponible, Notion, QuestionEleve, Seance};

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/api/seances", get(lister))
        .route("/api/seances/{jour}", get(seance))
}

/// Liste les jours du lundi à aujourd'hui, avec leur état d'achèvement.
async fn lister(
    State(etat): State<AppState>,
    Compte(moi): Compte,
) -> Result<Json<Vec<JourDisponible>>, Erreur> {
    let fin = aujourdhui(&etat);
    let faites: Vec<(String,)> = sqlx::query_as(
        "SELECT jour FROM seances WHERE utilisateur_id = ? AND terminee_le IS NOT NULL",
    )
    .bind(moi.id)
    .fetch_all(&etat.db)
    .await?;
    let jours = (0..7)
        .map(|i| debut_semaine(fin) + Duration::days(i))
        .filter(|j| *j <= fin)
        .map(|jour| JourDisponible {
            jour,
            terminee: faites.iter().any(|(f,)| *f == jour.to_string()),
        })
        .collect();
    Ok(Json(jours))
}

/// Renvoie la séance du jour demandé, la créant au premier appel.
async fn seance(
    State(etat): State<AppState>,
    Compte(moi): Compte,
    Path(texte): Path<String>,
) -> Result<Json<Seance>, Erreur> {
    let jour: NaiveDate = texte.parse().map_err(|_| Erreur::Invalide)?;
    if !jour_valide(jour, aujourdhui(&etat)) {
        return Err(Erreur::Invalide);
    }
    let (notion_id, ids) = match stockee(&etat, moi.id, jour).await? {
        Some(s) => s,
        None => creer(&etat, moi.id, jour).await?,
    };
    Ok(Json(charger(&etat, jour, notion_id, &ids).await?))
}

/// Composition déjà enregistrée pour (compte, jour).
async fn stockee(
    etat: &AppState,
    id: Id,
    jour: NaiveDate,
) -> Result<Option<(Id, Vec<Id>)>, Erreur> {
    let ligne: Option<(Id, String)> = sqlx::query_as(
        "SELECT notion_id, questions_json FROM seances WHERE utilisateur_id = ? AND jour = ?",
    )
    .bind(id)
    .bind(jour.to_string())
    .fetch_optional(&etat.db)
    .await?;
    ligne
        .map(|(n, j)| Ok((n, serde_json::from_str(&j).map_err(|_| Erreur::Interne)?)))
        .transpose()
}

/// Notion suivante (par `ordre`) ayant une question validée, après la précédente, en boucle.
async fn notion_du_jour(etat: &AppState, id: Id, jour: NaiveDate) -> Result<Id, Erreur> {
    let (suivante,): (Option<Id>,) = sqlx::query_as(
        "SELECT COALESCE( \
           (SELECT n.id FROM notions n WHERE EXISTS (SELECT 1 FROM questions q \
              WHERE q.notion_id = n.id AND q.statut = 'validee') AND n.ordre > COALESCE((SELECT p.ordre FROM seances s \
              JOIN notions p ON p.id = s.notion_id WHERE s.utilisateur_id = ?1 AND s.jour < ?2 \
              ORDER BY s.jour DESC LIMIT 1), -1) ORDER BY n.ordre LIMIT 1), \
           (SELECT n.id FROM notions n WHERE EXISTS (SELECT 1 FROM questions q \
              WHERE q.notion_id = n.id AND q.statut = 'validee') ORDER BY n.ordre LIMIT 1))",
    )
    .bind(id)
    .bind(jour.to_string())
    .fetch_one(&etat.db)
    .await?;
    suivante.ok_or(Erreur::Absent)
}

/// Questions validées de la notion, ratées d'abord puis jamais réussies.
async fn candidates(etat: &AppState, id: Id, notion: Id) -> Result<Vec<Candidate>, Erreur> {
    let lignes: Vec<(Id, i64, Option<bool>, Option<bool>)> = sqlx::query_as(
        "SELECT q.id, q.difficulte, e.deja_reussie, e.ratee FROM questions q \
         LEFT JOIN etats_questions e ON e.question_id = q.id AND e.utilisateur_id = ? \
         WHERE q.notion_id = ? AND q.statut = 'validee' \
         ORDER BY COALESCE(e.ratee, 0) DESC, COALESCE(e.deja_reussie, 0), q.id",
    )
    .bind(id)
    .bind(notion)
    .fetch_all(&etat.db)
    .await?;
    Ok(lignes
        .into_iter()
        .map(|(question_id, d, reussie, ratee)| Candidate {
            question_id,
            difficulte: u8::try_from(d).unwrap_or(1),
            etat: EtatQuestion {
                deja_reussie: reussie.unwrap_or(false),
                ratee: ratee.unwrap_or(false),
                a_revoir_le: None,
            },
        })
        .collect())
}

/// Niveau courant du compte pour la notion (1 par défaut).
async fn niveau(etat: &AppState, id: Id, notion: Id) -> Result<u8, Erreur> {
    let ligne: Option<(i64,)> = sqlx::query_as(
        "SELECT niveau FROM progres_notions WHERE utilisateur_id = ? AND notion_id = ?",
    )
    .bind(id)
    .bind(notion)
    .fetch_optional(&etat.db)
    .await?;
    Ok(ligne.map_or(1, |(n,)| u8::try_from(n).unwrap_or(1)))
}

/// Compose et enregistre la séance en une transaction ; relit la version stockée.
async fn creer(etat: &AppState, id: Id, jour: NaiveDate) -> Result<(Id, Vec<Id>), Erreur> {
    let notion = notion_du_jour(etat, id, jour).await?;
    let cands = candidates(etat, id, notion).await?;
    let ids = composer_seance(&cands, niveau(etat, id, notion).await?, jour);
    let json = serde_json::to_string(&ids).map_err(|_| Erreur::Interne)?;
    let mut tx = etat.db.begin().await?;
    sqlx::query(
        "INSERT OR IGNORE INTO seances (utilisateur_id, jour, notion_id, questions_json) \
         VALUES (?, ?, ?, ?)",
    )
    .bind(id)
    .bind(jour.to_string())
    .bind(notion)
    .bind(json)
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;
    stockee(etat, id, jour).await?.ok_or(Erreur::Interne)
}

/// Construit la séance à envoyer : jamais la bonne réponse ni l'explication.
async fn charger(
    etat: &AppState,
    jour: NaiveDate,
    notion_id: Id,
    ids: &[Id],
) -> Result<Seance, Erreur> {
    let (id, cours_id, titre, resume, ordre): (Id, Id, String, String, u32) =
        sqlx::query_as("SELECT id, cours_id, titre, resume, ordre FROM notions WHERE id = ?")
            .bind(notion_id)
            .fetch_one(&etat.db)
            .await?;
    let mut questions = Vec::new();
    for qid in ids {
        let ligne: Option<(Id, String, String)> =
            sqlx::query_as("SELECT id, enonce, choix_json FROM questions WHERE id = ?")
                .bind(qid)
                .fetch_optional(&etat.db)
                .await?;
        if let Some((id, enonce, choix)) = ligne {
            let choix = serde_json::from_str(&choix).map_err(|_| Erreur::Interne)?;
            questions.push(QuestionEleve { id, enonce, choix });
        }
    }
    let notion = Notion {
        id,
        cours_id,
        titre,
        resume,
        ordre,
    };
    Ok(Seance {
        jour,
        notion,
        questions,
    })
}

#[cfg(test)]
mod tests {
    use crate::horloge::{aujourdhui, debut_semaine};
    use crate::test_util::{app_test, requete};
    use axum::http::StatusCode;
    use chrono::Duration;

    async fn get_jour(jour: &str) -> (StatusCode, serde_json::Value) {
        let (app, _db) = app_test().await;
        requete(app, "GET", &format!("/api/seances/{jour}"), Some(2), None).await
    }

    fn aujourd_hui_test() -> chrono::NaiveDate {
        let etat = crate::etat::AppState {
            db: sqlx::SqlitePool::connect_lazy("sqlite::memory:").unwrap(),
            source_ia: ia::Source::Fictive,
            demo: true,
            decalage_jours: Default::default(),
        };
        aujourdhui(&etat)
    }

    #[tokio::test]
    async fn deux_appels_donnent_les_memes_questions() {
        let (app, _db) = app_test().await;
        let uri = format!("/api/seances/{}", aujourd_hui_test());
        let (s1, a) = requete(app.clone(), "GET", &uri, Some(2), None).await;
        let (_, b) = requete(app, "GET", &uri, Some(2), None).await;
        assert_eq!(s1, StatusCode::OK);
        assert!(!a["questions"].as_array().unwrap().is_empty());
        assert_eq!(a["questions"], b["questions"]);
    }

    #[tokio::test]
    async fn une_notion_sans_question_validee_est_sautee() {
        let (app, db) = app_test().await;
        sqlx::query(
            "UPDATE questions SET statut = 'brouillon' WHERE notion_id = \
             (SELECT id FROM notions ORDER BY ordre LIMIT 1)",
        )
        .execute(&db)
        .await
        .unwrap();
        let uri = format!("/api/seances/{}", aujourd_hui_test());
        let (statut, json) = requete(app, "GET", &uri, Some(2), None).await;
        assert_eq!(statut, StatusCode::OK);
        assert!(!json["questions"].as_array().unwrap().is_empty());
    }

    #[tokio::test]
    async fn la_seance_ne_contient_pas_la_reponse() {
        let (statut, json) = get_jour(&aujourd_hui_test().to_string()).await;
        assert_eq!(statut, StatusCode::OK);
        let texte = json.to_string();
        assert!(!texte.contains("bonne_reponse") && !texte.contains("explication"));
    }

    #[tokio::test]
    async fn jours_invalides_donnent_400() {
        let auj = aujourd_hui_test();
        let futur = (auj + Duration::days(1)).to_string();
        let passe = (debut_semaine(auj) - Duration::days(1)).to_string();
        for jour in [futur, passe, "pas-une-date".to_string()] {
            assert_eq!(get_jour(&jour).await.0, StatusCode::BAD_REQUEST, "{jour}");
        }
    }

    #[tokio::test]
    async fn la_liste_contient_aujourdhui() {
        let (app, _db) = app_test().await;
        let (statut, json) = requete(app, "GET", "/api/seances", Some(2), None).await;
        assert_eq!(statut, StatusCode::OK);
        let jours = json.as_array().unwrap();
        let dernier = jours.last().unwrap();
        assert_eq!(dernier["jour"], aujourd_hui_test().to_string());
        assert_eq!(dernier["terminee"], false);
    }
}
