//! Vrais appels, avec l'en-tête du compte de démo.
use super::{CONFLIT, ErreurClient, Res};
use crate::stockage;
use chrono::NaiveDate;
use gloo_net::http::{Request, RequestBuilder, Response};
use serde::Serialize;
use serde::de::DeserializeOwned;
use shared::*;

fn reseau(_: gloo_net::Error) -> ErreurClient {
    ErreurClient("Connexion au serveur impossible.".into())
}

fn message(statut: u16) -> ErreurClient {
    let texte = match statut {
        400 => "Demande refusée par le serveur.",
        403 => "Ce compte n'a pas accès à cette page.",
        404 => "Introuvable sur le serveur.",
        409 => CONFLIT,
        _ => "Le serveur a rencontré un problème.",
    };
    ErreurClient(texte.into())
}

fn avec_compte(requete: RequestBuilder) -> RequestBuilder {
    match stockage::compte() {
        Some(id) => requete.header("X-Utilisateur-Id", &id.to_string()),
        None => requete,
    }
}

fn verifier(reponse: Response) -> Res<Response> {
    if reponse.ok() {
        Ok(reponse)
    } else {
        Err(message(reponse.status()))
    }
}

async fn lire<T: DeserializeOwned>(reponse: Response) -> Res<T> {
    verifier(reponse)?.json().await.map_err(reseau)
}

async fn obtenir<T: DeserializeOwned>(url: &str) -> Res<T> {
    let reponse = avec_compte(Request::get(url)).send().await;
    lire(reponse.map_err(reseau)?).await
}

async fn envoyer(requete: RequestBuilder, corps: &impl Serialize) -> Res<Response> {
    let requete = avec_compte(requete).json(corps).map_err(reseau)?;
    requete.send().await.map_err(reseau)
}

pub async fn comptes() -> Res<Vec<Utilisateur>> {
    obtenir("/api/comptes").await
}

pub async fn moi() -> Res<MonEtat> {
    obtenir("/api/moi").await
}

pub async fn definir_podium(visible: bool) -> Res<()> {
    let corps = VisiblePodium { visible };
    verifier(envoyer(Request::put("/api/moi/podium"), &corps).await?)?;
    Ok(())
}

pub async fn jours() -> Res<Vec<JourDisponible>> {
    obtenir("/api/seances").await
}

pub async fn seance(jour: NaiveDate) -> Res<Seance> {
    obtenir(&format!("/api/seances/{jour}")).await
}

pub async fn repondre(jour: NaiveDate, reponse: ReponseRequete) -> Res<ReponseResultat> {
    let url = format!("/api/seances/{jour}/reponses");
    lire(envoyer(Request::post(&url), &reponse).await?).await
}

pub async fn podium() -> Res<Podium> {
    obtenir("/api/podium").await
}

pub async fn tableau() -> Res<TableauProf> {
    obtenir("/api/prof/tableau").await
}

pub async fn importer(cours: ImportCours) -> Res<CoursImporte> {
    lire(envoyer(Request::post("/api/prof/cours"), &cours).await?).await
}

pub async fn questions(cours_id: Id) -> Res<Vec<Question>> {
    obtenir(&format!("/api/prof/cours/{cours_id}/questions")).await
}

pub async fn modifier_question(question: Question) -> Res<Question> {
    let url = format!("/api/prof/questions/{}", question.id);
    lire(envoyer(Request::put(&url), &question).await?).await
}

pub async fn depenser(depense: Depense) -> Res<Solde> {
    lire(envoyer(Request::post("/api/match/depense"), &depense).await?).await
}

pub async fn jour_suivant() -> Res<()> {
    let requete = avec_compte(Request::post("/api/demo/jour-suivant"));
    verifier(requete.send().await.map_err(reseau)?)?;
    Ok(())
}
