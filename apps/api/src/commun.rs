//! Erreurs et identification de démo, communes aux parties 2 et 3.
use crate::etat::AppState;
use axum::extract::FromRequestParts;
use axum::http::{StatusCode, request::Parts};
use axum::response::{IntoResponse, Response};
use shared::{Equipe, Id, Role, Utilisateur};

#[allow(dead_code)]
#[derive(Debug)]
pub enum Erreur {
    Invalide,
    Interdit,
    Absent,
    Conflit,
    Interne,
}

impl IntoResponse for Erreur {
    fn into_response(self) -> Response {
        match self {
            Erreur::Invalide => StatusCode::BAD_REQUEST,
            Erreur::Interdit => StatusCode::FORBIDDEN,
            Erreur::Absent => StatusCode::NOT_FOUND,
            Erreur::Conflit => StatusCode::CONFLICT,
            Erreur::Interne => StatusCode::INTERNAL_SERVER_ERROR,
        }
        .into_response()
    }
}

impl From<sqlx::Error> for Erreur {
    fn from(e: sqlx::Error) -> Self {
        match e.as_database_error() {
            Some(d) if d.is_unique_violation() => Erreur::Conflit,
            _ => Erreur::Interne,
        }
    }
}

pub type Ligne = (Id, String, String, Option<String>, bool);

pub fn utilisateur((id, pseudo, role, equipe, visible_podium): Ligne) -> Utilisateur {
    Utilisateur {
        id,
        pseudo,
        role: if role == "prof" {
            Role::Prof
        } else {
            Role::Eleve
        },
        equipe: equipe.map(|e| if e == "A" { Equipe::A } else { Equipe::B }),
        visible_podium,
    }
}

/// Compte désigné par `X-Utilisateur-Id`. Démo uniquement : pas une authentification.
#[allow(dead_code)]
pub struct Compte(pub Utilisateur);

/// Même chose, réservé au prof.
#[allow(dead_code)]
pub struct Prof(pub Utilisateur);

impl FromRequestParts<AppState> for Compte {
    type Rejection = Erreur;

    async fn from_request_parts(parts: &mut Parts, etat: &AppState) -> Result<Self, Erreur> {
        if !etat.demo {
            return Err(Erreur::Interdit);
        }
        let id: Id = parts
            .headers
            .get("x-utilisateur-id")
            .and_then(|v| v.to_str().ok())
            .and_then(|v| v.parse().ok())
            .ok_or(Erreur::Interdit)?;
        let ligne: Option<Ligne> = sqlx::query_as(
            "SELECT id, pseudo, role, equipe, visible_podium FROM utilisateurs WHERE id = ?",
        )
        .bind(id)
        .fetch_optional(&etat.db)
        .await?;
        ligne
            .map(|l| Compte(utilisateur(l)))
            .ok_or(Erreur::Interdit)
    }
}

impl FromRequestParts<AppState> for Prof {
    type Rejection = Erreur;

    async fn from_request_parts(parts: &mut Parts, etat: &AppState) -> Result<Self, Erreur> {
        let Compte(u) = Compte::from_request_parts(parts, etat).await?;
        if u.role == Role::Prof {
            Ok(Prof(u))
        } else {
            Err(Erreur::Interdit)
        }
    }
}
