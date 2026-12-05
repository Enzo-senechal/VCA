//! Petit accès au stockage du navigateur. Sans stockage, rien n'est mémorisé.
use shared::Id;

const COMPTE: &str = "compte";

fn local() -> Option<web_sys::Storage> {
    web_sys::window()?.local_storage().ok()?
}

pub fn lire(cle: &str) -> Option<String> {
    local()?.get_item(cle).ok()?
}

pub fn ecrire(cle: &str, valeur: &str) {
    if let Some(stockage) = local() {
        // Stockage plein ou refusé : l'application reste utilisable.
        let _ = stockage.set_item(cle, valeur);
    }
}

/// Compte de démo choisi.
pub fn compte() -> Option<Id> {
    lire(COMPTE)?.parse().ok()
}

pub fn choisir_compte(id: Id) {
    ecrire(COMPTE, &id.to_string());
}
