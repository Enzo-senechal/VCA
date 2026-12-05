//! Gestion unifiée des commandes tactiles (prioritaires) et clavier/souris (démo).

use jeu::Commande;

/// État instantané des entrées utilisateur (tactile + clavier + visée canvas).
#[derive(Debug, Clone, Default)]
pub struct EtatControles {
    // Clavier (ZQSD, WASD et flèches)
    haut: bool,
    bas: bool,
    gauche: bool,
    droite: bool,
    tir_clavier: bool,

    // Joystick tactile virtuel (prioritaire si actif)
    stick_x: f32,
    stick_y: f32,
    stick_actif: bool,
    stick_pointer_id: Option<i32>,

    // Bouton tactile de tir
    tir_tactile: bool,

    // Visée directe sur le canvas (toucher/souris en coordonnées de grille)
    visee_canvas: Option<(f32, f32)>,
    tir_canvas: bool,
    canvas_pointer_id: Option<i32>,
}

impl EtatControles {
    /// Met à jour l'état d'une touche clavier (`enfoncee = true` sur `keydown`, `false` sur `keyup`).
    /// Retourne `true` si la touche appartient au jeu (pour appeler `prevent_default()`).
    pub fn touche(&mut self, code: &str, key: &str, enfoncee: bool) -> bool {
        match (code, key) {
            ("ArrowUp", _) | ("KeyW", _) | (_, "z" | "Z" | "w" | "W") => {
                self.haut = enfoncee;
                true
            }
            ("ArrowDown", _) | ("KeyS", _) | (_, "s" | "S") => {
                self.bas = enfoncee;
                true
            }
            ("ArrowLeft", _) | ("KeyA", _) | (_, "q" | "Q" | "a" | "A") => {
                self.gauche = enfoncee;
                true
            }
            ("ArrowRight", _) | ("KeyD", _) | (_, "d" | "D") => {
                self.droite = enfoncee;
                true
            }
            ("Space", _) | ("Enter", _) | (_, " ") => {
                self.tir_clavier = enfoncee;
                true
            }
            _ => false,
        }
    }

    /// Démarre le joystick tactile sur un `pointerdown` (valeurs normalisées dans `-1.0..=1.0`).
    pub fn demarrer_joystick(&mut self, pointer_id: i32, x: f32, y: f32) {
        if self.stick_pointer_id.is_some() && self.stick_pointer_id != Some(pointer_id) {
            return;
        }
        self.stick_pointer_id = Some(pointer_id);
        self.stick_actif = true;
        self.appliquer_vecteur_joystick(x, y);
    }

    /// Met à jour le joystick tactile uniquement si ce `pointer_id` est déjà actif.
    pub fn deplacer_joystick(&mut self, pointer_id: i32, x: f32, y: f32) -> bool {
        if self.stick_actif && self.stick_pointer_id == Some(pointer_id) {
            self.appliquer_vecteur_joystick(x, y);
            true
        } else {
            false
        }
    }

    fn appliquer_vecteur_joystick(&mut self, x: f32, y: f32) {
        let norm = (x * x + y * y).sqrt();
        let (nx, ny) = if norm > 1.0 {
            (x / norm, y / norm)
        } else {
            (x, y)
        };
        // Petite zone morte pour éviter les micro-dérives
        if norm < 0.08 {
            self.stick_x = 0.0;
            self.stick_y = 0.0;
        } else {
            self.stick_x = nx;
            self.stick_y = ny;
        }
    }

    /// Relâche le joystick tactile pour un `pointer_id` donné (ou de force si `None`).
    pub fn relacher_joystick(&mut self, pointer_id: Option<i32>) {
        if pointer_id.is_none() || self.stick_pointer_id == pointer_id {
            self.stick_x = 0.0;
            self.stick_y = 0.0;
            self.stick_actif = false;
            self.stick_pointer_id = None;
        }
    }

    /// Retourne la position visuelle `(x, y)` du bouton de joystick dans `-1.0..=1.0`.
    pub fn position_joystick(&self) -> (f32, f32) {
        (self.stick_x, self.stick_y)
    }

    /// Active ou relâche le bouton tactile de tir.
    pub fn definir_tir_tactile(&mut self, actif: bool) {
        self.tir_tactile = actif;
    }

    /// Enregistre une visée directe sur le canvas (coordonnées dans l'espace de la grille).
    pub fn definir_visee_canvas(&mut self, pointer_id: i32, gx: f32, gy: f32, tirer: bool) {
        if self.canvas_pointer_id.is_some() && self.canvas_pointer_id != Some(pointer_id) {
            return;
        }
        self.canvas_pointer_id = Some(pointer_id);
        self.visee_canvas = Some((gx, gy));
        self.tir_canvas = tirer;
    }

    /// Met à jour la position du curseur sur le canvas sans forcer le tir.
    pub fn survol_canvas(&mut self, gx: f32, gy: f32) {
        if self.canvas_pointer_id.is_none() {
            self.visee_canvas = Some((gx, gy));
        }
    }

    /// Relâche le tir / pointeur direct sur le canvas.
    pub fn relacher_canvas(&mut self, pointer_id: Option<i32>) {
        if pointer_id.is_none() || self.canvas_pointer_id == pointer_id {
            self.canvas_pointer_id = None;
            self.tir_canvas = false;
        }
    }

    /// Réinitialise toutes les entrées (par exemple au changement d'écran).
    pub fn reinitialiser(&mut self) {
        *self = Self::default();
    }

    /// Synthétise la [`Commande`] envoyée à la simulation pour le tick courant.
    pub fn calculer_commande(&self, joueur_x: f32, joueur_y: f32) -> Commande {
        let (deplacement_x, deplacement_y) = if self.stick_actif {
            (self.stick_x, self.stick_y)
        } else {
            let mut dx = 0.0_f32;
            let mut dy = 0.0_f32;
            if self.gauche {
                dx -= 1.0;
            }
            if self.droite {
                dx += 1.0;
            }
            if self.haut {
                dy -= 1.0;
            }
            if self.bas {
                dy += 1.0;
            }
            let norm = (dx * dx + dy * dy).sqrt();
            if norm > 1.0 {
                (dx / norm, dy / norm)
            } else {
                (dx, dy)
            }
        };

        let (visee_x, visee_y) = if let Some((gx, gy)) = self.visee_canvas {
            let vx = gx - joueur_x;
            let vy = gy - joueur_y;
            let n = (vx * vx + vy * vy).sqrt();
            if n > 0.15 {
                (vx / n, vy / n)
            } else {
                (deplacement_x, deplacement_y)
            }
        } else {
            (deplacement_x, deplacement_y)
        };

        Commande {
            deplacement_x,
            deplacement_y,
            visee_x,
            visee_y,
            tirer: self.tir_tactile || self.tir_clavier || self.tir_canvas,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clavier_zqsd_et_fleches_normalise_diagonale() {
        let mut ctrl = EtatControles::default();
        assert!(ctrl.touche("KeyZ", "z", true));
        assert!(ctrl.touche("ArrowRight", "ArrowRight", true));
        let cmd = ctrl.calculer_commande(5.0, 5.0);
        assert!((cmd.deplacement_x - std::f32::consts::FRAC_1_SQRT_2).abs() < 1e-4);
        assert!((cmd.deplacement_y + std::f32::consts::FRAC_1_SQRT_2).abs() < 1e-4);
        assert!(!cmd.tirer);

        assert!(ctrl.touche("Space", " ", true));
        assert!(ctrl.calculer_commande(5.0, 5.0).tirer);
    }

    #[test]
    fn joystick_tactile_prioritaire_sur_clavier() {
        let mut ctrl = EtatControles::default();
        ctrl.touche("ArrowRight", "ArrowRight", true);
        // Un mouvement sans appui préalable ne doit pas activer le joystick
        assert!(!ctrl.deplacer_joystick(1, 0.0, 0.8));
        ctrl.demarrer_joystick(1, 0.0, 0.5);
        assert!(ctrl.deplacer_joystick(1, 0.0, 0.8));
        let cmd = ctrl.calculer_commande(5.0, 5.0);
        assert_eq!(cmd.deplacement_x, 0.0);
        assert!((cmd.deplacement_y - 0.8).abs() < 1e-4);

        ctrl.relacher_joystick(Some(1));
        let cmd2 = ctrl.calculer_commande(5.0, 5.0);
        assert_eq!(cmd2.deplacement_x, 1.0);
    }

    #[test]
    fn visee_canvas_pointe_vers_cible() {
        let mut ctrl = EtatControles::default();
        ctrl.definir_visee_canvas(2, 10.0, 5.0, true);
        let cmd = ctrl.calculer_commande(5.0, 5.0);
        assert!((cmd.visee_x - 1.0).abs() < 1e-4);
        assert!(cmd.visee_y.abs() < 1e-4);
        assert!(cmd.tirer);
    }
}
