//! Rendu 2D sur canvas avec `web-sys` : univers original « L'Atelier des Sceaux ».
//!
//! Accessibilité sans dépendre uniquement de la couleur :
//! - Équipe A (« Solaires ») : corail-ambre + hachures diagonales (`///`) + automates en losange (`◆`).
//! - Équipe B (« Lunaires ») : bleu-sarcelle + pois/anneaux (`●`) + automates en hexagone (`⬡`).
//!
//! Optimisé pour téléphones de milieu de gamme : tracés regroupés par équipe (très peu
//! d'appels de dessin par image) et effets bornés en mémoire.

use std::f64::consts::TAU;

use jeu::{Cellule, EvenementMatch, HAUTEUR_GRILLE, Joueur, LARGEUR_GRILLE, Match, RAYON_JOUEUR};
use shared::Equipe;
use web_sys::CanvasRenderingContext2d;

/// Taille d'une case en pixels sur le canvas interne (`720 × 480`).
pub const TAILLE_CASE: f64 = 30.0;
pub const LARGEUR_CANVAS: u32 = (LARGEUR_GRILLE as u32) * (TAILLE_CASE as u32);
pub const HAUTEUR_CANVAS: u32 = (HAUTEUR_GRILLE as u32) * (TAILLE_CASE as u32);

const MAX_ONDES: usize = 32;
const MAX_PARTICULES: usize = 48;

// Palette originale à fort contraste (compatible daltonisme : corail-orange vs bleu-sarcelle)
const COULEUR_PARCHEMIN: &str = "#F6F1E7";
const COULEUR_GRILLE: &str = "#E4DBC9";
const COULEUR_OBSTACLE: &str = "#353C54";
const COULEUR_OBSTACLE_HAUT: &str = "#4E5778";
const COULEUR_OBSTACLE_OMBRE: &str = "#222738";

const COULEUR_A: &str = "#E85D2A";
const COULEUR_A_CLAIRE: &str = "#FFAD66";
const COULEUR_A_FONCEE: &str = "#7C2D12";
const COULEUR_A_MOTIF: &str = "rgba(255, 245, 224, 0.42)";

const COULEUR_B: &str = "#1B7A94";
const COULEUR_B_CLAIRE: &str = "#6ED3CF";
const COULEUR_B_FONCEE: &str = "#0D3B4C";
const COULEUR_B_MOTIF: &str = "rgba(230, 252, 253, 0.44)";

#[derive(Clone, Copy)]
struct Onde {
    x: f64,
    y: f64,
    equipe: Equipe,
    rayon_max: f64,
    age: f32,
    duree: f32,
}

#[derive(Clone, Copy)]
struct Particule {
    x: f64,
    y: f64,
    vx: f64,
    vy: f64,
    equipe: Equipe,
    taille: f64,
    age: f32,
    duree: f32,
}

/// Gestionnaire d'effets visuels et de dessin sur le canvas 2D.
pub struct RenduCanvas {
    ondes: Vec<Onde>,
    particules: Vec<Particule>,
    graine_fx: u32,
}

impl Default for RenduCanvas {
    fn default() -> Self {
        Self::nouveau()
    }
}

impl RenduCanvas {
    pub fn nouveau() -> Self {
        Self {
            ondes: Vec::with_capacity(MAX_ONDES),
            particules: Vec::with_capacity(MAX_PARTICULES),
            graine_fx: 0x1357_9BDF,
        }
    }

    pub fn reinitialiser(&mut self) {
        self.ondes.clear();
        self.particules.clear();
    }

    /// Ingère les événements émis par la simulation et fait avancer les effets légers.
    pub fn mettre_a_jour_effets(&mut self, dt: f32, evenements: &[EvenementMatch]) {
        for ev in evenements {
            match *ev {
                EvenementMatch::Tir { x, y, equipe } => {
                    self.ajouter_particules(x, y, equipe, 3, 55.0);
                }
                EvenementMatch::Eclaboussure {
                    x,
                    y,
                    equipe,
                    grande,
                } => {
                    self.ajouter_onde(x, y, equipe, if grande { 46.0 } else { 24.0 }, 0.36);
                    self.ajouter_particules(x, y, equipe, if grande { 7 } else { 3 }, 95.0);
                }
                EvenementMatch::Tampon { x, y, equipe } => {
                    self.ajouter_onde(x, y, equipe, 22.0, 0.30);
                }
                EvenementMatch::ImpactJoueur { x, y, equipe } => {
                    self.ajouter_onde(x, y, equipe, 38.0, 0.32);
                    self.ajouter_particules(x, y, equipe, 6, 110.0);
                }
            }
        }

        for o in &mut self.ondes {
            o.age += dt;
        }
        self.ondes.retain(|o| o.age < o.duree);

        let dt64 = f64::from(dt);
        for p in &mut self.particules {
            p.age += dt;
            p.x += p.vx * dt64;
            p.y += p.vy * dt64;
            p.vx *= 0.92;
            p.vy *= 0.92;
        }
        self.particules.retain(|p| p.age < p.duree);
    }

    /// Dessine l'état complet du match sur le contexte 2D.
    pub fn dessiner(&self, ctx: &CanvasRenderingContext2d, partie: &Match) {
        let l = f64::from(LARGEUR_CANVAS);
        let h = f64::from(HAUTEUR_CANVAS);

        // 1. Fond parchemin d'atelier
        ctx.set_fill_style_str(COULEUR_PARCHEMIN);
        ctx.fill_rect(0.0, 0.0, l, h);

        // 2. Quadrillage léger (un seul chemin groupé)
        self.dessiner_quadrillage(ctx, l, h);

        // 3. Cases peintes (regroupées par équipe + motifs géométriques distinctifs)
        self.dessiner_cases_et_obstacles(ctx, partie);

        // 4. Ondes d'éclaboussure
        self.dessiner_ondes(ctx);

        // 5. Projectiles (losanges vs billes)
        self.dessiner_projectiles(ctx, partie);

        // 6. Joueurs (silhouettes distinctes par équipe + halo du joueur humain)
        self.dessiner_joueurs(ctx, partie);

        // 7. Particules de pigment
        self.dessiner_particules(ctx);
    }

    fn dessiner_quadrillage(&self, ctx: &CanvasRenderingContext2d, l: f64, h: f64) {
        ctx.begin_path();
        ctx.set_stroke_style_str(COULEUR_GRILLE);
        ctx.set_line_width(1.0);
        for cx in 1..LARGEUR_GRILLE {
            let x = (cx as f64) * TAILLE_CASE + 0.5;
            ctx.move_to(x, 0.0);
            ctx.line_to(x, h);
        }
        for cy in 1..HAUTEUR_GRILLE {
            let y = (cy as f64) * TAILLE_CASE + 0.5;
            ctx.move_to(0.0, y);
            ctx.line_to(l, y);
        }
        ctx.stroke();
    }

    fn dessiner_cases_et_obstacles(&self, ctx: &CanvasRenderingContext2d, partie: &Match) {
        let grille = partie.grille();
        let cellules = grille.cellules();
        let w = grille.largeur();
        let h = grille.hauteur();

        // Remplissage groupé Équipe A
        ctx.set_fill_style_str(COULEUR_A);
        for cy in 0..h {
            for cx in 0..w {
                if cellules[cy * w + cx] == Cellule::Sol(Some(Equipe::A)) {
                    ctx.fill_rect(
                        (cx as f64) * TAILLE_CASE + 1.0,
                        (cy as f64) * TAILLE_CASE + 1.0,
                        TAILLE_CASE - 2.0,
                        TAILLE_CASE - 2.0,
                    );
                }
            }
        }

        // Motif Équipe A : hachures diagonales (un seul stroke() pour toute la carte !)
        ctx.begin_path();
        ctx.set_stroke_style_str(COULEUR_A_MOTIF);
        ctx.set_line_width(2.0);
        for cy in 0..h {
            for cx in 0..w {
                if cellules[cy * w + cx] == Cellule::Sol(Some(Equipe::A)) {
                    let x = (cx as f64) * TAILLE_CASE;
                    let y = (cy as f64) * TAILLE_CASE;
                    ctx.move_to(x + 4.0, y + TAILLE_CASE - 4.0);
                    ctx.line_to(x + TAILLE_CASE - 4.0, y + 4.0);
                    ctx.move_to(x + 4.0, y + TAILLE_CASE * 0.5);
                    ctx.line_to(x + TAILLE_CASE * 0.5, y + 4.0);
                    ctx.move_to(x + TAILLE_CASE * 0.5, y + TAILLE_CASE - 4.0);
                    ctx.line_to(x + TAILLE_CASE - 4.0, y + TAILLE_CASE * 0.5);
                }
            }
        }
        ctx.stroke();

        // Remplissage groupé Équipe B
        ctx.set_fill_style_str(COULEUR_B);
        for cy in 0..h {
            for cx in 0..w {
                if cellules[cy * w + cx] == Cellule::Sol(Some(Equipe::B)) {
                    ctx.fill_rect(
                        (cx as f64) * TAILLE_CASE + 1.0,
                        (cy as f64) * TAILLE_CASE + 1.0,
                        TAILLE_CASE - 2.0,
                        TAILLE_CASE - 2.0,
                    );
                }
            }
        }

        // Motif Équipe B : anneaux / pois centrés (un seul stroke() pour toute la carte !)
        ctx.begin_path();
        ctx.set_stroke_style_str(COULEUR_B_MOTIF);
        ctx.set_line_width(2.0);
        for cy in 0..h {
            for cx in 0..w {
                if cellules[cy * w + cx] == Cellule::Sol(Some(Equipe::B)) {
                    let cx_px = (cx as f64 + 0.5) * TAILLE_CASE;
                    let cy_px = (cy as f64 + 0.5) * TAILLE_CASE;
                    let r = 6.0;
                    ctx.move_to(cx_px + r, cy_px);
                    let _ = ctx.arc(cx_px, cy_px, r, 0.0, TAU);
                }
            }
        }
        ctx.stroke();

        // Obstacles en relief (blocs d'atelier)
        for cy in 0..h {
            for cx in 0..w {
                if cellules[cy * w + cx] == Cellule::Obstacle {
                    let x = (cx as f64) * TAILLE_CASE;
                    let y = (cy as f64) * TAILLE_CASE;
                    // Ombre portée légère
                    ctx.set_fill_style_str(COULEUR_OBSTACLE_OMBRE);
                    ctx.fill_rect(x + 2.0, y + 4.0, TAILLE_CASE - 2.0, TAILLE_CASE - 2.0);
                    // Corps
                    ctx.set_fill_style_str(COULEUR_OBSTACLE);
                    ctx.fill_rect(x + 1.0, y + 1.0, TAILLE_CASE - 2.0, TAILLE_CASE - 4.0);
                    // Biseau supérieur
                    ctx.set_fill_style_str(COULEUR_OBSTACLE_HAUT);
                    ctx.fill_rect(x + 3.0, y + 3.0, TAILLE_CASE - 6.0, 5.0);
                }
            }
        }
    }

    fn dessiner_ondes(&self, ctx: &CanvasRenderingContext2d) {
        for o in &self.ondes {
            let t = (o.age / o.duree).clamp(0.0, 1.0);
            let alpha = f64::from(1.0 - t) * 0.75;
            let r = 6.0 + o.rayon_max * f64::from(t);
            let couleur = match o.equipe {
                Equipe::A => format!("rgba(232, 93, 42, {alpha:.2})"),
                Equipe::B => format!("rgba(27, 122, 148, {alpha:.2})"),
            };
            ctx.begin_path();
            ctx.set_stroke_style_str(&couleur);
            ctx.set_line_width(3.0 * f64::from(1.0 - t) + 1.0);
            let _ = ctx.arc(o.x, o.y, r, 0.0, TAU);
            ctx.stroke();
        }
    }

    fn dessiner_projectiles(&self, ctx: &CanvasRenderingContext2d, partie: &Match) {
        for proj in partie.projectiles() {
            let px = f64::from(proj.x) * TAILLE_CASE;
            let py = f64::from(proj.y) * TAILLE_CASE;
            match proj.equipe {
                Equipe::A => {
                    // Fléchette losange pour les Solaires
                    let angle = f64::from(proj.vy).atan2(f64::from(proj.vx));
                    let cos = angle.cos();
                    let sin = angle.sin();
                    ctx.begin_path();
                    ctx.move_to(px + cos * 8.0, py + sin * 8.0);
                    ctx.line_to(px - sin * 5.0, py + cos * 5.0);
                    ctx.line_to(px - cos * 6.0, py - sin * 6.0);
                    ctx.line_to(px + sin * 5.0, py - cos * 5.0);
                    ctx.close_path();
                    ctx.set_fill_style_str(COULEUR_A_CLAIRE);
                    ctx.fill();
                    ctx.set_stroke_style_str(COULEUR_A_FONCEE);
                    ctx.set_line_width(1.6);
                    ctx.stroke();
                }
                Equipe::B => {
                    // Goutte-bille annelée pour les Lunaires
                    ctx.begin_path();
                    let _ = ctx.arc(px, py, 6.0, 0.0, TAU);
                    ctx.set_fill_style_str(COULEUR_B_CLAIRE);
                    ctx.fill();
                    ctx.set_stroke_style_str(COULEUR_B_FONCEE);
                    ctx.set_line_width(1.6);
                    ctx.stroke();

                    ctx.begin_path();
                    let _ = ctx.arc(px - 1.5, py - 1.5, 2.0, 0.0, TAU);
                    ctx.set_fill_style_str("#FFFFFF");
                    ctx.fill();
                }
            }
        }
    }

    fn dessiner_joueurs(&self, ctx: &CanvasRenderingContext2d, partie: &Match) {
        let pulsation = (f64::from(partie.tick()) * 0.14).sin() * 2.0;

        for j in partie.joueurs() {
            let px = f64::from(j.x) * TAILLE_CASE;
            let py = f64::from(j.y) * TAILLE_CASE;
            let r = f64::from(RAYON_JOUEUR) * TAILLE_CASE;

            // Ombre au sol
            ctx.begin_path();
            ctx.set_fill_style_str("rgba(25, 28, 40, 0.22)");
            let _ = ctx.arc(px, py + 3.0, r + 1.0, 0.0, TAU);
            ctx.fill();

            // Halo et ligne de visée du joueur humain
            if j.est_humain {
                ctx.begin_path();
                ctx.set_stroke_style_str("#FFFDF7");
                ctx.set_line_width(3.0);
                let _ = ctx.arc(px, py, r + 5.5 + pulsation * 0.4, 0.0, TAU);
                ctx.stroke();

                ctx.begin_path();
                ctx.set_stroke_style_str("rgba(34, 39, 56, 0.55)");
                ctx.set_line_width(1.5);
                let _ = ctx.arc(px, py, r + 7.5 + pulsation * 0.4, 0.0, TAU);
                ctx.stroke();

                // Repère de visée
                let vx = f64::from(j.visee_x);
                let vy = f64::from(j.visee_y);
                ctx.begin_path();
                ctx.set_stroke_style_str("rgba(34, 39, 56, 0.45)");
                ctx.set_line_width(2.0);
                ctx.move_to(px + vx * (r + 8.0), py + vy * (r + 8.0));
                ctx.line_to(px + vx * (r + 22.0), py + vy * (r + 22.0));
                ctx.stroke();
            }

            // Arc de progression du tampon de contact gratuit (visible dès qu'il charge)
            let ratio_tampon = j.ratio_tampon();
            if ratio_tampon > 0.05 {
                ctx.begin_path();
                ctx.set_stroke_style_str("#FFFFFF");
                ctx.set_line_width(3.0);
                let debut = -TAU * 0.25;
                let fin = debut + TAU * f64::from(ratio_tampon);
                let _ = ctx.arc(px, py, r + 3.5, debut, fin);
                ctx.stroke();
            }

            // Canon / buse de peinture orienté selon la visée
            self.dessiner_buse(ctx, j, px, py, r);

            // Châssis distinct par équipe (losange A vs hexagone B)
            match j.equipe {
                Equipe::A => self.dessiner_automate_solaire(ctx, j, px, py, r),
                Equipe::B => self.dessiner_automate_lunaire(ctx, j, px, py, r),
            }

            // Indicateur d'éclaboussure (ralenti temporairement)
            if j.etourdi_ticks > 0 {
                ctx.begin_path();
                ctx.set_stroke_style_str("#FFE66D");
                ctx.set_line_width(2.2);
                let _ = ctx.arc(px, py, r + 4.0, 0.0, TAU);
                ctx.stroke();
            }
        }
    }

    fn dessiner_buse(&self, ctx: &CanvasRenderingContext2d, j: &Joueur, px: f64, py: f64, r: f64) {
        let vx = f64::from(j.visee_x);
        let vy = f64::from(j.visee_y);
        let bout_x = px + vx * (r + 7.0);
        let bout_y = py + vy * (r + 7.0);
        ctx.begin_path();
        ctx.set_stroke_style_str(match j.equipe {
            Equipe::A => COULEUR_A_FONCEE,
            Equipe::B => COULEUR_B_FONCEE,
        });
        ctx.set_line_width(5.0);
        ctx.move_to(px, py);
        ctx.line_to(bout_x, bout_y);
        ctx.stroke();
    }

    fn dessiner_automate_solaire(
        &self,
        ctx: &CanvasRenderingContext2d,
        j: &Joueur,
        px: f64,
        py: f64,
        r: f64,
    ) {
        // Silhouette Losange (◆) — immédiatement reconnaissable même en niveaux de gris
        let ext = r + 2.5;
        ctx.begin_path();
        ctx.move_to(px, py - ext);
        ctx.line_to(px + ext, py);
        ctx.line_to(px, py + ext);
        ctx.line_to(px - ext, py);
        ctx.close_path();
        ctx.set_fill_style_str(if j.est_humain {
            COULEUR_A_CLAIRE
        } else {
            COULEUR_A
        });
        ctx.fill();
        ctx.set_stroke_style_str(COULEUR_A_FONCEE);
        ctx.set_line_width(2.2);
        ctx.stroke();

        // Emblème intérieur blanc en petit losange
        let int = r * 0.42;
        ctx.begin_path();
        ctx.move_to(px, py - int);
        ctx.line_to(px + int, py);
        ctx.line_to(px, py + int);
        ctx.line_to(px - int, py);
        ctx.close_path();
        ctx.set_fill_style_str("#FFFDF7");
        ctx.fill();
    }

    fn dessiner_automate_lunaire(
        &self,
        ctx: &CanvasRenderingContext2d,
        j: &Joueur,
        px: f64,
        py: f64,
        r: f64,
    ) {
        // Silhouette Hexagone arrondi (⬡) — contraste géométrique fort avec le losange
        let ext = r + 1.5;
        ctx.begin_path();
        for i in 0..6 {
            let a = (i as f64) * (TAU / 6.0);
            let x = px + a.cos() * ext;
            let y = py + a.sin() * ext;
            if i == 0 {
                ctx.move_to(x, y);
            } else {
                ctx.line_to(x, y);
            }
        }
        ctx.close_path();
        ctx.set_fill_style_str(if j.est_humain {
            COULEUR_B_CLAIRE
        } else {
            COULEUR_B
        });
        ctx.fill();
        ctx.set_stroke_style_str(COULEUR_B_FONCEE);
        ctx.set_line_width(2.2);
        ctx.stroke();

        // Emblème intérieur rond blanc
        ctx.begin_path();
        let _ = ctx.arc(px, py, r * 0.36, 0.0, TAU);
        ctx.set_fill_style_str("#FFFDF7");
        ctx.fill();
    }

    fn dessiner_particules(&self, ctx: &CanvasRenderingContext2d) {
        for p in &self.particules {
            let t = (p.age / p.duree).clamp(0.0, 1.0);
            let rayon = p.taille * f64::from(1.0 - t * 0.65);
            if rayon < 0.8 {
                continue;
            }
            ctx.begin_path();
            ctx.set_fill_style_str(match p.equipe {
                Equipe::A => COULEUR_A_CLAIRE,
                Equipe::B => COULEUR_B_CLAIRE,
            });
            let _ = ctx.arc(p.x, p.y, rayon, 0.0, TAU);
            ctx.fill();
        }
    }

    fn ajouter_onde(&mut self, gx: f32, gy: f32, equipe: Equipe, rayon_max: f64, duree: f32) {
        if self.ondes.len() >= MAX_ONDES {
            self.ondes.remove(0);
        }
        self.ondes.push(Onde {
            x: f64::from(gx) * TAILLE_CASE,
            y: f64::from(gy) * TAILLE_CASE,
            equipe,
            rayon_max,
            age: 0.0,
            duree,
        });
    }

    fn ajouter_particules(
        &mut self,
        gx: f32,
        gy: f32,
        equipe: Equipe,
        nombre: usize,
        vitesse: f64,
    ) {
        let px = f64::from(gx) * TAILLE_CASE;
        let py = f64::from(gy) * TAILLE_CASE;
        for _ in 0..nombre {
            if self.particules.len() >= MAX_PARTICULES {
                self.particules.remove(0);
            }
            let angle = self.aleatoire_01() * TAU;
            let mag = (0.35 + self.aleatoire_01() * 0.65) * vitesse;
            let taille = 2.5 + self.aleatoire_01() * 3.0;
            let duree = 0.25 + (self.aleatoire_01() as f32) * 0.18;
            self.particules.push(Particule {
                x: px,
                y: py,
                vx: angle.cos() * mag,
                vy: angle.sin() * mag,
                equipe,
                taille,
                age: 0.0,
                duree,
            });
        }
    }

    fn aleatoire_01(&mut self) -> f64 {
        // Xorshift32 purement cosmétique (n'affecte jamais la simulation)
        let mut x = self.graine_fx;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.graine_fx = x;
        f64::from(x) / f64::from(u32::MAX)
    }
}
