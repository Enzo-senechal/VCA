//! Grille de l'arène, obstacles symétriques, peinture des cases et collisions.

use shared::Equipe;

/// Largeur de l'arène en nombre de cases.
pub const LARGEUR_GRILLE: usize = 24;
/// Hauteur de l'arène en nombre de cases.
pub const HAUTEUR_GRILLE: usize = 16;

/// État d'une case de la grille.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cellule {
    /// Bloc infranchissable (table / pilier d'atelier).
    Obstacle,
    /// Sol peignable, éventuellement conquis par une équipe.
    Sol(Option<Equipe>),
}

/// Score instantané de la partie.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Score {
    /// Cases peintes par l'équipe A.
    pub equipe_a: u32,
    /// Cases peintes par l'équipe B.
    pub equipe_b: u32,
    /// Nombre total de cases peignables sur la carte.
    pub total_peignable: u32,
    /// Pourcentage du terrain conquis par l'équipe A (`0.0..=100.0`).
    pub pourcent_a: f32,
    /// Pourcentage du terrain conquis par l'équipe B (`0.0..=100.0`).
    pub pourcent_b: f32,
}

/// Grille 2D de l'arène.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Grille {
    largeur: usize,
    hauteur: usize,
    cellules: Vec<Cellule>,
    total_peignable: u32,
}

impl Grille {
    /// Construit l'arène symétrique par défaut (« L'Atelier des Sceaux »).
    pub fn atelier_defaut() -> Self {
        let largeur = LARGEUR_GRILLE;
        let hauteur = HAUTEUR_GRILLE;
        let mut cellules = vec![Cellule::Sol(None); largeur * hauteur];

        // Obstacles parfaitement symétriques (miroir gauche/droite et haut/bas)
        // pour offrir des couloirs lisibles et des abris équitables.
        let obstacles_gauche: &[(usize, usize)] = &[
            // Paravents proches des bases
            (5, 3),
            (5, 4),
            (5, 11),
            (5, 12),
            // Îlots médians
            (9, 6),
            (9, 7),
            (9, 8),
            (9, 9),
            // Piliers de flanc centraux
            (11, 2),
            (11, 13),
        ];

        for &(x, y) in obstacles_gauche {
            let miroir_x = largeur - 1 - x;
            cellules[y * largeur + x] = Cellule::Obstacle;
            cellules[y * largeur + miroir_x] = Cellule::Obstacle;
        }

        let total_peignable = cellules
            .iter()
            .filter(|c| matches!(c, Cellule::Sol(_)))
            .count() as u32;

        Self {
            largeur,
            hauteur,
            cellules,
            total_peignable,
        }
    }

    pub fn largeur(&self) -> usize {
        self.largeur
    }

    pub fn hauteur(&self) -> usize {
        self.hauteur
    }

    pub fn cellules(&self) -> &[Cellule] {
        &self.cellules
    }

    pub fn total_peignable(&self) -> u32 {
        self.total_peignable
    }

    /// Lit une case si les indices sont dans la grille.
    pub fn case(&self, x: usize, y: usize) -> Option<Cellule> {
        if x < self.largeur && y < self.hauteur {
            Some(self.cellules[y * self.largeur + x])
        } else {
            None
        }
    }

    /// Convertit une position flottante en coordonnées de case si dans les bornes.
    pub fn vers_case(&self, x: f32, y: f32) -> Option<(usize, usize)> {
        if x < 0.0 || y < 0.0 {
            return None;
        }
        let cx = x.floor() as usize;
        let cy = y.floor() as usize;
        if cx < self.largeur && cy < self.hauteur {
            Some((cx, cy))
        } else {
            None
        }
    }

    /// Indique si la case `(cx, cy)` est franchissable.
    pub fn est_case_libre(&self, cx: usize, cy: usize) -> bool {
        matches!(self.case(cx, cy), Some(Cellule::Sol(_)))
    }

    /// Indique si un cercle de centre `(x, y)` et de `rayon` reste dans l'arène
    /// sans toucher d'obstacle.
    pub fn est_position_valide(&self, x: f32, y: f32, rayon: f32) -> bool {
        let min_x = x - rayon;
        let max_x = x + rayon;
        let min_y = y - rayon;
        let max_y = y + rayon;

        if min_x < 0.0 || min_y < 0.0 || max_x > self.largeur as f32 || max_y > self.hauteur as f32
        {
            return false;
        }

        let cx_min = min_x.floor() as usize;
        let cx_max = (max_x - 1e-4).max(0.0).floor() as usize;
        let cy_min = min_y.floor() as usize;
        let cy_max = (max_y - 1e-4).max(0.0).floor() as usize;

        for cy in cy_min..=cy_max.min(self.hauteur - 1) {
            for cx in cx_min..=cx_max.min(self.largeur - 1) {
                if !self.est_case_libre(cx, cy) {
                    return false;
                }
            }
        }
        true
    }

    /// Déplace une entité de `(x, y)` avec le vecteur `(dx, dy)` en glissant
    /// proprement le long des murs et obstacles.
    pub fn deplacer_avec_glissement(
        &self,
        x: f32,
        y: f32,
        dx: f32,
        dy: f32,
        rayon: f32,
    ) -> (f32, f32) {
        let mut nx = x;
        let mut ny = y;

        let essai_x = (x + dx).clamp(rayon, self.largeur as f32 - rayon);
        if self.est_position_valide(essai_x, ny, rayon) {
            nx = essai_x;
        }

        let essai_y = (y + dy).clamp(rayon, self.hauteur as f32 - rayon);
        if self.est_position_valide(nx, essai_y, rayon) {
            ny = essai_y;
        }

        (nx, ny)
    }

    /// Peint une case unique si elle est peignable.
    /// Retourne `true` si la couleur de la case a effectivement changé.
    pub fn peindre_case(&mut self, cx: usize, cy: usize, equipe: Equipe) -> bool {
        if cx >= self.largeur || cy >= self.hauteur {
            return false;
        }
        let idx = cy * self.largeur + cx;
        match self.cellules[idx] {
            Cellule::Sol(actuelle) if actuelle != Some(equipe) => {
                self.cellules[idx] = Cellule::Sol(Some(equipe));
                true
            }
            _ => false,
        }
    }

    /// Peint une éclaboussure en croix (centre + 4 voisines cardinales).
    /// Retourne le nombre de cases nouvellement conquises.
    pub fn peindre_croix(&mut self, x: f32, y: f32, equipe: Equipe) -> u32 {
        let Some((cx, cy)) = self.vers_case(x, y) else {
            return 0;
        };
        let mut conquises = 0u32;
        let offsets: &[(isize, isize)] = &[(0, 0), (-1, 0), (1, 0), (0, -1), (0, 1)];
        for &(ox, oy) in offsets {
            let tx = cx as isize + ox;
            let ty = cy as isize + oy;
            if tx >= 0 && ty >= 0 && self.peindre_case(tx as usize, ty as usize, equipe) {
                conquises += 1;
            }
        }
        conquises
    }

    /// Calcule le score courant (nombre de cases et pourcentages A contre B).
    pub fn calculer_score(&self) -> Score {
        let mut equipe_a = 0u32;
        let mut equipe_b = 0u32;
        for cell in &self.cellules {
            match cell {
                Cellule::Sol(Some(Equipe::A)) => equipe_a += 1,
                Cellule::Sol(Some(Equipe::B)) => equipe_b += 1,
                _ => {}
            }
        }
        let denom = self.total_peignable.max(1) as f32;
        Score {
            equipe_a,
            equipe_b,
            total_peignable: self.total_peignable,
            pourcent_a: (equipe_a as f32 / denom) * 100.0,
            pourcent_b: (equipe_b as f32 / denom) * 100.0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn grille_symetrique_et_peignable() {
        let g = Grille::atelier_defaut();
        assert_eq!(g.largeur(), LARGEUR_GRILLE);
        assert_eq!(g.hauteur(), HAUTEUR_GRILLE);
        assert!(g.total_peignable() > 300);

        for y in 0..g.hauteur() {
            for x in 0..g.largeur() {
                let miroir = g.largeur() - 1 - x;
                assert_eq!(g.case(x, y), g.case(miroir, y));
            }
        }
    }

    #[test]
    fn peindre_obstacle_ne_change_rien() {
        let mut g = Grille::atelier_defaut();
        assert!(!g.peindre_case(5, 3, Equipe::A));
        assert_eq!(g.case(5, 3), Some(Cellule::Obstacle));
        assert_eq!(g.calculer_score().equipe_a, 0);
    }

    #[test]
    fn peindre_croix_conquiert_jusqua_cinq_cases() {
        let mut g = Grille::atelier_defaut();
        let n = g.peindre_croix(2.5, 8.5, Equipe::A);
        assert_eq!(n, 5);
        assert_eq!(g.calculer_score().equipe_a, 5);
        // Re-peindre la même croix par la même équipe ne change plus rien
        assert_eq!(g.peindre_croix(2.5, 8.5, Equipe::A), 0);
        // L'équipe B peut repeindre par-dessus
        assert_eq!(g.peindre_croix(2.5, 8.5, Equipe::B), 5);
        let score = g.calculer_score();
        assert_eq!(score.equipe_a, 0);
        assert_eq!(score.equipe_b, 5);
    }
}
