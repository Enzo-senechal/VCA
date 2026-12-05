//! Appels à l'API. Les deux versions exposent les mêmes signatures :
//! `http` (par défaut) pour la vraie API, `fictif` pour avancer sans serveur.
#![allow(dead_code)]

#[cfg(feature = "fictif")]
mod fictif;
#[cfg(feature = "fictif")]
pub use fictif::*;

#[cfg(not(feature = "fictif"))]
mod http;
#[cfg(not(feature = "fictif"))]
pub use http::*;

#[derive(Debug, Clone, PartialEq)]
pub struct ErreurClient(pub String);

type Res<T> = Result<T, ErreurClient>;

/// Message de l'erreur 409.
pub const CONFLIT: &str = "Déjà répondu, ou solde insuffisant.";
