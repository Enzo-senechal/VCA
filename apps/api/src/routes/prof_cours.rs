//! Import et validation des questions (partie 3).
use crate::commun::{Erreur, Prof};
use crate::etat::AppState;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post, put};
use axum::{Json, Router};
use ia::{ErreurIa, NotionGeneree, Source};
use shared::{CoursImporte, Id, ImportCours, Notion, Question, StatutQuestion};
use sqlx::{Sqlite, Transaction};

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/api/prof/cours", post(importer))
        .route("/api/prof/cours/{id}/questions", get(lister_questions))
        .route("/api/prof/questions/{id}", put(modifier_question))
}

/// Erreur de route : statut simple ou statut avec message français.
enum ErreurCours {
    Simple(Erreur),
    Message(StatusCode, String),
}

impl From<Erreur> for ErreurCours {
    fn from(e: Erreur) -> Self {
        ErreurCours::Simple(e)
    }
}

impl From<sqlx::Error> for ErreurCours {
    fn from(e: sqlx::Error) -> Self {
        ErreurCours::Simple(e.into())
    }
}

impl From<ErreurIa> for ErreurCours {
    fn from(e: ErreurIa) -> Self {
        let (statut, texte) = match e {
            ErreurIa::CoursVide | ErreurIa::CoursTropLong(_) | ErreurIa::Invalide(_) => {
                (StatusCode::BAD_REQUEST, e.to_string())
            }
            ErreurIa::NonConfiguree => (
                StatusCode::SERVICE_UNAVAILABLE,
                "La génération par IA n'est pas disponible.".to_string(),
            ),
            ErreurIa::Reseau(_) => (
                StatusCode::BAD_GATEWAY,
                "Le service de génération est injoignable.".to_string(),
            ),
        };
        ErreurCours::Message(statut, texte)
    }
}

impl IntoResponse for ErreurCours {
    fn into_response(self) -> Response {
        match self {
            ErreurCours::Simple(e) => e.into_response(),
            ErreurCours::Message(s, m) => {
                (s, Json(serde_json::json!({ "erreur": m }))).into_response()
            }
        }
    }
}

/// Choisit la source : API si `LLM_API_KEY` est définie, sinon celle de l'état.
fn choisir_source(etat: &AppState) -> Source {
    match std::env::var("LLM_API_KEY") {
        Ok(cle) if !cle.trim().is_empty() => Source::Api {
            url: std::env::var("LLM_API_URL").unwrap_or_default(),
            cle,
            modele: std::env::var("LLM_MODEL").unwrap_or_default(),
        },
        _ => etat.source_ia.clone(),
    }
}

type LigneQuestion = (Id, Id, String, String, i64, String, i64, String);

/// Convertit une ligne SQL en question partagée.
fn question(
    (id, notion_id, enonce, choix, bonne, explication, diff, statut): LigneQuestion,
) -> Question {
    Question {
        id,
        notion_id,
        enonce,
        choix: serde_json::from_str(&choix).unwrap_or_default(),
        bonne_reponse: bonne as u8,
        explication,
        difficulte: diff as u8,
        statut: if statut == "validee" {
            StatutQuestion::Validee
        } else {
            StatutQuestion::Brouillon
        },
    }
}

/// Insère une notion et ses questions en brouillon ; renvoie leur version partagée.
async fn inserer_notion(
    tx: &mut Transaction<'_, Sqlite>,
    cours_id: Id,
    n: &NotionGeneree,
) -> Result<(Notion, Vec<Question>), ErreurCours> {
    let (ordre,): (i64,) = sqlx::query_as("SELECT COALESCE(MAX(ordre), 0) + 1 FROM notions")
        .fetch_one(&mut **tx)
        .await?;
    let (id,): (Id,) = sqlx::query_as(
        "INSERT INTO notions (cours_id, titre, resume, ordre) VALUES (?, ?, ?, ?) RETURNING id",
    )
    .bind(cours_id)
    .bind(&n.titre)
    .bind(&n.resume)
    .bind(ordre)
    .fetch_one(&mut **tx)
    .await?;
    let mut questions = Vec::new();
    for q in &n.questions {
        questions.push(inserer_question(tx, id, q).await?);
    }
    let notion = Notion {
        id,
        cours_id,
        titre: n.titre.clone(),
        resume: n.resume.clone(),
        ordre: ordre as u32,
    };
    Ok((notion, questions))
}

/// Insère une question générée en brouillon.
async fn inserer_question(
    tx: &mut Transaction<'_, Sqlite>,
    notion_id: Id,
    q: &ia::QuestionGeneree,
) -> Result<Question, ErreurCours> {
    let choix = serde_json::to_string(&q.choix).map_err(|_| Erreur::Interne)?;
    let (id,): (Id,) = sqlx::query_as(
        "INSERT INTO questions (notion_id, enonce, choix_json, bonne_reponse, explication, \
         difficulte, statut) VALUES (?, ?, ?, ?, ?, ?, 'brouillon') RETURNING id",
    )
    .bind(notion_id)
    .bind(&q.enonce)
    .bind(choix)
    .bind(i64::from(q.bonne_reponse))
    .bind(&q.explication)
    .bind(i64::from(q.difficulte))
    .fetch_one(&mut **tx)
    .await?;
    Ok(Question {
        id,
        notion_id,
        enonce: q.enonce.clone(),
        choix: q.choix.clone(),
        bonne_reponse: q.bonne_reponse,
        explication: q.explication.clone(),
        difficulte: q.difficulte,
        statut: StatutQuestion::Brouillon,
    })
}

/// Importe un cours : génère puis enregistre en une transaction.
async fn importer(
    State(etat): State<AppState>,
    Prof(_): Prof,
    Json(entree): Json<ImportCours>,
) -> Result<Json<CoursImporte>, ErreurCours> {
    let source = choisir_source(&etat);
    let generees = ia::generer(&source, &entree.titre, &entree.texte).await?;
    let mut tx = etat.db.begin().await?;
    let (cours_id,): (Id,) =
        sqlx::query_as("INSERT INTO cours (titre, texte) VALUES (?, ?) RETURNING id")
            .bind(&entree.titre)
            .bind(&entree.texte)
            .fetch_one(&mut *tx)
            .await?;
    let (mut notions, mut questions) = (Vec::new(), Vec::new());
    for n in &generees {
        let (notion, qs) = inserer_notion(&mut tx, cours_id, n).await?;
        notions.push(notion);
        questions.extend(qs);
    }
    tx.commit().await?;
    Ok(Json(CoursImporte {
        cours_id,
        notions,
        questions,
    }))
}

/// Liste toutes les questions d'un cours, tous statuts confondus.
async fn lister_questions(
    State(etat): State<AppState>,
    Prof(_): Prof,
    Path(id): Path<Id>,
) -> Result<Json<Vec<Question>>, ErreurCours> {
    let existe: Option<(Id,)> = sqlx::query_as("SELECT id FROM cours WHERE id = ?")
        .bind(id)
        .fetch_optional(&etat.db)
        .await?;
    existe.ok_or(Erreur::Absent)?;
    let lignes: Vec<LigneQuestion> = sqlx::query_as(
        "SELECT id, notion_id, enonce, choix_json, bonne_reponse, explication, difficulte, \
         statut FROM questions \
         WHERE notion_id IN (SELECT id FROM notions WHERE cours_id = ?) ORDER BY id",
    )
    .bind(id)
    .fetch_all(&etat.db)
    .await?;
    Ok(Json(lignes.into_iter().map(question).collect()))
}

/// Modifie une question (contenu et statut) après contrôle.
async fn modifier_question(
    State(etat): State<AppState>,
    Prof(_): Prof,
    Path(id): Path<Id>,
    Json(mut q): Json<Question>,
) -> Result<Json<Question>, ErreurCours> {
    let notion: Option<(Id,)> = sqlx::query_as("SELECT notion_id FROM questions WHERE id = ?")
        .bind(id)
        .fetch_optional(&etat.db)
        .await?;
    q.id = id;
    q.notion_id = notion.ok_or(Erreur::Absent)?.0;
    ia::controler_question_partagee(&q)?;
    let statut = match q.statut {
        StatutQuestion::Validee => "validee",
        StatutQuestion::Brouillon => "brouillon",
    };
    sqlx::query(
        "UPDATE questions SET enonce = ?, choix_json = ?, bonne_reponse = ?, explication = ?, \
         difficulte = ?, statut = ? WHERE id = ?",
    )
    .bind(&q.enonce)
    .bind(serde_json::to_string(&q.choix).map_err(|_| Erreur::Interne)?)
    .bind(i64::from(q.bonne_reponse))
    .bind(&q.explication)
    .bind(i64::from(q.difficulte))
    .bind(statut)
    .bind(id)
    .execute(&etat.db)
    .await?;
    Ok(Json(q))
}

#[cfg(test)]
mod tests {
    use crate::test_util::{app_test, requete};
    use axum::http::StatusCode;
    use serde_json::{Value, json};

    /// Importe un cours en tant que prof 1 et renvoie la réponse.
    async fn importer(app: axum::Router) -> Value {
        let corps = json!({"titre": "Cours", "texte": "contenu"});
        let (s, j) = requete(app, "POST", "/api/prof/cours", Some(1), Some(corps)).await;
        assert_eq!(s, StatusCode::OK);
        j
    }

    #[tokio::test]
    async fn eleve_interdit_partout() {
        let (app, _db) = app_test().await;
        let q = json!({"id":1,"notion_id":1,"enonce":"a","choix":["a","b"],"bonne_reponse":0,
            "explication":"e","difficulte":1,"statut":"validee"});
        let cas = [
            (
                "POST",
                "/api/prof/cours",
                Some(json!({"titre":"t","texte":"x"})),
            ),
            ("GET", "/api/prof/cours/1/questions", None),
            ("PUT", "/api/prof/questions/1", Some(q)),
        ];
        for (m, uri, corps) in cas {
            let (s, _) = requete(app.clone(), m, uri, Some(2), corps).await;
            assert_eq!(s, StatusCode::FORBIDDEN, "{uri}");
        }
    }

    #[tokio::test]
    async fn import_cree_des_brouillons() {
        let (app, _db) = app_test().await;
        let j = importer(app.clone()).await;
        let qs = j["questions"].as_array().unwrap();
        assert!(!qs.is_empty());
        assert!(qs.iter().all(|q| q["statut"] == "Brouillon"));
        let uri = format!("/api/prof/cours/{}/questions", j["cours_id"]);
        let (s, liste) = requete(app, "GET", &uri, Some(1), None).await;
        assert_eq!(s, StatusCode::OK);
        assert_eq!(liste.as_array().unwrap().len(), qs.len());
    }

    #[tokio::test]
    async fn texte_vide_ou_trop_long_donne_400() {
        let (app, _db) = app_test().await;
        for texte in ["  ".to_string(), "a".repeat(ia::TAILLE_MAX_COURS + 1)] {
            let corps = json!({"titre": "T", "texte": texte});
            let (s, j) =
                requete(app.clone(), "POST", "/api/prof/cours", Some(1), Some(corps)).await;
            assert_eq!(s, StatusCode::BAD_REQUEST);
            assert!(j["erreur"].as_str().unwrap().contains("cours"));
        }
    }

    #[tokio::test]
    async fn cours_absent_donne_404() {
        let (app, _db) = app_test().await;
        let (s, _) = requete(app, "GET", "/api/prof/cours/9999/questions", Some(1), None).await;
        assert_eq!(s, StatusCode::NOT_FOUND);
    }

    #[tokio::test]
    async fn modification_invalide_donne_400_et_valide_passe() {
        let (app, _db) = app_test().await;
        let j = importer(app.clone()).await;
        let base = j["questions"][0].clone();
        let id = base["id"].as_i64().unwrap();
        let uri = format!("/api/prof/questions/{id}");
        let mauvais = [
            ("choix", json!(["a"])),
            ("choix", json!(["a", "A"])),
            ("bonne_reponse", json!(9)),
            ("difficulte", json!(4)),
        ];
        for (champ, valeur) in mauvais {
            let mut q = base.clone();
            q[champ] = valeur;
            let (s, _) = requete(app.clone(), "PUT", &uri, Some(1), Some(q)).await;
            assert_eq!(s, StatusCode::BAD_REQUEST, "{champ}");
        }
        let mut q = base.clone();
        q["statut"] = json!("Validee");
        q["id"] = json!(999_999);
        let (s, rep) = requete(app.clone(), "PUT", &uri, Some(1), Some(q.clone())).await;
        assert_eq!(s, StatusCode::OK);
        assert_eq!(
            (rep["statut"].clone(), rep["id"].as_i64()),
            (json!("Validee"), Some(id))
        );
        let (s, _) = requete(app, "PUT", "/api/prof/questions/999999", Some(1), Some(q)).await;
        assert_eq!(s, StatusCode::NOT_FOUND);
    }

    #[tokio::test]
    async fn un_brouillon_n_apparait_pas_en_seance() {
        let (app, _db) = app_test().await;
        let j = importer(app.clone()).await;
        let ids: Vec<i64> = j["questions"]
            .as_array()
            .unwrap()
            .iter()
            .map(|q| q["id"].as_i64().unwrap())
            .collect();
        let jour = chrono::Local::now().date_naive();
        let uri = format!("/api/seances/{jour}");
        let (s, sc) = requete(app, "GET", &uri, Some(2), None).await;
        assert_eq!(s, StatusCode::OK);
        let vus = sc["questions"].as_array().unwrap();
        assert!(
            vus.iter()
                .all(|q| !ids.contains(&q["id"].as_i64().unwrap()))
        );
    }
}
