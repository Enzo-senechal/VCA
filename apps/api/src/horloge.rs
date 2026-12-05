//! Seule source de dates de l'API.

use crate::etat::AppState;
use chrono::{Datelike, Duration, NaiveDate};
use std::sync::atomic::Ordering;

/// Date du jour locale, décalée du nombre de jours stocké dans l'état.
pub fn aujourdhui(etat: &AppState) -> NaiveDate {
    let decalage = etat.decalage_jours.load(Ordering::Relaxed);
    chrono::Local::now().date_naive() + Duration::days(decalage)
}

/// Avance l'horloge d'un jour.
pub fn avancer_jour(etat: &AppState) {
    etat.decalage_jours.fetch_add(1, Ordering::Relaxed);
}

/// Lundi de la semaine contenant `date`.
pub fn debut_semaine(date: NaiveDate) -> NaiveDate {
    date - Duration::days(i64::from(date.weekday().num_days_from_monday()))
}

/// Vrai si `jour` est dans la semaine courante (lundi à dimanche) et pas dans le futur.
pub fn jour_valide(jour: NaiveDate, aujourdhui: NaiveDate) -> bool {
    jour >= debut_semaine(aujourdhui) && jour <= aujourdhui
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(j: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, 12, j).unwrap()
    }

    #[test]
    fn debut_semaine_donne_le_lundi() {
        assert_eq!(debut_semaine(d(9)), d(7));
        assert_eq!(debut_semaine(d(13)), d(7));
        assert_eq!(debut_semaine(d(7)), d(7));
    }

    #[test]
    fn jour_valide_borne_la_semaine() {
        assert!(jour_valide(d(7), d(9)));
        assert!(jour_valide(d(9), d(9)));
        assert!(!jour_valide(d(10), d(9)));
        assert!(!jour_valide(d(6), d(9)));
    }
}
