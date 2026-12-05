//! Écran du match à la peinture (partie 6).
//!
//! Expose `jeu::Page`, déjà relié par la coquille de `apps/web/src/main.rs`.
//! - Récupère le solde et l'équipe de l'élève via `crate::client::moi()`.
//! - Boucle d'animation `requestAnimationFrame` à pas fixe (`1/60` s), arrêtée proprement
//!   lors du démontage du composant (`on_cleanup`).
//! - Commandes tactiles d'abord (joystick virtuel + bouton Peindre + toucher direct sur l'arène)
//!   et clavier/souris pour la démo (ZQSD / WASD / flèches + Espace).
//! - Envoi des munitions dépensées via `crate::client::depenser()` en fin de match, avec gestion
//!   explicite et résiliente des échecs réseau ou de synchronisation (bouton Réessayer + resync).

mod controles;
mod rendu;

use std::cell::RefCell;
use std::rc::Rc;

use controles::EtatControles;
use jeu::{
    ConfigMatch, EtatMatch, HAUTEUR_GRILLE, LARGEUR_GRILLE, Match, PAS_SECONDES,
    PLAFOND_MUNITIONS_MATCH, Score,
};
use leptos::ev::{KeyboardEvent, PointerEvent};
use leptos::html;
use leptos::prelude::*;
use leptos::task::spawn_local;
use leptos::wasm_bindgen::JsCast;
use leptos::wasm_bindgen::closure::Closure;
use rendu::{HAUTEUR_CANVAS, LARGEUR_CANVAS, RenduCanvas};
use shared::{Depense, Equipe, MonEtat};
use web_sys::CanvasRenderingContext2d;

use crate::client;

const STYLES_JEU: &str = r#"
.vca-jeu {
  max-width: 760px;
  margin: 0 auto;
  padding: 0.75rem;
  font-family: system-ui, -apple-system, BlinkMacSystemFont, "Segoe UI", sans-serif;
  color: #1f2433;
}
.vca-jeu-carte {
  background: #fffdf8;
  border: 2px solid #dfd5c2;
  border-radius: 16px;
  padding: 1rem 1.15rem;
  box-shadow: 0 6px 20px rgba(31, 36, 51, 0.08);
}
.vca-jeu-titre {
  margin: 0 0 0.35rem 0;
  font-size: 1.45rem;
  letter-spacing: -0.02em;
}
.vca-jeu-soustitre {
  margin: 0 0 0.9rem 0;
  color: #545b70;
  font-size: 0.95rem;
}
.vca-jeu-badges {
  display: flex;
  flex-wrap: wrap;
  gap: 0.5rem;
  margin-bottom: 0.9rem;
}
.vca-jeu-badge {
  display: inline-flex;
  align-items: center;
  gap: 0.4rem;
  padding: 0.35rem 0.7rem;
  border-radius: 999px;
  font-weight: 700;
  font-size: 0.88rem;
  border: 2px solid transparent;
}
.vca-jeu-badge-a {
  background: #fff0e8;
  color: #8f300e;
  border-color: #e85d2a;
}
.vca-jeu-badge-b {
  background: #e7f6f8;
  color: #0e4a5b;
  border-color: #1b7a94;
}
.vca-jeu-badge-neutre {
  background: #f2ede2;
  color: #353c54;
  border-color: #d4c8b4;
}
.vca-jeu-encart {
  background: #f6f1e7;
  border-left: 4px solid #353c54;
  border-radius: 8px;
  padding: 0.65rem 0.85rem;
  margin: 0.75rem 0;
  font-size: 0.9rem;
  line-height: 1.45;
}
.vca-jeu-alerte {
  background: #fff4db;
  border: 2px solid #d9822b;
  color: #6b3b06;
  border-radius: 12px;
  padding: 0.75rem 0.9rem;
  margin: 0.8rem 0;
  font-size: 0.92rem;
}
.vca-jeu-succes {
  background: #e9f7ef;
  border: 2px solid #2d8a5b;
  color: #164e32;
  border-radius: 12px;
  padding: 0.65rem 0.85rem;
  margin: 0.8rem 0;
  font-size: 0.92rem;
}
.vca-jeu-actions {
  display: flex;
  flex-wrap: wrap;
  gap: 0.6rem;
  margin-top: 0.9rem;
}
.vca-jeu-btn {
  appearance: none;
  border: 2px solid #232738;
  border-radius: 12px;
  padding: 0.65rem 1.1rem;
  font-weight: 700;
  font-size: 0.98rem;
  cursor: pointer;
  background: #fffdf8;
  color: #1f2433;
}
.vca-jeu-btn-principal {
  background: #e85d2a;
  color: #ffffff;
  border-color: #7c2d12;
}
.vca-jeu-btn-secondaire {
  background: #1b7a94;
  color: #ffffff;
  border-color: #0d3b4c;
}
.vca-jeu-btn:disabled {
  opacity: 0.55;
  cursor: not-allowed;
}
.vca-jeu-hud {
  display: grid;
  grid-template-columns: 1fr auto 1fr;
  align-items: center;
  gap: 0.5rem;
  margin-bottom: 0.5rem;
}
.vca-jeu-chrono {
  font-variant-numeric: tabular-nums;
  font-weight: 800;
  font-size: 1.25rem;
  padding: 0.25rem 0.7rem;
  border-radius: 10px;
  background: #232738;
  color: #fffdf8;
  text-align: center;
}
.vca-jeu-chrono-urgent {
  background: #c2331b;
}
.vca-jeu-barre {
  display: flex;
  height: 18px;
  border-radius: 999px;
  overflow: hidden;
  background: #e6dfd0;
  border: 2px solid #232738;
  margin-bottom: 0.55rem;
}
.vca-jeu-barre-a {
  background-color: #e85d2a;
  background-image: repeating-linear-gradient(
    -45deg,
    rgba(255, 245, 224, 0.35),
    rgba(255, 245, 224, 0.35) 5px,
    transparent 5px,
    transparent 10px
  );
  transition: width 120ms linear;
}
.vca-jeu-barre-b {
  margin-left: auto;
  background-color: #1b7a94;
  background-image: radial-gradient(rgba(230, 252, 253, 0.5) 2px, transparent 2px);
  background-size: 8px 8px;
  transition: width 120ms linear;
}
.vca-jeu-arene-cadre {
  position: relative;
  border: 3px solid #232738;
  border-radius: 14px;
  overflow: hidden;
  background: #f6f1e7;
  touch-action: none;
  user-select: none;
  -webkit-user-select: none;
}
.vca-jeu-canvas {
  display: block;
  width: 100%;
  height: auto;
  touch-action: none;
}
.vca-jeu-tactile {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 0.85rem;
  margin-top: 0.7rem;
  padding: 0.5rem 0.25rem;
  user-select: none;
  -webkit-user-select: none;
}
.vca-jeu-joystick {
  position: relative;
  width: 118px;
  height: 118px;
  border-radius: 50%;
  background: radial-gradient(circle, #f6f1e7 45%, #e3dac8 100%);
  border: 3px solid #353c54;
  touch-action: none;
  flex-shrink: 0;
}
.vca-jeu-joystick-pouce {
  position: absolute;
  left: 50%;
  top: 50%;
  width: 48px;
  height: 48px;
  margin-left: -24px;
  margin-top: -24px;
  border-radius: 50%;
  background: #353c54;
  border: 3px solid #fffdf8;
  box-shadow: 0 3px 8px rgba(0, 0, 0, 0.25);
  pointer-events: none;
}
.vca-jeu-centre-tactile {
  flex: 1;
  text-align: center;
  font-size: 0.85rem;
  color: #545b70;
}
.vca-jeu-btn-tir {
  width: 118px;
  height: 118px;
  border-radius: 50%;
  border: 3px solid #7c2d12;
  background: #e85d2a;
  color: #ffffff;
  font-weight: 800;
  font-size: 0.95rem;
  line-height: 1.2;
  touch-action: none;
  flex-shrink: 0;
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  box-shadow: 0 5px 0 #7c2d12;
}
.vca-jeu-btn-tir:active {
  transform: translateY(3px);
  box-shadow: 0 2px 0 #7c2d12;
}
.vca-jeu-btn-tir-vide {
  background: #767d94;
  border-color: #353c54;
  box-shadow: 0 4px 0 #353c54;
}
.vca-jeu-stats {
  display: grid;
  grid-template-columns: repeat(auto-fit, minmax(140px, 1fr));
  gap: 0.6rem;
  margin: 0.85rem 0;
}
.vca-jeu-stat {
  background: #f6f1e7;
  border: 1.5px solid #dfd5c2;
  border-radius: 12px;
  padding: 0.65rem 0.75rem;
}
.vca-jeu-stat-label {
  font-size: 0.78rem;
  color: #545b70;
  text-transform: uppercase;
  letter-spacing: 0.03em;
}
.vca-jeu-stat-valeur {
  font-size: 1.3rem;
  font-weight: 800;
  margin-top: 0.15rem;
}
.vca-jeu-graine {
  margin-top: 0.7rem;
  font-size: 0.86rem;
  color: #545b70;
}
.vca-jeu-graine input {
  margin-left: 0.45rem;
  width: 110px;
  padding: 0.25rem 0.4rem;
  border: 1.5px solid #c9bea8;
  border-radius: 8px;
}
"#;

#[derive(Clone, Debug)]
struct ResumeFin {
    score: Score,
    vainqueur: Option<Equipe>,
    equipe_joueur: Equipe,
    munitions_depensees: u32,
    cases_tamponnees: u32,
    graine: u64,
    interrompu: bool,
}

#[derive(Clone, Debug)]
enum EtatSyncDepense {
    Aucun,
    EnCours(u32),
    Reussi { depensees: u32, nouveau_solde: u32 },
    Echec { depensees: u32, erreur: String },
}

#[derive(Clone, Debug)]
enum PhaseEcran {
    Briefing,
    EnCours { config: ConfigMatch },
    Resultat(ResumeFin),
}

#[derive(Clone, Copy)]
struct EtatHud {
    score: Score,
    temps_restant: f32,
    munitions: u32,
    munitions_initiales: u32,
}

type CallbackRaf = Rc<RefCell<Option<Closure<dyn FnMut(f64)>>>>;

/// Ressources navigateur actives pendant un match, libérées proprement au démontage.
struct GardeAnimation {
    window: web_sys::Window,
    actif: Rc<RefCell<bool>>,
    raf_id: Rc<RefCell<Option<i32>>>,
    raf_cb: CallbackRaf,
    sur_keydown: Option<Closure<dyn FnMut(KeyboardEvent)>>,
    sur_keyup: Option<Closure<dyn FnMut(KeyboardEvent)>>,
    controles: Rc<RefCell<EtatControles>>,
    rendu: Rc<RefCell<RenduCanvas>>,
}

impl GardeAnimation {
    fn arreter(&mut self) {
        *self.actif.borrow_mut() = false;
        if let Some(id) = self.raf_id.borrow_mut().take() {
            let _ = self.window.cancel_animation_frame(id);
        }
        if let Some(cb) = self.sur_keydown.take() {
            let _ = self
                .window
                .remove_event_listener_with_callback("keydown", cb.as_ref().unchecked_ref());
        }
        if let Some(cb) = self.sur_keyup.take() {
            let _ = self
                .window
                .remove_event_listener_with_callback("keyup", cb.as_ref().unchecked_ref());
        }
        let _ = self.raf_cb.borrow_mut().take();
        self.controles.borrow_mut().reinitialiser();
        self.rendu.borrow_mut().reinitialiser();
    }
}

impl Drop for GardeAnimation {
    fn drop(&mut self) {
        self.arreter();
    }
}

fn nom_equipe(equipe: Equipe) -> &'static str {
    match equipe {
        Equipe::A => "◆ Équipe A — Les Solaires",
        Equipe::B => "● Équipe B — Les Lunaires",
    }
}

fn classe_badge_equipe(equipe: Equipe) -> &'static str {
    match equipe {
        Equipe::A => "vca-jeu-badge vca-jeu-badge-a",
        Equipe::B => "vca-jeu-badge vca-jeu-badge-b",
    }
}

fn formater_chrono(secondes: f32) -> String {
    let total = secondes.ceil().max(0.0) as u32;
    let min = total / 60;
    let sec = total % 60;
    format!("{min:02}:{sec:02}")
}

/// Dérive une graine non nulle à partir d'un horodatage (en ms) et d'un compteur local.
fn graine_depuis_horodatage(ms: f64, compteur: u64) -> u64 {
    let base = (ms as u64).wrapping_mul(0x9e37_79b9_7f4a_7c15);
    let mix = base ^ compteur.wrapping_add(1).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    if mix == 0 { 1 } else { mix }
}

/// Écran principal du match à la peinture (`jeu::Page`).
#[component]
pub fn Page() -> impl IntoView {
    let etat_compte = RwSignal::new(None::<Result<MonEtat, String>>);
    let chargement = RwSignal::new(true);
    let phase = RwSignal::new(PhaseEcran::Briefing);
    let sync_depense = RwSignal::new(EtatSyncDepense::Aucun);
    let graine_perso = RwSignal::new(String::new());
    let compteur_parties = RwSignal::new(0u64);

    let charger_compte = Callback::new(move |()| {
        chargement.set(true);
        spawn_local(async move {
            let res = client::moi().await.map_err(|e| e.0);
            etat_compte.set(Some(res));
            chargement.set(false);
        });
    });

    // Chargement initial du profil (solde et équipe)
    charger_compte.run(());

    let envoyer_depense = Callback::new(move |munitions: u32| {
        if munitions == 0 {
            sync_depense.set(EtatSyncDepense::Aucun);
            return;
        }
        sync_depense.set(EtatSyncDepense::EnCours(munitions));
        spawn_local(async move {
            match client::depenser(Depense { munitions }).await {
                Ok(reponse) => {
                    etat_compte.update(|opt| {
                        if let Some(Ok(moi)) = opt {
                            moi.solde = reponse.solde;
                        }
                    });
                    sync_depense.set(EtatSyncDepense::Reussi {
                        depensees: munitions,
                        nouveau_solde: reponse.solde,
                    });
                }
                Err(err) => {
                    sync_depense.set(EtatSyncDepense::Echec {
                        depensees: munitions,
                        erreur: err.0,
                    });
                }
            }
        });
    });

    let lancer_match = Callback::new(move |()| {
        let Some(Ok(moi)) = etat_compte.get_untracked() else {
            return;
        };
        let compteur = compteur_parties.get_untracked();
        compteur_parties.set(compteur + 1);

        let graine_saisie = graine_perso.get_untracked().trim().parse::<u64>().ok();
        let graine = graine_saisie
            .unwrap_or_else(|| graine_depuis_horodatage(web_sys::js_sys::Date::now(), compteur));

        let equipe = moi.moi.equipe.unwrap_or(Equipe::A);
        // Si une dépense précédente n'a pas encore pu être synchronisée, on la déduit
        // localement pour éviter toute dépense au-delà du solde réel.
        let en_attente = match sync_depense.get_untracked() {
            EtatSyncDepense::Echec { depensees, .. } => depensees,
            _ => 0,
        };
        let solde_effectif = moi.solde.saturating_sub(en_attente);
        let config = ConfigMatch {
            graine,
            equipe_joueur: equipe,
            munitions_joueur: solde_effectif,
            plafond_munitions: PLAFOND_MUNITIONS_MATCH,
            ..Default::default()
        };
        sync_depense.set(EtatSyncDepense::Aucun);
        phase.set(PhaseEcran::EnCours { config });
    });

    let sur_fin_match = Callback::new(move |resume: ResumeFin| {
        let depensees = resume.munitions_depensees;
        phase.set(PhaseEcran::Resultat(resume));
        envoyer_depense.run(depensees);
    });

    let retour_briefing = Callback::new(move |()| {
        phase.set(PhaseEcran::Briefing);
    });

    view! {
        <style>{STYLES_JEU}</style>
        <section class="vca-jeu">
            {move || {
                if chargement.get() && etat_compte.get().is_none() {
                    return view! {
                        <div class="vca-jeu-carte">
                            <h1 class="vca-jeu-titre">"L'Atelier des Sceaux"</h1>
                            <p>"Préparation de l'arène et récupération des munitions…"</p>
                        </div>
                    }
                    .into_any();
                }

                match etat_compte.get() {
                    Some(Err(msg)) => view! {
                        <div class="vca-jeu-carte">
                            <h1 class="vca-jeu-titre">"L'Atelier des Sceaux"</h1>
                            <div class="vca-jeu-alerte">
                                <strong>"Impossible de charger ton solde : "</strong>
                                {msg}
                            </div>
                            <button
                                class="vca-jeu-btn vca-jeu-btn-principal"
                                on:click=move |_| charger_compte.run(())
                            >
                                "Réessayer"
                            </button>
                        </div>
                    }
                    .into_any(),
                    Some(Ok(moi)) => match phase.get() {
                        PhaseEcran::Briefing => view! {
                            <VueBriefing
                                moi
                                graine_perso
                                lancer_match
                            />
                        }
                        .into_any(),
                        PhaseEcran::EnCours { config } => view! {
                            <VueArene
                                config
                                sur_fin=sur_fin_match
                                sur_quitter=retour_briefing
                            />
                        }
                        .into_any(),
                        PhaseEcran::Resultat(resume) => view! {
                            <VueResultat
                                resume
                                solde_actuel=moi.solde
                                sync_depense
                                reessayer_depense=envoyer_depense
                                resynchroniser_solde=charger_compte
                                rejouer=lancer_match
                                retour_briefing
                            />
                        }
                        .into_any(),
                    },
                    None => view! { <div class="vca-jeu-carte"><p>"Chargement…"</p></div> }.into_any(),
                }
            }}
        </section>
    }
}

#[component]
fn VueBriefing(
    moi: MonEtat,
    graine_perso: RwSignal<String>,
    lancer_match: Callback<()>,
) -> impl IntoView {
    let equipe = moi.moi.equipe.unwrap_or(Equipe::A);
    let munitions_match = moi.solde.min(PLAFOND_MUNITIONS_MATCH);
    let est_plafonne = moi.solde > PLAFOND_MUNITIONS_MATCH;

    view! {
        <div class="vca-jeu-carte">
            <h1 class="vca-jeu-titre">"L'Atelier des Sceaux — Match à la peinture"</h1>
            <p class="vca-jeu-soustitre">
                "90 secondes en 3 contre 3 : couvre un maximum de cases du motif de ta guilde !"
            </p>

            <div class="vca-jeu-badges">
                <span class=classe_badge_equipe(equipe)>{nom_equipe(equipe)}</span>
                <span class="vca-jeu-badge vca-jeu-badge-neutre">
                    {format!("Joueur : {}", moi.moi.pseudo)}
                </span>
                <span class="vca-jeu-badge vca-jeu-badge-neutre">
                    {format!("Solde total : {} mun.", moi.solde)}
                </span>
                <span class="vca-jeu-badge vca-jeu-badge-neutre">
                    {format!("Engagées : {munitions_match} / {PLAFOND_MUNITIONS_MATCH} max")}
                </span>
            </div>

            {est_plafonne.then(|| view! {
                <div class="vca-jeu-encart">
                    <strong>"Équilibrage : "</strong>
                    {format!(
                        "maximum {PLAFOND_MUNITIONS_MATCH} munitions par match. Le reste de ton solde ({} mun.) est conservé au chaud !",
                        moi.solde
                    )}
                </div>
            })}

            {(munitions_match == 0).then(|| view! {
                <div class="vca-jeu-alerte">
                    <strong>"0 munition disponible : "</strong>
                    "tu ne pourras pas tirer, mais tu peux jouer ! Déplace ton automate sur les cases neutres ou adverses pour les tamponner gratuitement au contact."
                </div>
            })}

            <div class="vca-jeu-encart">
                <div><strong>"Repères visuels (sans dépendre de la couleur) :"</strong></div>
                <div>"◆ Solaires (A) : hachures diagonales et automates en losange."</div>
                <div>"● Lunaires (B) : anneaux ronds et automates en hexagone."</div>
            </div>

            <div class="vca-jeu-encart">
                <div><strong>"Commandes :"</strong></div>
                <div>"Mobile : joystick gauche pour bouger, bouton Peindre à droite (ou glisser sur l'arène)."</div>
                <div>"Clavier (démo) : ZQSD / WASD / Flèches pour bouger, Espace ou clic pour tirer."</div>
            </div>

            <div class="vca-jeu-graine">
                <label>
                    "Graine fixe (optionnel, démo reproductible) :"
                    <input
                        type="number"
                        min="1"
                        placeholder="Aléatoire"
                        prop:value=move || graine_perso.get()
                        on:input=move |ev| graine_perso.set(event_target_value(&ev))
                    />
                </label>
            </div>

            <div class="vca-jeu-actions">
                <button
                    class="vca-jeu-btn vca-jeu-btn-principal"
                    on:click=move |_| lancer_match.run(())
                >
                    "Lancer le match (90 s)"
                </button>
            </div>
        </div>
    }
}

#[component]
fn VueArene(
    config: ConfigMatch,
    sur_fin: Callback<ResumeFin>,
    sur_quitter: Callback<()>,
) -> impl IntoView {
    let canvas_ref = NodeRef::<html::Canvas>::new();
    let joystick_ref = NodeRef::<html::Div>::new();

    let partie_initiale = Match::nouveau(config);
    let hud = RwSignal::new(EtatHud {
        score: partie_initiale.score(),
        temps_restant: partie_initiale.temps_restant_secondes(),
        munitions: partie_initiale.joueur_humain().munitions,
        munitions_initiales: partie_initiale.joueur_humain().munitions_initiales,
    });
    let pouce_joystick = RwSignal::new((0.0_f32, 0.0_f32));

    let partie_rc = Rc::new(RefCell::new(partie_initiale));
    let controles_rc = Rc::new(RefCell::new(EtatControles::default()));
    let rendu_rc = Rc::new(RefCell::new(RenduCanvas::nouveau()));

    // Boucle requestAnimationFrame + écouteurs clavier avec arrêt propre au démontage
    let partie_boucle = Rc::clone(&partie_rc);
    let controles_boucle = Rc::clone(&controles_rc);
    let rendu_boucle = Rc::clone(&rendu_rc);

    Effect::new(move |_| {
        let Some(canvas) = canvas_ref.get() else {
            return;
        };
        let Some(window) = web_sys::window() else {
            return;
        };
        let Ok(Some(ctx_obj)) = canvas.get_context("2d") else {
            return;
        };
        let Ok(ctx) = ctx_obj.dyn_into::<CanvasRenderingContext2d>() else {
            return;
        };

        // Écouteurs clavier globaux (détachés dans on_cleanup)
        let ctrl_down = Rc::clone(&controles_boucle);
        let sur_keydown = Closure::<dyn FnMut(KeyboardEvent)>::new(move |ev: KeyboardEvent| {
            let geree = ctrl_down.borrow_mut().touche(&ev.code(), &ev.key(), true);
            if geree {
                ev.prevent_default();
            }
        });
        let ctrl_up = Rc::clone(&controles_boucle);
        let sur_keyup = Closure::<dyn FnMut(KeyboardEvent)>::new(move |ev: KeyboardEvent| {
            let geree = ctrl_up.borrow_mut().touche(&ev.code(), &ev.key(), false);
            if geree {
                ev.prevent_default();
            }
        });

        let _ = window
            .add_event_listener_with_callback("keydown", sur_keydown.as_ref().unchecked_ref());
        let _ =
            window.add_event_listener_with_callback("keyup", sur_keyup.as_ref().unchecked_ref());

        // État partagé de la boucle d'animation
        let actif = Rc::new(RefCell::new(true));
        let raf_id = Rc::new(RefCell::new(None::<i32>));
        let dernier_ts = Rc::new(RefCell::new(None::<f64>));
        let accumulateur = Rc::new(RefCell::new(0.0_f32));
        let dernier_tick_hud = Rc::new(RefCell::new(0u32));

        let raf_cb: CallbackRaf = Rc::new(RefCell::new(None));
        let raf_cb_clone = Rc::clone(&raf_cb);

        let actif_frame = Rc::clone(&actif);
        let raf_id_frame = Rc::clone(&raf_id);
        let partie_frame = Rc::clone(&partie_boucle);
        let controles_frame = Rc::clone(&controles_boucle);
        let rendu_frame = Rc::clone(&rendu_boucle);
        let window_frame = window.clone();

        *raf_cb_clone.borrow_mut() = Some(Closure::new(move |ts: f64| {
            if !*actif_frame.borrow() {
                return;
            }

            let dt = {
                let mut prev = dernier_ts.borrow_mut();
                let delta = match *prev {
                    Some(p) => ((ts - p) / 1000.0).clamp(0.0, 0.1) as f32,
                    None => PAS_SECONDES,
                };
                *prev = Some(ts);
                delta
            };

            let mut acc = accumulateur.borrow_mut();
            *acc += dt;

            let mut tous_evenements = Vec::new();
            let mut resume_termine = None;

            {
                let mut partie = partie_frame.borrow_mut();
                let mut pas_executes = 0u32;

                while *acc >= PAS_SECONDES && pas_executes < 5 && !partie.est_termine() {
                    let j = partie.joueur_humain();
                    let cmd = controles_frame.borrow().calculer_commande(j.x, j.y);
                    partie.avancer(cmd);
                    tous_evenements.extend(partie.vider_evenements());
                    *acc -= PAS_SECONDES;
                    pas_executes += 1;
                }

                // Mise à jour des effets et dessin sur canvas
                {
                    let mut rendu = rendu_frame.borrow_mut();
                    rendu.mettre_a_jour_effets(dt, &tous_evenements);
                    rendu.dessiner(&ctx, &partie);
                }

                // Rafraîchit le HUD réactif à ~10 Hz (ou dès la fin) pour économiser le DOM mobile
                let tick = partie.tick();
                let mut prev_hud = dernier_tick_hud.borrow_mut();
                if tick.saturating_sub(*prev_hud) >= 6 || partie.est_termine() {
                    *prev_hud = tick;
                    let j = partie.joueur_humain();
                    hud.set(EtatHud {
                        score: partie.score(),
                        temps_restant: partie.temps_restant_secondes(),
                        munitions: j.munitions,
                        munitions_initiales: j.munitions_initiales,
                    });
                }

                if let EtatMatch::Termine { vainqueur } = partie.etat() {
                    let j = partie.joueur_humain();
                    resume_termine = Some(ResumeFin {
                        score: partie.score(),
                        vainqueur,
                        equipe_joueur: j.equipe,
                        munitions_depensees: partie.munitions_depensees_joueur(),
                        cases_tamponnees: j.cases_tamponnees,
                        graine: partie.graine(),
                        interrompu: false,
                    });
                }
            }

            if let Some(resume) = resume_termine {
                *actif_frame.borrow_mut() = false;
                *raf_id_frame.borrow_mut() = None;
                // Diffère le démontage dans une microtâche pour ne jamais libérer
                // cette Closure pendant qu'elle est encore sur la pile JS/WASM.
                spawn_local(async move {
                    sur_fin.run(resume);
                });
                return;
            }

            if let Some(cb) = raf_cb.borrow().as_ref()
                && let Ok(id) = window_frame.request_animation_frame(cb.as_ref().unchecked_ref())
            {
                *raf_id_frame.borrow_mut() = Some(id);
            }
        }));

        if let Some(cb) = raf_cb_clone.borrow().as_ref()
            && let Ok(id) = window.request_animation_frame(cb.as_ref().unchecked_ref())
        {
            *raf_id.borrow_mut() = Some(id);
        }

        // Nettoyage garanti si l'élève quitte l'écran (changement d'onglet, retour, fin)
        let garde = StoredValue::new_local(Some(GardeAnimation {
            window,
            actif,
            raf_id,
            raf_cb: raf_cb_clone,
            sur_keydown: Some(sur_keydown),
            sur_keyup: Some(sur_keyup),
            controles: Rc::clone(&controles_boucle),
            rendu: Rc::clone(&rendu_boucle),
        }));
        on_cleanup(move || {
            let _ = garde.try_update_value(|opt| {
                if let Some(mut g) = opt.take() {
                    g.arreter();
                }
            });
        });
    });

    // Gestionnaires du joystick tactile virtuel
    let lire_vecteur_joystick = move |ev: &PointerEvent| -> Option<(f32, f32)> {
        let el = joystick_ref.get()?;
        let w = f64::from(el.client_width().max(1));
        let h = f64::from(el.client_height().max(1));
        let rayon = (w * 0.42).max(1.0);
        let nx = ((f64::from(ev.offset_x()) - w * 0.5) / rayon) as f32;
        let ny = ((f64::from(ev.offset_y()) - h * 0.5) / rayon) as f32;
        Some((nx, ny))
    };

    let sur_stick_down = {
        let controles = Rc::clone(&controles_rc);
        move |ev: PointerEvent| {
            ev.prevent_default();
            if let Some(el) = joystick_ref.get() {
                let _ = el.set_pointer_capture(ev.pointer_id());
            }
            if let Some((nx, ny)) = lire_vecteur_joystick(&ev) {
                let mut ctrl = controles.borrow_mut();
                ctrl.demarrer_joystick(ev.pointer_id(), nx, ny);
                pouce_joystick.set(ctrl.position_joystick());
            }
        }
    };

    let sur_stick_move = {
        let controles = Rc::clone(&controles_rc);
        move |ev: PointerEvent| {
            if let Some((nx, ny)) = lire_vecteur_joystick(&ev) {
                let mut ctrl = controles.borrow_mut();
                if ctrl.deplacer_joystick(ev.pointer_id(), nx, ny) {
                    pouce_joystick.set(ctrl.position_joystick());
                }
            }
        }
    };

    let sur_stick_up = {
        let controles = Rc::clone(&controles_rc);
        move |ev: PointerEvent| {
            controles
                .borrow_mut()
                .relacher_joystick(Some(ev.pointer_id()));
            pouce_joystick.set((0.0, 0.0));
        }
    };

    // Gestionnaires du bouton de tir tactile
    let sur_tir_down = {
        let controles = Rc::clone(&controles_rc);
        move |ev: PointerEvent| {
            ev.prevent_default();
            controles.borrow_mut().definir_tir_tactile(true);
        }
    };
    let sur_tir_up = {
        let controles = Rc::clone(&controles_rc);
        move |_: PointerEvent| {
            controles.borrow_mut().definir_tir_tactile(false);
        }
    };

    // Gestionnaires de visée / tir direct sur le canvas
    let coord_canvas = move |ev: &PointerEvent| -> Option<(f32, f32)> {
        let canvas = canvas_ref.get()?;
        let w = f64::from(canvas.client_width());
        let h = f64::from(canvas.client_height());
        if w <= 0.0 || h <= 0.0 {
            return None;
        }
        let rx = (f64::from(ev.offset_x()) / w).clamp(0.0, 1.0);
        let ry = (f64::from(ev.offset_y()) / h).clamp(0.0, 1.0);
        Some((
            (rx * LARGEUR_GRILLE as f64) as f32,
            (ry * HAUTEUR_GRILLE as f64) as f32,
        ))
    };

    let sur_canvas_down = {
        let controles = Rc::clone(&controles_rc);
        move |ev: PointerEvent| {
            ev.prevent_default();
            if let Some((gx, gy)) = coord_canvas(&ev) {
                controles
                    .borrow_mut()
                    .definir_visee_canvas(ev.pointer_id(), gx, gy, true);
            }
        }
    };

    let sur_canvas_move = {
        let controles = Rc::clone(&controles_rc);
        move |ev: PointerEvent| {
            if let Some((gx, gy)) = coord_canvas(&ev) {
                let mut ctrl = controles.borrow_mut();
                if ev.buttons() > 0 {
                    ctrl.definir_visee_canvas(ev.pointer_id(), gx, gy, true);
                } else {
                    ctrl.survol_canvas(gx, gy);
                }
            }
        }
    };

    let sur_canvas_up = {
        let controles = Rc::clone(&controles_rc);
        move |ev: PointerEvent| {
            controles
                .borrow_mut()
                .relacher_canvas(Some(ev.pointer_id()));
        }
    };

    // Si le joueur quitte en cours de match après avoir tiré, on passe par l'écran de fin
    // pour synchroniser les munitions réellement consommées.
    let quitter_proprement = {
        let partie = Rc::clone(&partie_rc);
        move |_| {
            let p = partie.borrow();
            let depensees = p.munitions_depensees_joueur();
            if depensees > 0 {
                let j = p.joueur_humain();
                sur_fin.run(ResumeFin {
                    score: p.score(),
                    vainqueur: None,
                    equipe_joueur: j.equipe,
                    munitions_depensees: depensees,
                    cases_tamponnees: j.cases_tamponnees,
                    graine: p.graine(),
                    interrompu: true,
                });
            } else {
                sur_quitter.run(());
            }
        }
    };

    view! {
        <div class="vca-jeu-carte">
            <div class="vca-jeu-hud">
                <div>
                    <span class="vca-jeu-badge vca-jeu-badge-a">
                        {move || format!("◆ A : {:.0}%", hud.get().score.pourcent_a)}
                    </span>
                </div>
                <div class=move || {
                    if hud.get().temps_restant <= 10.0 {
                        "vca-jeu-chrono vca-jeu-chrono-urgent"
                    } else {
                        "vca-jeu-chrono"
                    }
                }>
                    {move || formater_chrono(hud.get().temps_restant)}
                </div>
                <div style="text-align: right;">
                    <span class="vca-jeu-badge vca-jeu-badge-b">
                        {move || format!("● B : {:.0}%", hud.get().score.pourcent_b)}
                    </span>
                </div>
            </div>

            <div class="vca-jeu-barre" role="status" aria-label="Partage du terrain">
                <div
                    class="vca-jeu-barre-a"
                    style:width=move || format!("{:.1}%", hud.get().score.pourcent_a)
                />
                <div
                    class="vca-jeu-barre-b"
                    style:width=move || format!("{:.1}%", hud.get().score.pourcent_b)
                />
            </div>

            <div class="vca-jeu-arene-cadre">
                <canvas
                    node_ref=canvas_ref
                    class="vca-jeu-canvas"
                    width=LARGEUR_CANVAS
                    height=HAUTEUR_CANVAS
                    on:pointerdown=sur_canvas_down
                    on:pointermove=sur_canvas_move
                    on:pointerup=sur_canvas_up.clone()
                    on:pointercancel=sur_canvas_up
                />
            </div>

            <div class="vca-jeu-tactile">
                <div
                    node_ref=joystick_ref
                    class="vca-jeu-joystick"
                    aria-label="Joystick de déplacement"
                    on:pointerdown=sur_stick_down
                    on:pointermove=sur_stick_move
                    on:pointerup=sur_stick_up.clone()
                    on:pointercancel=sur_stick_up
                >
                    <div
                        class="vca-jeu-joystick-pouce"
                        style:transform=move || {
                            let (x, y) = pouce_joystick.get();
                            format!("translate({:.1}px, {:.1}px)", x * 34.0, y * 34.0)
                        }
                    />
                </div>

                <div class="vca-jeu-centre-tactile">
                    <div>
                        <strong>
                            {move || {
                                let h = hud.get();
                                if h.munitions == 0 {
                                    "0 munition — Mode Tampon actif".to_string()
                                } else {
                                    format!("Munitions : {} / {}", h.munitions, h.munitions_initiales)
                                }
                            }}
                        </strong>
                    </div>
                    <div style="margin-top: 0.25rem;">
                        "ZQSD / Flèches + Espace"
                    </div>
                    <div style="margin-top: 0.45rem;">
                        <button class="vca-jeu-btn" on:click=quitter_proprement>
                            "Quitter"
                        </button>
                    </div>
                </div>

                <button
                    type="button"
                    class=move || {
                        if hud.get().munitions == 0 {
                            "vca-jeu-btn-tir vca-jeu-btn-tir-vide"
                        } else {
                            "vca-jeu-btn-tir"
                        }
                    }
                    on:pointerdown=sur_tir_down
                    on:pointerup=sur_tir_up.clone()
                    on:pointerleave=sur_tir_up.clone()
                    on:pointercancel=sur_tir_up
                >
                    {move || {
                        let m = hud.get().munitions;
                        if m == 0 {
                            view! {
                                <span>"TAMPON"</span>
                                <small>"0 mun."</small>
                            }
                            .into_any()
                        } else {
                            view! {
                                <span>"PEINDRE"</span>
                                <small>{format!("{m} mun.")}</small>
                            }
                            .into_any()
                        }
                    }}
                </button>
            </div>
        </div>
    }
}

#[component]
fn VueResultat(
    resume: ResumeFin,
    solde_actuel: u32,
    sync_depense: RwSignal<EtatSyncDepense>,
    reessayer_depense: Callback<u32>,
    resynchroniser_solde: Callback<()>,
    rejouer: Callback<()>,
    retour_briefing: Callback<()>,
) -> impl IntoView {
    let titre = if resume.interrompu {
        "Match interrompu"
    } else {
        match resume.vainqueur {
            Some(v) if v == resume.equipe_joueur => "Victoire de ta guilde !",
            Some(_) => "Fin du match — belle bataille !",
            None => "Match nul — égalité parfaite !",
        }
    };

    let gagnant_texte = if resume.interrompu {
        "Tu as quitté la partie avant la fin ; tes munitions déjà tirées sont enregistrées."
            .to_string()
    } else {
        match resume.vainqueur {
            Some(eq) => format!("Vainqueur : {}", nom_equipe(eq)),
            None => "Aucun vainqueur : les deux guildes terminent à égalité.".to_string(),
        }
    };

    view! {
        <div class="vca-jeu-carte">
            <h1 class="vca-jeu-titre">{titre}</h1>
            <p class="vca-jeu-soustitre">{gagnant_texte}</p>

            <div class="vca-jeu-barre">
                <div
                    class="vca-jeu-barre-a"
                    style:width=format!("{:.1}%", resume.score.pourcent_a)
                />
                <div
                    class="vca-jeu-barre-b"
                    style:width=format!("{:.1}%", resume.score.pourcent_b)
                />
            </div>

            <div class="vca-jeu-stats">
                <div class="vca-jeu-stat">
                    <div class="vca-jeu-stat-label">"◆ Solaires (A)"</div>
                    <div class="vca-jeu-stat-valeur">
                        {format!("{:.1}%", resume.score.pourcent_a)}
                    </div>
                    <small>{format!("{} cases", resume.score.equipe_a)}</small>
                </div>
                <div class="vca-jeu-stat">
                    <div class="vca-jeu-stat-label">"● Lunaires (B)"</div>
                    <div class="vca-jeu-stat-valeur">
                        {format!("{:.1}%", resume.score.pourcent_b)}
                    </div>
                    <small>{format!("{} cases", resume.score.equipe_b)}</small>
                </div>
                <div class="vca-jeu-stat">
                    <div class="vca-jeu-stat-label">"Munitions tirées"</div>
                    <div class="vca-jeu-stat-valeur">{resume.munitions_depensees}</div>
                    <small>{format!("Graine : {}", resume.graine)}</small>
                </div>
                <div class="vca-jeu-stat">
                    <div class="vca-jeu-stat-label">"Cases tamponnées"</div>
                    <div class="vca-jeu-stat-valeur">{resume.cases_tamponnees}</div>
                    <small>"Action gratuite (0 mun.)"</small>
                </div>
            </div>

            {move || match sync_depense.get() {
                EtatSyncDepense::Aucun => view! {
                    <div class="vca-jeu-succes">
                        {format!("Aucune munition dépensée. Solde conservé : {solde_actuel} mun.")}
                    </div>
                }
                .into_any(),
                EtatSyncDepense::EnCours(m) => view! {
                    <div class="vca-jeu-encart">
                        {format!("Enregistrement de la dépense ({m} mun.) auprès du serveur…")}
                    </div>
                }
                .into_any(),
                EtatSyncDepense::Reussi { depensees, nouveau_solde } => view! {
                    <div class="vca-jeu-succes">
                        {format!(
                            "Dépense enregistrée ({depensees} mun.). Nouveau solde : {nouveau_solde} mun."
                        )}
                    </div>
                }
                .into_any(),
                EtatSyncDepense::Echec { depensees, erreur } => view! {
                    <div class="vca-jeu-alerte">
                        <div>
                            <strong>"Échec de l'envoi des munitions : "</strong>
                            {erreur}
                        </div>
                        <p style="margin: 0.4rem 0 0.6rem 0;">
                            {format!(
                                "Ton score reste affiché, mais {depensees} munition(s) n'ont pas encore pu être déduites sur le serveur. Tu peux réessayer l'envoi ou actualiser ton solde."
                            )}
                        </p>
                        <div class="vca-jeu-actions">
                            <button
                                class="vca-jeu-btn vca-jeu-btn-secondaire"
                                on:click=move |_| reessayer_depense.run(depensees)
                            >
                                "Réessayer l'envoi"
                            </button>
                            <button
                                class="vca-jeu-btn"
                                on:click=move |_| resynchroniser_solde.run(())
                            >
                                "Actualiser le solde"
                            </button>
                        </div>
                    </div>
                }
                .into_any(),
            }}

            <div class="vca-jeu-actions">
                <button
                    class="vca-jeu-btn vca-jeu-btn-principal"
                    disabled=move || matches!(sync_depense.get(), EtatSyncDepense::EnCours(_))
                    on:click=move |_| rejouer.run(())
                >
                    "Rejouer un match"
                </button>
                <button
                    class="vca-jeu-btn"
                    on:click=move |_| retour_briefing.run(())
                >
                    "Retour au briefing"
                </button>
            </div>
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formatage_chrono_lisible() {
        assert_eq!(formater_chrono(90.0), "01:30");
        assert_eq!(formater_chrono(59.1), "01:00");
        assert_eq!(formater_chrono(5.2), "00:06");
        assert_eq!(formater_chrono(0.0), "00:00");
    }

    #[test]
    fn graine_horodatage_jamais_nulle_et_varie() {
        let g1 = graine_depuis_horodatage(1_700_000_000_000.0, 0);
        let g2 = graine_depuis_horodatage(1_700_000_000_000.0, 1);
        assert_ne!(g1, 0);
        assert_ne!(g2, 0);
        assert_ne!(g1, g2);
    }
}
