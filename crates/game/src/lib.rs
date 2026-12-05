//! Règles du match à la peinture, en Rust pur et sans affichage (partie 6).
//!
//! Univers original : « L'Atelier des Sceaux » — deux guildes d'automates peintres
//! (Équipe A : Solaires / Losanges ; Équipe B : Lunaires / Hexagones) s'affrontent
//! pendant 90 secondes pour couvrir la table d'atelier de leur motif.
//!
//! # Équilibrage intégré
//! - Plafond de munitions utilisables par match ([`PLAFOND_MUNITIONS_MATCH`]) afin qu'un
//!   élève très en avance n'écrase pas la partie.
//! - Action gratuite à 0 munition (« tampon de contact ») : se déplacer sur une case
//!   neutre ou adverse la capture lentement sans consommer de munition.

mod bot;
pub mod grille;
pub mod rng;

use bot::{MemoireBot, decider_commande_bot};
pub use grille::{Cellule, Grille, HAUTEUR_GRILLE, LARGEUR_GRILLE, Score};
pub use rng::Generateur;
use shared::Equipe;

/// Fréquence fixe de simulation (60 pas par seconde).
pub const TICKS_PAR_SECONDE: u32 = 60;
/// Durée réglementaire d'un match en secondes.
pub const DUREE_MATCH_SECONDES: u32 = 90;
/// Nombre total de pas de simulation d'un match complet (`5400` ticks = 90 s).
pub const TICKS_MATCH: u32 = TICKS_PAR_SECONDE * DUREE_MATCH_SECONDES;
/// Pas de temps fixe d'un tick en secondes.
pub const PAS_SECONDES: f32 = 1.0 / (TICKS_PAR_SECONDE as f32);

/// Nombre maximal de munitions qu'un élève peut engager dans un seul match.
///
/// Proposé à l'équipe pour l'équilibrage : récompense la régularité sans permettre
/// d'écraser une partie avec un stock cumulé de 300 munitions.
pub const PLAFOND_MUNITIONS_MATCH: u32 = 60;

/// Munitions attribuées à chaque bot par défaut pour équilibrer la partie.
pub const MUNITIONS_BOT_DEFAUT: u32 = 30;

/// Nombre de joueurs par équipe par défaut (3 contre 3).
pub const JOUEURS_PAR_EQUIPE_DEFAUT: usize = 3;

/// Rayon physique d'un automate sur la grille (en cases).
pub const RAYON_JOUEUR: f32 = 0.36;

/// Vitesse de déplacement nominale (cases par seconde).
const VITESSE_JOUEUR: f32 = 4.4;
/// Multiplicateur de vitesse lorsqu'un joueur vient d'être éclaboussé.
const FACTEUR_RALENTISSEMENT: f32 = 0.38;
/// Durée du ralentissement après un impact direct (en ticks ≈ 0,6 s).
const TICKS_RALENTISSEMENT: u16 = 36;

/// Temps de recharge minimal entre deux tirs (en ticks ≈ 0,28 s).
const TICKS_RECHARGE_TIR: u16 = 17;
/// Vitesse d'un projectile (cases par seconde).
const VITESSE_PROJECTILE: f32 = 12.5;
/// Portée maximale d'un projectile (en cases).
const PORTEE_PROJECTILE: f32 = 5.6;
/// Rayon de collision d'un projectile avec un joueur.
const RAYON_IMPACT_JOUEUR: f32 = 0.52;

/// Ticks nécessaires pour capturer la case sous ses pieds à 0 munition (≈ 0,47 s).
const TICKS_TAMPON_CONTACT: u16 = 28;

/// Configuration d'un match avant son démarrage.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ConfigMatch {
    /// Graine du générateur déterministe.
    pub graine: u64,
    /// Équipe du joueur humain.
    pub equipe_joueur: Equipe,
    /// Solde disponible de l'élève (sera plafonné par `plafond_munitions`).
    pub munitions_joueur: u32,
    /// Nombre maximum de munitions autorisées pour ce match.
    pub plafond_munitions: u32,
    /// Nombre de participants dans CHAQUE équipe (1 humain + alliés vs bots adverses).
    pub joueurs_par_equipe: usize,
    /// Munitions de départ attribuées aux bots.
    pub munitions_bots: u32,
}

impl Default for ConfigMatch {
    fn default() -> Self {
        Self {
            graine: 1,
            equipe_joueur: Equipe::A,
            munitions_joueur: 40,
            plafond_munitions: PLAFOND_MUNITIONS_MATCH,
            joueurs_par_equipe: JOUEURS_PAR_EQUIPE_DEFAUT,
            munitions_bots: MUNITIONS_BOT_DEFAUT,
        }
    }
}

/// Commande transmise par un joueur (humain ou bot) à chaque tick.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Commande {
    /// Direction horizontale de déplacement (`-1.0..=1.0`).
    pub deplacement_x: f32,
    /// Direction verticale de déplacement (`-1.0..=1.0`).
    pub deplacement_y: f32,
    /// Direction horizontale de visée.
    pub visee_x: f32,
    /// Direction verticale de visée.
    pub visee_y: f32,
    /// Demande de tir (consomme 1 munition si disponible).
    pub tirer: bool,
}

/// État global du match.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EtatMatch {
    EnCours,
    Termine {
        /// `None` en cas d'égalité parfaite.
        vainqueur: Option<Equipe>,
    },
}

/// Automate présent dans l'arène (humain ou bot).
#[derive(Debug, Clone, PartialEq)]
pub struct Joueur {
    pub id: usize,
    pub equipe: Equipe,
    pub est_humain: bool,
    pub x: f32,
    pub y: f32,
    pub visee_x: f32,
    pub visee_y: f32,
    pub munitions: u32,
    pub munitions_initiales: u32,
    pub munitions_depensees: u32,
    pub cases_tamponnees: u32,
    pub recharge_tir: u16,
    pub etourdi_ticks: u16,
    /// Progression (`0..TICKS_TAMPON_CONTACT`) de la capture lente au contact.
    pub progres_tampon: u16,
}

impl Joueur {
    /// Progression normalisée (`0.0..=1.0`) du tampon de contact gratuit.
    pub fn ratio_tampon(&self) -> f32 {
        (self.progres_tampon as f32 / TICKS_TAMPON_CONTACT as f32).clamp(0.0, 1.0)
    }
}

/// Goutte / fléchette de pigment en vol.
#[derive(Debug, Clone, PartialEq)]
pub struct Projectile {
    pub tireur_id: usize,
    pub equipe: Equipe,
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub distance_parcourue: f32,
    pub distance_max: f32,
}

/// Événement visuel/sonore léger émis pendant un tick (consommé par l'affichage).
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum EvenementMatch {
    Tir {
        x: f32,
        y: f32,
        equipe: Equipe,
    },
    Eclaboussure {
        x: f32,
        y: f32,
        equipe: Equipe,
        grande: bool,
    },
    Tampon {
        x: f32,
        y: f32,
        equipe: Equipe,
    },
    ImpactJoueur {
        x: f32,
        y: f32,
        equipe: Equipe,
    },
}

/// État complet et autonome d'un match à la peinture.
#[derive(Debug, Clone, PartialEq)]
pub struct Match {
    grille: Grille,
    joueurs: Vec<Joueur>,
    memoires_bots: Vec<Option<MemoireBot>>,
    projectiles: Vec<Projectile>,
    evenements: Vec<EvenementMatch>,
    rng: Generateur,
    tick: u32,
    etat: EtatMatch,
    graine: u64,
}

impl Match {
    /// Initialise un nouveau match équilibré avec un nombre égal de joueurs par équipe.
    pub fn nouveau(config: ConfigMatch) -> Self {
        let mut grille = Grille::atelier_defaut();
        let par_equipe = config.joueurs_par_equipe.clamp(1, 4);
        let munitions_humain = config.munitions_joueur.min(config.plafond_munitions);
        let munitions_bots = config.munitions_bots.min(config.plafond_munitions);

        let positions_a = points_depart(Equipe::A, par_equipe);
        let positions_b = points_depart(Equipe::B, par_equipe);

        let mut joueurs = Vec::with_capacity(par_equipe * 2);
        let mut memoires_bots = Vec::with_capacity(par_equipe * 2);

        // Place le joueur humain en indice 0 dans son équipe
        let (pos_humain, dir_humain) = match config.equipe_joueur {
            Equipe::A => (positions_a[0], (1.0, 0.0)),
            Equipe::B => (positions_b[0], (-1.0, 0.0)),
        };
        joueurs.push(Joueur {
            id: 0,
            equipe: config.equipe_joueur,
            est_humain: true,
            x: pos_humain.0,
            y: pos_humain.1,
            visee_x: dir_humain.0,
            visee_y: dir_humain.1,
            munitions: munitions_humain,
            munitions_initiales: munitions_humain,
            munitions_depensees: 0,
            cases_tamponnees: 0,
            recharge_tir: 0,
            etourdi_ticks: 0,
            progres_tampon: 0,
        });
        memoires_bots.push(None);

        // Ajoute les coéquipiers bots
        let (pos_allies, dir_allies) = match config.equipe_joueur {
            Equipe::A => (&positions_a[1..], (1.0, 0.0)),
            Equipe::B => (&positions_b[1..], (-1.0, 0.0)),
        };
        for &(x, y) in pos_allies {
            let id = joueurs.len();
            joueurs.push(Joueur {
                id,
                equipe: config.equipe_joueur,
                est_humain: false,
                x,
                y,
                visee_x: dir_allies.0,
                visee_y: dir_allies.1,
                munitions: munitions_bots,
                munitions_initiales: munitions_bots,
                munitions_depensees: 0,
                cases_tamponnees: 0,
                recharge_tir: 0,
                etourdi_ticks: 0,
                progres_tampon: 0,
            });
            memoires_bots.push(Some(MemoireBot::nouvelle(x, y)));
        }

        // Ajoute les bots adverses (exactement `par_equipe` joueurs)
        let equipe_adverse = autre_equipe(config.equipe_joueur);
        let (pos_adverses, dir_adverses) = match equipe_adverse {
            Equipe::A => (&positions_a[..], (1.0, 0.0)),
            Equipe::B => (&positions_b[..], (-1.0, 0.0)),
        };
        for &(x, y) in pos_adverses {
            let id = joueurs.len();
            joueurs.push(Joueur {
                id,
                equipe: equipe_adverse,
                est_humain: false,
                x,
                y,
                visee_x: dir_adverses.0,
                visee_y: dir_adverses.1,
                munitions: munitions_bots,
                munitions_initiales: munitions_bots,
                munitions_depensees: 0,
                cases_tamponnees: 0,
                recharge_tir: 0,
                etourdi_ticks: 0,
                progres_tampon: 0,
            });
            memoires_bots.push(Some(MemoireBot::nouvelle(x, y)));
        }

        // Peint la case de départ sous chaque joueur (score initial parfaitement égal)
        for j in &joueurs {
            if let Some((cx, cy)) = grille.vers_case(j.x, j.y) {
                grille.peindre_case(cx, cy, j.equipe);
            }
        }

        Self {
            grille,
            joueurs,
            memoires_bots,
            projectiles: Vec::new(),
            evenements: Vec::new(),
            rng: Generateur::nouveau(config.graine),
            tick: 0,
            etat: EtatMatch::EnCours,
            graine: config.graine,
        }
    }

    pub fn graine(&self) -> u64 {
        self.graine
    }

    pub fn grille(&self) -> &Grille {
        &self.grille
    }

    pub fn joueurs(&self) -> &[Joueur] {
        &self.joueurs
    }

    pub fn joueur_humain(&self) -> &Joueur {
        &self.joueurs[0]
    }

    pub fn projectiles(&self) -> &[Projectile] {
        &self.projectiles
    }

    pub fn etat(&self) -> EtatMatch {
        self.etat
    }

    pub fn est_termine(&self) -> bool {
        matches!(self.etat, EtatMatch::Termine { .. })
    }

    pub fn tick(&self) -> u32 {
        self.tick
    }

    pub fn temps_restant_secondes(&self) -> f32 {
        let restants = TICKS_MATCH.saturating_sub(self.tick);
        restants as f32 / TICKS_PAR_SECONDE as f32
    }

    pub fn score(&self) -> Score {
        self.grille.calculer_score()
    }

    /// Nombre exact de munitions réellement consommées par l'élève humain.
    pub fn munitions_depensees_joueur(&self) -> u32 {
        self.joueurs[0].munitions_depensees
    }

    /// Récupère et vide les événements visuels générés depuis le dernier appel.
    pub fn vider_evenements(&mut self) -> Vec<EvenementMatch> {
        std::mem::take(&mut self.evenements)
    }

    /// Avance la simulation d'un pas fixe (`1/60` s).
    /// Ne fait rien si le match est déjà terminé.
    pub fn avancer(&mut self, commande_joueur: Commande) {
        if self.est_termine() {
            return;
        }

        // 1. Collecte des commandes (humain + bots)
        let mut commandes = Vec::with_capacity(self.joueurs.len());
        commandes.push(nettoyer_commande(commande_joueur));

        for idx in 1..self.joueurs.len() {
            let cmd = if let Some(mut mem) = self.memoires_bots[idx] {
                let c =
                    decider_commande_bot(idx, &self.joueurs, &self.grille, &mut mem, &mut self.rng);
                self.memoires_bots[idx] = Some(mem);
                nettoyer_commande(c)
            } else {
                Commande::default()
            };
            commandes.push(cmd);
        }

        // 2. Déplacements, visée, tampon de contact gratuit et tirs
        for (idx, cmd) in commandes.iter().enumerate() {
            self.appliquer_commande_joueur(idx, *cmd);
        }

        // 3. Avancement des projectiles et impacts
        self.avancer_projectiles();

        // 4. Horloge et détection de fin de match
        self.tick += 1;
        if self.tick >= TICKS_MATCH {
            let score = self.grille.calculer_score();
            let vainqueur = if score.equipe_a > score.equipe_b {
                Some(Equipe::A)
            } else if score.equipe_b > score.equipe_a {
                Some(Equipe::B)
            } else {
                None
            };
            self.etat = EtatMatch::Termine { vainqueur };
        }
    }

    fn appliquer_commande_joueur(&mut self, idx: usize, cmd: Commande) {
        let j = &mut self.joueurs[idx];

        if j.recharge_tir > 0 {
            j.recharge_tir -= 1;
        }
        if j.etourdi_ticks > 0 {
            j.etourdi_ticks -= 1;
        }

        // Mise à jour de la direction de visée
        let norm_visee = (cmd.visee_x * cmd.visee_x + cmd.visee_y * cmd.visee_y).sqrt();
        if norm_visee > 0.1 {
            j.visee_x = cmd.visee_x / norm_visee;
            j.visee_y = cmd.visee_y / norm_visee;
        } else {
            let norm_depl = (cmd.deplacement_x * cmd.deplacement_x
                + cmd.deplacement_y * cmd.deplacement_y)
                .sqrt();
            if norm_depl > 0.1 {
                j.visee_x = cmd.deplacement_x / norm_depl;
                j.visee_y = cmd.deplacement_y / norm_depl;
            }
        }

        // Déplacement avec glissement contre les obstacles
        let facteur = if j.etourdi_ticks > 0 {
            FACTEUR_RALENTISSEMENT
        } else {
            1.0
        };
        let vitesse = VITESSE_JOUEUR * facteur * PAS_SECONDES;
        let (nx, ny) = self.grille.deplacer_avec_glissement(
            j.x,
            j.y,
            cmd.deplacement_x * vitesse,
            cmd.deplacement_y * vitesse,
            RAYON_JOUEUR,
        );
        let en_mouvement = ((nx - j.x).powi(2) + (ny - j.y).powi(2)) > 1e-6;
        j.x = nx;
        j.y = ny;

        // Action gratuite à 0 munition (et toujours active) : tampon de contact lent
        let equipe = j.equipe;
        let x = j.x;
        let y = j.y;
        if let Some((cx, cy)) = self.grille.vers_case(x, y) {
            let deja_conquise =
                matches!(self.grille.case(cx, cy), Some(Cellule::Sol(Some(eq))) if eq == equipe);
            if !deja_conquise {
                // Légèrement plus rapide quand le joueur se déplace activement
                let increment = if en_mouvement { 2 } else { 1 };
                j.progres_tampon = j.progres_tampon.saturating_add(increment);
                if j.progres_tampon >= TICKS_TAMPON_CONTACT {
                    j.progres_tampon = 0;
                    if self.grille.peindre_case(cx, cy, equipe) {
                        j.cases_tamponnees += 1;
                        self.evenements.push(EvenementMatch::Tampon {
                            x: cx as f32 + 0.5,
                            y: cy as f32 + 0.5,
                            equipe,
                        });
                    }
                }
            } else {
                j.progres_tampon = 0;
            }
        }

        // Tir : strictement impossible sans munition !
        if cmd.tirer && j.munitions > 0 && j.recharge_tir == 0 && j.etourdi_ticks == 0 {
            j.munitions -= 1;
            j.munitions_depensees += 1;
            j.recharge_tir = TICKS_RECHARGE_TIR;

            let dir_x = j.visee_x;
            let dir_y = j.visee_y;
            let depart_x = j.x + dir_x * (RAYON_JOUEUR + 0.15);
            let depart_y = j.y + dir_y * (RAYON_JOUEUR + 0.15);

            self.projectiles.push(Projectile {
                tireur_id: j.id,
                equipe,
                x: depart_x,
                y: depart_y,
                vx: dir_x * VITESSE_PROJECTILE,
                vy: dir_y * VITESSE_PROJECTILE,
                distance_parcourue: 0.0,
                distance_max: PORTEE_PROJECTILE,
            });
            self.evenements.push(EvenementMatch::Tir {
                x: depart_x,
                y: depart_y,
                equipe,
            });
        }
    }

    fn avancer_projectiles(&mut self) {
        let mut restants = Vec::with_capacity(self.projectiles.len());

        for mut proj in std::mem::take(&mut self.projectiles) {
            let pas_x = proj.vx * PAS_SECONDES;
            let pas_y = proj.vy * PAS_SECONDES;
            let dist_pas = (pas_x * pas_x + pas_y * pas_y).sqrt();

            proj.x += pas_x;
            proj.y += pas_y;
            proj.distance_parcourue += dist_pas;

            // Vérifie mur / obstacle
            let case_valide = self
                .grille
                .vers_case(proj.x, proj.y)
                .is_some_and(|(cx, cy)| self.grille.est_case_libre(cx, cy));

            if !case_valide {
                // Éclaboussure juste avant l'obstacle
                let impact_x = proj.x - pas_x;
                let impact_y = proj.y - pas_y;
                self.grille.peindre_croix(impact_x, impact_y, proj.equipe);
                self.evenements.push(EvenementMatch::Eclaboussure {
                    x: impact_x,
                    y: impact_y,
                    equipe: proj.equipe,
                    grande: true,
                });
                continue;
            }

            // Trace légère de peinture au survol
            if let Some((cx, cy)) = self.grille.vers_case(proj.x, proj.y) {
                self.grille.peindre_case(cx, cy, proj.equipe);
            }

            // Vérifie impact sur un adversaire
            let mut touche_adversaire = false;
            for j in &mut self.joueurs {
                if j.equipe == proj.equipe {
                    continue;
                }
                let d2 = (j.x - proj.x).powi(2) + (j.y - proj.y).powi(2);
                if d2 <= RAYON_IMPACT_JOUEUR * RAYON_IMPACT_JOUEUR {
                    j.etourdi_ticks = TICKS_RALENTISSEMENT;
                    // Léger recul non violent
                    let (nx, ny) = self.grille.deplacer_avec_glissement(
                        j.x,
                        j.y,
                        pas_x * 1.4,
                        pas_y * 1.4,
                        RAYON_JOUEUR,
                    );
                    j.x = nx;
                    j.y = ny;
                    touche_adversaire = true;
                    self.evenements.push(EvenementMatch::ImpactJoueur {
                        x: j.x,
                        y: j.y,
                        equipe: proj.equipe,
                    });
                    break;
                }
            }

            if touche_adversaire || proj.distance_parcourue >= proj.distance_max {
                self.grille.peindre_croix(proj.x, proj.y, proj.equipe);
                self.evenements.push(EvenementMatch::Eclaboussure {
                    x: proj.x,
                    y: proj.y,
                    equipe: proj.equipe,
                    grande: true,
                });
                continue;
            }

            restants.push(proj);
        }

        self.projectiles = restants;
    }
}

/// Retourne l'équipe opposée.
pub fn autre_equipe(equipe: Equipe) -> Equipe {
    match equipe {
        Equipe::A => Equipe::B,
        Equipe::B => Equipe::A,
    }
}

fn points_depart(equipe: Equipe, nombre: usize) -> Vec<(f32, f32)> {
    let x = match equipe {
        Equipe::A => 2.5,
        Equipe::B => LARGEUR_GRILLE as f32 - 2.5,
    };
    let hauteur = HAUTEUR_GRILLE as f32;
    (0..nombre)
        .map(|i| {
            let y = hauteur * ((i as f32 + 1.0) / (nombre as f32 + 1.0));
            (x, y)
        })
        .collect()
}

fn nettoyer_commande(cmd: Commande) -> Commande {
    let dx = sanitiser_f32(cmd.deplacement_x);
    let dy = sanitiser_f32(cmd.deplacement_y);
    let norm = (dx * dx + dy * dy).sqrt();
    let (deplacement_x, deplacement_y) = if norm > 1.0 {
        (dx / norm, dy / norm)
    } else {
        (dx, dy)
    };
    Commande {
        deplacement_x,
        deplacement_y,
        visee_x: sanitiser_f32(cmd.visee_x),
        visee_y: sanitiser_f32(cmd.visee_y),
        tirer: cmd.tirer,
    }
}

fn sanitiser_f32(v: f32) -> f32 {
    if v.is_finite() { v } else { 0.0 }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nombre_egal_de_joueurs_par_equipe() {
        for n in 1..=4 {
            let m = Match::nouveau(ConfigMatch {
                joueurs_par_equipe: n,
                equipe_joueur: Equipe::B,
                ..Default::default()
            });
            let nb_a = m.joueurs().iter().filter(|j| j.equipe == Equipe::A).count();
            let nb_b = m.joueurs().iter().filter(|j| j.equipe == Equipe::B).count();
            assert_eq!(nb_a, n);
            assert_eq!(nb_b, n);
            assert!(m.joueur_humain().est_humain);
            assert_eq!(m.joueur_humain().equipe, Equipe::B);
            // Score de départ parfaitement égal
            let s = m.score();
            assert_eq!(s.equipe_a, n as u32);
            assert_eq!(s.equipe_b, n as u32);
        }
    }

    #[test]
    fn match_dure_90_secondes() {
        let mut m = Match::nouveau(ConfigMatch::default());
        assert!((m.temps_restant_secondes() - 90.0).abs() < 1e-4);
        assert!(!m.est_termine());

        for _ in 0..(TICKS_MATCH - 1) {
            m.avancer(Commande::default());
            assert!(!m.est_termine());
        }

        m.avancer(Commande::default());
        assert!(m.est_termine());
        assert_eq!(m.temps_restant_secondes(), 0.0);

        // Avancer après la fin ne modifie plus l'état
        let etat_final = m.clone();
        m.avancer(Commande {
            deplacement_x: 1.0,
            tirer: true,
            ..Default::default()
        });
        assert_eq!(m, etat_final);
    }

    #[test]
    fn meme_graine_et_memes_commandes_meme_resultat() {
        let cfg = ConfigMatch {
            graine: 20_261_205,
            munitions_joueur: 25,
            ..Default::default()
        };
        let mut m1 = Match::nouveau(cfg);
        let mut m2 = Match::nouveau(cfg);

        for tick in 0..TICKS_MATCH {
            let cmd = Commande {
                deplacement_x: if (tick / 120) % 2 == 0 { 1.0 } else { -0.5 },
                deplacement_y: if (tick / 90) % 2 == 0 { 0.6 } else { -0.6 },
                visee_x: 1.0,
                visee_y: ((tick % 60) as f32 - 30.0) / 30.0,
                tirer: tick % 45 == 0,
            };
            m1.avancer(cmd);
            m2.avancer(cmd);
        }

        assert!(m1.est_termine());
        assert_eq!(m1.etat(), m2.etat());
        assert_eq!(m1.score(), m2.score());
        assert_eq!(m1.grille(), m2.grille());
        assert_eq!(m1.joueurs(), m2.joueurs());
        assert_eq!(
            m1.munitions_depensees_joueur(),
            m2.munitions_depensees_joueur()
        );
    }

    #[test]
    fn graine_differente_produit_deroulement_different() {
        let mut m1 = Match::nouveau(ConfigMatch {
            graine: 1,
            ..Default::default()
        });
        let mut m2 = Match::nouveau(ConfigMatch {
            graine: 9999,
            ..Default::default()
        });

        for _ in 0..300 {
            m1.avancer(Commande::default());
            m2.avancer(Commande::default());
        }

        assert_ne!(m1.joueurs(), m2.joueurs());
    }

    #[test]
    fn impossible_de_tirer_sans_munition() {
        let mut m = Match::nouveau(ConfigMatch {
            graine: 7,
            munitions_joueur: 0,
            munitions_bots: 0,
            joueurs_par_equipe: 1,
            ..Default::default()
        });

        for _ in 0..120 {
            m.avancer(Commande {
                deplacement_x: 1.0,
                visee_x: 1.0,
                tirer: true,
                ..Default::default()
            });
            assert!(m.projectiles().is_empty());
        }
        assert_eq!(m.munitions_depensees_joueur(), 0);
        assert_eq!(m.joueur_humain().munitions, 0);
    }

    #[test]
    fn tir_consomme_exactement_le_stock_disponible() {
        let mut m = Match::nouveau(ConfigMatch {
            graine: 11,
            munitions_joueur: 3,
            munitions_bots: 0,
            joueurs_par_equipe: 1,
            ..Default::default()
        });

        for _ in 0..200 {
            m.avancer(Commande {
                visee_x: 1.0,
                tirer: true,
                ..Default::default()
            });
        }

        assert_eq!(m.joueur_humain().munitions, 0);
        assert_eq!(m.munitions_depensees_joueur(), 3);
    }

    #[test]
    fn plafond_de_munitions_applique() {
        let m = Match::nouveau(ConfigMatch {
            munitions_joueur: 300,
            plafond_munitions: PLAFOND_MUNITIONS_MATCH,
            ..Default::default()
        });
        assert_eq!(m.joueur_humain().munitions, PLAFOND_MUNITIONS_MATCH);
        assert_eq!(
            m.joueur_humain().munitions_initiales,
            PLAFOND_MUNITIONS_MATCH
        );
    }

    #[test]
    fn action_a_zero_munition_capture_lentement_au_contact() {
        let mut m = Match::nouveau(ConfigMatch {
            graine: 3,
            munitions_joueur: 0,
            munitions_bots: 0,
            joueurs_par_equipe: 1,
            ..Default::default()
        });
        let score_initial = m.score().equipe_a;

        // Se déplace vers la droite sans munition pendant 3 secondes
        for _ in 0..180 {
            m.avancer(Commande {
                deplacement_x: 1.0,
                ..Default::default()
            });
        }

        assert_eq!(m.munitions_depensees_joueur(), 0);
        assert!(m.joueur_humain().cases_tamponnees > 0);
        assert!(m.score().equipe_a > score_initial);
    }

    #[test]
    fn bots_participent_activement_sans_depasser_leurs_munitions() {
        let mut m = Match::nouveau(ConfigMatch {
            graine: 777,
            munitions_joueur: 0,
            munitions_bots: 20,
            joueurs_par_equipe: 3,
            ..Default::default()
        });

        for _ in 0..1800 {
            m.avancer(Commande::default());
        }

        let score = m.score();
        assert!(score.equipe_a > 10, "les bots alliés doivent peindre");
        assert!(score.equipe_b > 10, "les bots adverses doivent peindre");

        for j in m.joueurs() {
            assert!(j.munitions <= j.munitions_initiales);
            assert_eq!(j.munitions + j.munitions_depensees, j.munitions_initiales);
            assert!(m.grille().est_position_valide(j.x, j.y, RAYON_JOUEUR));
        }
    }
}
