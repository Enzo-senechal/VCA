//! Comportement simple et déterministe des bots.

use crate::grille::{Cellule, Grille};
use crate::rng::Generateur;
use crate::{Commande, Joueur, RAYON_JOUEUR};

/// État interne léger d'un bot (cible de patrouille et minuterie de changement).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MemoireBot {
    pub cible_x: f32,
    pub cible_y: f32,
    pub ticks_avant_reciblage: u16,
}

impl MemoireBot {
    pub fn nouvelle(x: f32, y: f32) -> Self {
        Self {
            cible_x: x,
            cible_y: y,
            ticks_avant_reciblage: 0,
        }
    }
}

/// Calcule la commande d'un bot pour le tick courant.
///
/// Principes :
/// - Cherche une case non peinte par son équipe (priorité aux cases neutres ou adverses proches).
/// - S'écarte légèrement des coéquipiers trop proches pour couvrir plus de terrain.
/// - Tire quand il possède des munitions, qu'une cible (case adverse/neutre ou adversaire)
///   est à portée et que la ligne de tir n'est pas bloquée juste devant lui.
/// - Sans munition, continue d'explorer pour tamponner le sol au contact.
pub fn decider_commande_bot(
    bot_idx: usize,
    joueurs: &[Joueur],
    grille: &Grille,
    memoire: &mut MemoireBot,
    rng: &mut Generateur,
) -> Commande {
    let moi = &joueurs[bot_idx];

    let dist_cible_carre = (memoire.cible_x - moi.x).powi(2) + (memoire.cible_y - moi.y).powi(2);

    if memoire.ticks_avant_reciblage == 0 || dist_cible_carre < 0.75 {
        let (cx, cy) = choisir_cible(moi, grille, rng);
        memoire.cible_x = cx;
        memoire.cible_y = cy;
        memoire.ticks_avant_reciblage = 45 + (rng.entre_usize(45) as u16);
    } else {
        memoire.ticks_avant_reciblage -= 1;
    }

    // Vecteur vers la cible
    let mut vx = memoire.cible_x - moi.x;
    let mut vy = memoire.cible_y - moi.y;
    let norm = (vx * vx + vy * vy).sqrt();
    if norm > 1e-4 {
        vx /= norm;
        vy /= norm;
    }

    // Légère répulsion entre alliés pour éviter les paquets
    for (idx, autre) in joueurs.iter().enumerate() {
        if idx == bot_idx || autre.equipe != moi.equipe {
            continue;
        }
        let dx = moi.x - autre.x;
        let dy = moi.y - autre.y;
        let d2 = dx * dx + dy * dy;
        if d2 > 1e-4 && d2 < 4.5 {
            let d = d2.sqrt();
            let force = (2.15 - d).max(0.0) * 0.45;
            vx += (dx / d) * force;
            vy += (dy / d) * force;
        }
    }

    // Contournement simple si un obstacle bloque juste devant
    let sonde_x = moi.x + vx * 0.75;
    let sonde_y = moi.y + vy * 0.75;
    if !grille.est_position_valide(sonde_x, sonde_y, RAYON_JOUEUR) {
        // Tourne à 90° selon un sens déterministe basé sur l'identifiant du bot
        let (px, py) = if bot_idx.is_multiple_of(2) {
            (-vy, vx)
        } else {
            (vy, -vx)
        };
        vx = px;
        vy = py;
        memoire.ticks_avant_reciblage = memoire.ticks_avant_reciblage.min(10);
    }

    let (depl_x, depl_y) = normaliser(vx, vy);

    // Choix de visée et décision de tir
    let mut visee_x = depl_x;
    let mut visee_y = depl_y;
    let mut tirer = false;

    if moi.munitions > 0 && moi.recharge_tir == 0 && moi.etourdi_ticks == 0 {
        // 1. Cherche un adversaire proche à éclabousser
        if let Some((ex, ey)) = adversaire_a_portee(moi, joueurs, 5.2) {
            let (ax, ay) = normaliser(ex - moi.x, ey - moi.y);
            if ligne_libre_courte(moi.x, moi.y, ax, ay, grille) {
                visee_x = ax;
                visee_y = ay;
                tirer = rng.flottant_01() < 0.35;
            }
        }

        // 2. Sinon, vise une zone non conquise dans la direction de la cible
        if !tirer {
            let dist_cible =
                ((memoire.cible_x - moi.x).powi(2) + (memoire.cible_y - moi.y).powi(2)).sqrt();
            if (1.4..=5.4).contains(&dist_cible) {
                let (ax, ay) = normaliser(memoire.cible_x - moi.x, memoire.cible_y - moi.y);
                if ligne_libre_courte(moi.x, moi.y, ax, ay, grille) {
                    visee_x = ax;
                    visee_y = ay;
                    // Tire par rafales espacées pour garder des munitions tout au long du match
                    tirer = rng.flottant_01() < 0.08;
                }
            }
        }
    }

    Commande {
        deplacement_x: depl_x,
        deplacement_y: depl_y,
        visee_x,
        visee_y,
        tirer,
    }
}

fn choisir_cible(moi: &Joueur, grille: &Grille, rng: &mut Generateur) -> (f32, f32) {
    let mut meilleure: Option<(f32, f32, f32)> = None;

    // Échantillonne 14 cases libres et choisit la plus intéressante (non peinte par l'équipe et proche)
    for _ in 0..14 {
        let cx = rng.entre_usize(grille.largeur());
        let cy = rng.entre_usize(grille.hauteur());
        let Some(Cellule::Sol(proprio)) = grille.case(cx, cy) else {
            continue;
        };
        let tx = cx as f32 + 0.5;
        let ty = cy as f32 + 0.5;
        let dist = ((tx - moi.x).powi(2) + (ty - moi.y).powi(2)).sqrt();

        // Score plus faible = plus prioritaire
        let penalite = match proprio {
            None => 0.0,
            Some(eq) if eq != moi.equipe => -1.5, // Reprendre une case adverse est très rentable
            Some(_) => 9.0,
        };
        let score = dist + penalite;
        if meilleure.is_none_or(|(_, _, s)| score < s) {
            meilleure = Some((tx, ty, score));
        }
    }

    match meilleure {
        Some((x, y, _)) => (x, y),
        None => (grille.largeur() as f32 * 0.5, grille.hauteur() as f32 * 0.5),
    }
}

fn adversaire_a_portee(moi: &Joueur, joueurs: &[Joueur], portee: f32) -> Option<(f32, f32)> {
    let portee2 = portee * portee;
    let mut plus_proche: Option<(f32, f32, f32)> = None;
    for autre in joueurs {
        if autre.equipe == moi.equipe {
            continue;
        }
        let d2 = (autre.x - moi.x).powi(2) + (autre.y - moi.y).powi(2);
        if d2 <= portee2 && plus_proche.is_none_or(|(_, _, best)| d2 < best) {
            plus_proche = Some((autre.x, autre.y, d2));
        }
    }
    plus_proche.map(|(x, y, _)| (x, y))
}

fn ligne_libre_courte(x: f32, y: f32, dx: f32, dy: f32, grille: &Grille) -> bool {
    for etape in [0.6_f32, 1.2, 1.8] {
        let px = x + dx * etape;
        let py = y + dy * etape;
        match grille
            .vers_case(px, py)
            .and_then(|(cx, cy)| grille.case(cx, cy))
        {
            Some(Cellule::Sol(_)) => {}
            _ => return false,
        }
    }
    true
}

fn normaliser(x: f32, y: f32) -> (f32, f32) {
    let n = (x * x + y * y).sqrt();
    if n > 1e-4 { (x / n, y / n) } else { (0.0, 0.0) }
}
