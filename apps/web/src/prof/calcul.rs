//! Calculs du tableau de bord prof, sans affichage.
use shared::Taux;

/// Nombre minimal de réponses pour afficher un pourcentage.
pub const MIN_REPONSES: u32 = 5;
/// En dessous de ce pourcentage de réussite, une notion ou un élève est bloquant.
pub const SEUIL_BLOQUANT: u32 = 50;

/// Taux de réussite arrondi à l'entier le plus proche, `None` si trop peu de réponses.
pub fn pourcentage(t: &Taux) -> Option<u32> {
    if t.reponses < MIN_REPONSES {
        return None;
    }
    let total = u64::from(t.reponses);
    let pct = (u64::from(t.reussites) * 100 + total / 2) / total;
    u32::try_from(pct).ok()
}

/// Vrai si le pourcentage est connu et sous le seuil bloquant.
pub fn est_bloquante(t: &Taux) -> bool {
    pourcentage(t).is_some_and(|p| p < SEUIL_BLOQUANT)
}

/// Trie du plus bloquant au moins bloquant, les lignes sans données à la fin.
pub fn trier(taux: &[Taux]) -> Vec<Taux> {
    let mut lignes = taux.to_vec();
    lignes.sort_by(|a, b| {
        let (pa, pb) = (pourcentage(a), pourcentage(b));
        pa.is_none()
            .cmp(&pb.is_none())
            .then(pa.cmp(&pb))
            .then_with(|| a.libelle.cmp(&b.libelle))
    });
    lignes
}

/// Libellés des notions bloquantes, dans l'ordre de `trier`.
pub fn bloquantes(taux: &[Taux]) -> Vec<String> {
    trier(taux)
        .into_iter()
        .filter(est_bloquante)
        .map(|t| t.libelle)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Construit un taux de test.
    fn taux(libelle: &str, reponses: u32, reussites: u32) -> Taux {
        Taux {
            libelle: libelle.to_string(),
            reponses,
            reussites,
        }
    }

    #[test]
    fn quatre_reponses_sans_pourcentage() {
        assert_eq!(pourcentage(&taux("a", 4, 4)), None);
    }

    #[test]
    fn cinq_reponses_donnent_un_pourcentage() {
        assert_eq!(pourcentage(&taux("a", 5, 4)), Some(80));
    }

    #[test]
    fn pourcentage_arrondi_au_plus_proche() {
        assert_eq!(pourcentage(&taux("a", 6, 1)), Some(17));
        assert_eq!(pourcentage(&taux("a", 6, 2)), Some(33));
        assert_eq!(pourcentage(&taux("a", 8, 1)), Some(13));
    }

    #[test]
    fn zero_reussite() {
        assert_eq!(pourcentage(&taux("a", 10, 0)), Some(0));
    }

    #[test]
    fn grands_nombres_sans_debordement() {
        assert_eq!(pourcentage(&taux("a", u32::MAX, u32::MAX)), Some(100));
    }

    #[test]
    fn tri_bloquant_d_abord_sans_donnees_a_la_fin() {
        let entree = [
            taux("z", 2, 2),
            taux("b", 10, 9),
            taux("c", 10, 2),
            taux("a", 10, 9),
            taux("d", 0, 0),
        ];
        let noms: Vec<String> = trier(&entree).into_iter().map(|t| t.libelle).collect();
        assert_eq!(noms, ["c", "a", "b", "d", "z"]);
    }

    #[test]
    fn bloquante_a_49_et_pas_a_50() {
        assert!(est_bloquante(&taux("a", 100, 49)));
        assert!(!est_bloquante(&taux("a", 100, 50)));
        assert!(!est_bloquante(&taux("a", 4, 0)));
    }

    #[test]
    fn bloquantes_triees_sans_les_autres() {
        let entree = [
            taux("b", 10, 4),
            taux("ok", 10, 9),
            taux("peu", 4, 0),
            taux("a", 10, 1),
        ];
        assert_eq!(bloquantes(&entree), ["a", "b"]);
        assert!(bloquantes(&[]).is_empty());
    }
}
