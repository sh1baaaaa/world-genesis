use crate::avatar::{AvatarState, MiracleKind};
use crate::biology::{resolve_cell_collisions, BaseHormones, Genome, Protocell};
use crate::chemistry::{ChemistryGrid, ElementPool};
use crate::creatures::{Creature, Plant, PlantKind, PropKind, WorldProp};
use crate::language::MeaningVector;
use crate::planet::PlanetConfig;
use crate::translator::{TranslationResult, TranslatorState};
use bevy::prelude::*;
use bevy_egui::{egui, EguiContexts};
use rand::Rng;
use rayon::prelude::*;
use std::sync::mpsc::{channel, Receiver};
use std::sync::Mutex;
use std::thread;

#[derive(Resource)]
pub struct SimulationWorld {
    pub cells: Vec<Protocell>,
    pub creatures: Vec<Creature>,
    pub plants: Vec<Plant>,
    pub props: Vec<WorldProp>,
    pub chem: ChemistryGrid,
    pub virtual_years: f64,
    pub max_generation: u32,
    pub max_creature_gen: u32,
    pub time_scale: f32,
    pub paused: bool,
    pub selected_cell_id: Option<u64>,
    pub selected_creature_id: Option<u64>,
    pub follow_selected: bool,
    pub fast_forward_rx: Option<Mutex<Receiver<FastForwardMsg>>>,
    pub fast_forward_progress: f32,
    pub event_log: Vec<String>,
}

pub enum FastForwardMsg {
    Progress(f32),
    Done {
        cells: Vec<Protocell>,
        creatures: Vec<Creature>,
        plants: Vec<Plant>,
        props: Vec<WorldProp>,
        chem: ChemistryGrid,
        years_added: f64,
        max_gen: u32,
        max_c_gen: u32,
        new_events: Vec<String>,
    },
}

impl Default for SimulationWorld {
    fn default() -> Self {
        let planet = PlanetConfig::default();
        let mut rng = rand::thread_rng();
        let mut cells = Vec::with_capacity(1800);

        for i in 0..1800 {
            let mut dir = Vec3::new(rng.gen_range(-1.0..1.0), rng.gen_range(-1.0..1.0), rng.gen_range(-1.0..1.0)).normalize_or_zero();
            for _ in 0..10 {
                if planet.sample_height(dir) < -0.5 { break; }
                dir = Vec3::new(rng.gen_range(-1.0..1.0), rng.gen_range(-1.0..1.0), rng.gen_range(-1.0..1.0)).normalize_or_zero();
            }
            let r = planet.radius - rng.gen_range(0.5..2.5);
            cells.push(Protocell {
                id: i as u64, pos: dir * r, vel: Vec3::ZERO, energy: rng.gen_range(45.0..80.0),
                age: 0.0, generation: 1, mitochondria: 0, genome: Genome::random(&mut rng),
                hormones: BaseHormones::default(), body_elements: ElementPool::default(),
            });
        }

        let mut plants = Vec::new();
        let mut props = Vec::new();
        for _ in 0..2600 {
            let dir = Vec3::new(rng.gen_range(-1.0..1.0), rng.gen_range(-1.0..1.0), rng.gen_range(-1.0..1.0)).normalize_or_zero();
            let h = planet.sample_height(dir);
            if h > 0.3 && h < 4.5 {
                let is_tree = rng.gen_bool(0.45);
                let max_h = if is_tree { rng.gen_range(2.4..3.8) } else { 0.6 };
                plants.push(Plant {
                    id: rng.gen(), pos: dir * (planet.radius + h),
                    energy: if is_tree { 75.0 } else { 40.0 },
                    kind: if is_tree { PlantKind::FruitTree } else if rng.gen_bool(0.15) { PlantKind::MedicinalHerb } else { PlantKind::Grass },
                    height: max_h * rng.gen_range(0.4..1.0), max_height: max_h, burning: 0.0,
                });
            }
        }
        for _ in 0..240 {
            let dir = Vec3::new(rng.gen_range(-1.0..1.0), rng.gen_range(-1.0..1.0), rng.gen_range(-1.0..1.0)).normalize_or_zero();
            let h = planet.sample_height(dir);
            if h > 0.2 && h < 4.8 {
                props.push(WorldProp {
                    id: rng.gen(), pos: dir * (planet.radius + h + 0.2),
                    kind: if rng.gen_bool(0.5) { PropKind::Stone } else { PropKind::Stick },
                    held_by: None, fuel: 0.0,
                });
            }
        }

        Self {
            cells, creatures: Vec::new(), plants, props, chem: ChemistryGrid::new(),
            virtual_years: 0.0, max_generation: 1, max_creature_gen: 0, time_scale: 1.0, paused: false,
            selected_cell_id: None, selected_creature_id: None, follow_selected: false,
            fast_forward_rx: None, fast_forward_progress: 0.0,
            event_log: vec!["Year 0: World seeded.".to_string()],
        }
    }
}

impl SimulationWorld {
    pub fn step_simulation(
        cells: &mut Vec<Protocell>,
        creatures: &mut Vec<Creature>,
        plants: &mut Vec<Plant>,
        props: &mut Vec<WorldProp>,
        chem: &mut ChemistryGrid,
        planet: &PlanetConfig,
        dt: f32,
        max_gen: &mut u32,
        max_c_gen: &mut u32,
        events: &mut Vec<String>,
        year: f64,
    ) {
        let mut rng = rand::thread_rng();
        chem.step_environment(dt);

        let sun_dir = planet.sun_direction();
        for p in plants.iter_mut() {
            let light = p.pos.normalize_or_zero().dot(sun_dir).max(0.0);
            let (rain, storm) = planet.local_weather(p.pos);
            if p.kind == PlantKind::FruitTree && storm > 0.75 && p.burning <= 0.0 && rng.gen_bool(0.0004) {
                p.burning = 45.0;
                if !events.iter().any(|e| e.contains("Lightning ignited")) {
                    events.push(format!("Year {:.0}: Lightning ignited a wild forest fire!", year));
                }
            }
            p.grow(dt, light, rain);
        }

        for pr in props.iter_mut() {
            if pr.kind == PropKind::Campfire || pr.kind == PropKind::Torch {
                let (rain, _) = planet.local_weather(pr.pos);
                pr.fuel -= dt * (1.0 + rain * 2.5);
                if pr.fuel <= 0.0 {
                    pr.kind = PropKind::Stone;
                    pr.held_by = None;
                }
            }
        }

        let current_len = cells.len();
        let mut newborns = Vec::new();
        let mut evolved_creatures = Vec::new();

        let results: Vec<(Option<Protocell>, Option<Creature>, usize, f32)> = cells.par_iter_mut().map(|cell| {
            let mut local_rng = rand::thread_rng();
            let sec = ChemistryGrid::sector_index(cell.pos);
            let mut local_chem = ChemistryGrid { sectors: chem.sectors.clone() };
            let o_before = local_chem.sectors[sec].o;
            let res = cell.update(dt, planet, &mut local_chem, &mut local_rng);
            let o_delta = local_chem.sectors[sec].o - o_before;
            if let Some(child) = res {
                if child.mitochondria > 0 && child.body_elements.ca > 0.6 && local_rng.gen_bool(0.08) {
                    let cr = Creature::from_evolved_cell(child.pos, child.genome, child.body_elements, 1, &mut local_rng);
                    return (None, Some(cr), sec, o_delta);
                }
                return (Some(child), None, sec, o_delta);
            }
            (None, None, sec, o_delta)
        }).collect();

        for (c_opt, cr_opt, sec, o_delta) in results {
            chem.sectors[sec].o = (chem.sectors[sec].o + o_delta).clamp(5.0, 200.0);
            if let Some(child) = c_opt {
                if child.generation > *max_gen { *max_gen = child.generation; }
                if current_len + newborns.len() < 1600 { newborns.push(child); }
            }
            if let Some(cr) = cr_opt {
                if creatures.len() + evolved_creatures.len() < 120 {
                    if creatures.is_empty() && evolved_creatures.is_empty() && !events.iter().any(|e| e.contains("Multicellular")) {
                        events.push(format!("Year {:.0}: Multicellular life emerged in the ocean!", year));
                    }
                    evolved_creatures.push(cr);
                }
            }
        }

        cells.retain(|c| {
            let alive = c.energy > 0.0 && c.age < 120.0;
            if !alive { chem.recycle_dead_cell(c.pos, &c.body_elements); }
            alive
        });
        cells.extend(newborns);
        resolve_cell_collisions(cells);

        if cells.len() < 300 {
            for _ in 0..200 {
                let mut dir = Vec3::new(rng.gen_range(-1.0..1.0), rng.gen_range(-1.0..1.0), rng.gen_range(-1.0..1.0)).normalize_or_zero();
                for _ in 0..8 {
                    if planet.sample_height(dir) < -0.5 { break; }
                    dir = Vec3::new(rng.gen_range(-1.0..1.0), rng.gen_range(-1.0..1.0), rng.gen_range(-1.0..1.0)).normalize_or_zero();
                }
                cells.push(Protocell {
                    id: rng.gen(), pos: dir * (planet.radius - 1.0), vel: Vec3::ZERO, energy: 60.0,
                    age: 0.0, generation: 1, mitochondria: 0, genome: Genome::random(&mut rng),
                    hormones: BaseHormones::default(), body_elements: ElementPool::default(),
                });
            }
        }

        creatures.extend(evolved_creatures);
        let snapshot: Vec<Creature> = creatures.clone();
        let mut child_creatures = Vec::new();
        let c_len = creatures.len();

        for cr in creatures.iter_mut() {
            let mut allies = 0.0_f32;
            let mut kids = 0.0_f32;
            let mut pred_dir = None;
            let mut heard_word: Option<(MeaningVector, String)> = None;

            for other in &snapshot {
                if other.id == cr.id { continue; }
                let d = cr.pos.distance(other.pos);
                if d < 15.0 {
                    if other.genome.predation_gene > 0.55 && other.genome.size > cr.genome.size * 1.2 {
                        pred_dir = Some((other.pos - cr.pos).normalize_or_zero());
                    } else {
                        allies += 0.35;
                        if other.tribe_id == cr.tribe_id {
                            cr.brain.update_trust(other.id, 0.02 * dt);
                            cr.brain.reputation = (cr.brain.reputation + other.brain.social_trust.get(&cr.id).copied().unwrap_or(0.0) * 0.05 * dt).clamp(-10.0, 25.0);
                            // Заражение тревогой или успокоение от харизматичного лидера
                            if other.endo.serotonin > 0.7 && other.brain.reputation > 2.0 {
                                cr.endo.cortisol = (cr.endo.cortisol - 0.03 * dt).max(0.0);
                            } else if other.endo.adrenaline > 0.75 && cr.brain.temperament.neuroticism > 0.6 {
                                cr.endo.adrenaline = (cr.endo.adrenaline + 0.04 * dt).min(1.0);
                            }
                            if other.brain.faith > cr.brain.faith { cr.brain.faith = (cr.brain.faith + 0.015 * dt).min(1.0); }
                            if other.endo.cortisol > 0.65 { cr.endo.cortisol = (cr.endo.cortisol + 0.02 * dt).min(1.0); }
                        }
                        else { cr.brain.update_trust(other.id, -0.015 * dt); }
                        if other.age_years < 12.0 {
                            kids += 0.45;
                            if cr.age_years > 16.0 && cr.energy > 95.0 && other.energy < 65.0 && cr.tribe_id == other.tribe_id {
                                cr.energy -= 12.0 * dt;
                                cr.endo.dopamine = (cr.endo.dopamine + 0.2 * dt).min(1.0);
                                cr.brain.kids_helped += 1;
                                cr.brain.record_event(MeaningVector(vec![0.7, 0.0, 0.9, 0.2, 0.3, 0.0]), cr.pos, 0.75, cr.age_years, Some(other.id));
                            }
                        }
                        if heard_word.is_none() && !other.last_spoken_word.is_empty() && !other.last_spoken_word.starts_with(&cr.self_name) {
                            if let Some(ref s_vec) = other.last_spoken_vec {
                                heard_word = Some((s_vec.clone(), other.last_spoken_word.clone()));
                                if cr.is_humanoid() && other.is_humanoid() && rng.gen_bool(0.015) {
                                    let chat_line = format!("Talk [Tribe #{}]: '{}' -> {} ({})", cr.tribe_id, other.last_spoken_word, cr.self_name, other.last_spoken_meaning);
                                    if events.last() != Some(&chat_line) {
                                        events.push(chat_line);
                                    }
                                }
                            }
                        }
                    }
                }
            }

            let was_on_land = cr.on_land;
            let was_humanoid = cr.is_humanoid();
            if let Some(child) = cr.update(dt, planet, chem, plants, props, allies.min(1.0), kids.min(1.0), pred_dir, heard_word, &mut rng) {
                if child.generation > *max_c_gen { *max_c_gen = child.generation; }
                if c_len + child_creatures.len() < 260 { child_creatures.push(child); }
            }
            if !was_on_land && cr.on_land && !events.iter().any(|e| e.contains("colonized land")) {
                events.push(format!("Year {:.0}: First creatures colonized land!", year));
            }
            if !was_humanoid && cr.is_humanoid() && !events.iter().any(|e| e.contains("humanoids")) {
                events.push(format!("Year {:.0}: Tool-using speaking humanoids emerged!", year));
            }
        }

        creatures.retain(|c| {
            let alive = c.energy > 0.0 && c.age_years < 82.0;
            if !alive {
                chem.recycle_dead_cell(c.pos, &c.body_elements);
                if let Some(pid) = c.holding_prop {
                    if let Some(p) = props.iter_mut().find(|pr| pr.id == pid) { p.held_by = None; }
                }
            }
            alive
        });
        creatures.extend(child_creatures);
    }

    pub fn start_fast_forward(&mut self, planet_radius: f32, sun_angle: f32) {
        if self.fast_forward_rx.is_some() { return; }
        let (tx, rx) = channel();
        self.fast_forward_rx = Some(Mutex::new(rx));
        self.fast_forward_progress = 0.0;
        let mut cells_c = self.cells.clone();
        let mut creatures_c = self.creatures.clone();
        let mut plants_c = self.plants.clone();
        let mut props_c = self.props.clone();
        let mut chem_c = ChemistryGrid { sectors: self.chem.sectors.clone() };
        let mut max_gen = self.max_generation;
        let mut max_c_gen = self.max_creature_gen;
        let start_year = self.virtual_years;

        thread::spawn(move || {
            let mut planet = PlanetConfig { radius: planet_radius, sun_angle, ..Default::default() };
            let mut new_events = Vec::new();
            for tick in 1..=40_000 {
                planet.sun_angle += 0.005;
                planet.ozone_shield = ((chem_c.global_oxygen() - 20.0) / 140.0).clamp(0.05, 1.0);
                planet.greenhouse_offset = ((chem_c.global_carbon() - 80.0) * 0.06).clamp(-4.0, 8.0);
                let cur_year = start_year + (tick as f64 * 0.025);
                Self::step_simulation(&mut cells_c, &mut creatures_c, &mut plants_c, &mut props_c, &mut chem_c, &planet, 0.25, &mut max_gen, &mut max_c_gen, &mut new_events, cur_year);
                if tick % 2_000 == 0 { let _ = tx.send(FastForwardMsg::Progress(tick as f32 / 40_000.0)); }
            }
            let _ = tx.send(FastForwardMsg::Done { cells: cells_c, creatures: creatures_c, plants: plants_c, props: props_c, chem: chem_c, years_added: 1000.0, max_gen, max_c_gen, new_events });
        });
    }
}

pub fn draw_ui_system(
    mut contexts: EguiContexts,
    mut sim: ResMut<SimulationWorld>,
    planet: Res<PlanetConfig>,
    mut avatar: ResMut<AvatarState>,
    mut translator: ResMut<TranslatorState>,
) {
    let mut finished_data = None;
    let mut new_prog = None;
    if let Some(ref rx_mutex) = sim.fast_forward_rx {
        if let Ok(rx) = rx_mutex.lock() {
            while let Ok(msg) = rx.try_recv() {
                match msg {
                    FastForwardMsg::Progress(p) => new_prog = Some(p),
                    FastForwardMsg::Done { cells, creatures, plants, props, chem, years_added, max_gen, max_c_gen, new_events } => {
                        finished_data = Some((cells, creatures, plants, props, chem, years_added, max_gen, max_c_gen, new_events));
                    }
                }
            }
        }
    }
    if let Some(p) = new_prog { sim.fast_forward_progress = p; }
    if let Some((cells, creatures, plants, props, chem, years_added, max_gen, max_c_gen, new_events)) = finished_data {
        sim.cells = cells; sim.creatures = creatures; sim.plants = plants; sim.props = props;
        sim.chem = chem; sim.virtual_years += years_added; sim.max_generation = max_gen; sim.max_creature_gen = max_c_gen;
        sim.fast_forward_rx = None; sim.fast_forward_progress = 1.0;
        for ev in new_events { if !sim.event_log.contains(&ev) { sim.event_log.push(ev); } }
        let hum_cnt = sim.creatures.iter().filter(|c| c.is_humanoid()).count();
        let fires = sim.props.iter().filter(|p| p.kind == PropKind::Campfire || p.kind == PropKind::Shelter).count();
        let summary = format!("Year {:.0}: +1000 yrs | Beasts: {} | Humanoids: {} | Structures: {}", sim.virtual_years, sim.creatures.len().saturating_sub(hum_cnt), hum_cnt, fires);
        sim.event_log.push(summary);
    }

    let mut tr_msg = None;
    if let Some(ref rx_m) = translator.rx {
        if let Ok(rx) = rx_m.lock() { if let Ok(msg) = rx.try_recv() { tr_msg = Some(msg); } }
    }
    if let Some(msg) = tr_msg {
        translator.is_busy = false;
        translator.rx = None;
        match msg {
            TranslationResult::NativeToRussian { russian_text, .. } => translator.last_russian_translation = russian_text,
            TranslationResult::AvatarToNative { speaker_id, user_msg, native_phrase, meaning, reply_ru, rumor_summary, emotional_shift } => {
                translator.last_avatar_reply = reply_ru.clone();
                avatar.last_spoken_by_avatar = native_phrase;
                let (dop_d, oxy_d, cort_d) = emotional_shift;
                for cr in sim.creatures.iter_mut() {
                    if Some(cr.id) == speaker_id {
                        cr.dialogue_history.push(format!("[Возраст {:.0} л.] Небесный: '{}' -> Я: '{}'", cr.age_years, user_msg, reply_ru));
                        cr.heard_rumors.push(format!("Личный опыт: {}", rumor_summary));
                        cr.share_urge = 1.0;
                        cr.endo.dopamine = (cr.endo.dopamine + dop_d).clamp(0.0, 1.0);
                        cr.endo.oxytocin = (cr.endo.oxytocin + oxy_d).clamp(0.0, 1.0);
                        cr.endo.cortisol = (cr.endo.cortisol + cort_d).clamp(0.0, 1.0);
                    }
                    if cr.pos.distance(avatar.pos) < 22.0 {
                        cr.endo.dopamine = (cr.endo.dopamine + 0.3).min(1.0);
                        cr.brain.record_event(meaning.clone(), avatar.pos, 0.95, cr.age_years, None);
                    }
                }
            }
        }
    }

    let ctx = contexts.ctx_mut();
    if sim.fast_forward_rx.is_some() {
        egui::Window::new("Fast-Forward Evolution (+1000 Years)").collapsible(false).resizable(false).anchor(egui::Align2::CENTER_CENTER, egui::Vec2::ZERO).show(ctx, |ui| {
            ui.label("Parallel M4 Simulation running...");
            ui.add(egui::ProgressBar::new(sim.fast_forward_progress).show_percentage().animate(true));
        });
        return;
    }

    egui::Window::new("Genesis World - Evolutionary Mind & Avatar").default_pos(egui::pos2(16.0, 16.0)).show(ctx, |ui| {
        let quad_cnt = sim.creatures.iter().filter(|c| c.on_land && !c.is_humanoid()).count();
        let hum_cnt = sim.creatures.iter().filter(|c| c.is_humanoid()).count();
        let fires = sim.props.iter().filter(|p| p.kind == PropKind::Campfire || p.kind == PropKind::Torch).count();
        let shelters = sim.props.iter().filter(|p| p.kind == PropKind::Shelter).count();

        ui.heading(format!("Virtual Year: {:.1}", sim.virtual_years));
        ui.label(format!("Ocean: {} | Wild Beasts: {} | Humanoids: {}", sim.cells.len(), quad_cnt, hum_cnt));
        ui.label(format!("Fires: {} | Shelters: {} | O2: {:.0}%", fires, shelters, sim.chem.global_oxygen()));

        ui.separator();
        ui.horizontal(|ui| {
            if ui.button(if sim.paused { "Play" } else { "Pause" }).clicked() { sim.paused = !sim.paused; }
            if ui.button("1x").clicked() { sim.time_scale = 1.0; sim.paused = false; }
            if ui.button("10x").clicked() { sim.time_scale = 10.0; sim.paused = false; }
            if ui.button("+1000 Yrs").clicked() { sim.start_fast_forward(planet.radius, planet.sun_angle); }
        });

        ui.separator();
        if !avatar.active {
            if ui.button("Descend as Avatar (Спуститься на планету)").clicked() {
                avatar.descend_near(&sim.creatures, &planet);
            }
        } else {
            ui.horizontal(|ui| {
                ui.strong("AVATAR MODE (WASD to walk)");
                if ui.button("Return to Orbit").clicked() { avatar.active = false; }
            });
            ui.horizontal(|ui| {
                let mut m_opt = None;
                if ui.button("[1] Healing Light").clicked() { m_opt = Some(MiracleKind::HealingLight); }
                if ui.button("[2] Grow Trees").clicked() { m_opt = Some(MiracleKind::GiftOfTrees); }
                if ui.button("[3] Sky Fire").clicked() { m_opt = Some(MiracleKind::SkyFire); }
                if let Some(mk) = m_opt {
                    let year = sim.virtual_years;
                    let SimulationWorld { ref mut creatures, ref mut plants, ref mut props, ref mut event_log, .. } = *sim;
                    avatar.cast_miracle(mk, creatures, plants, props, &planet, event_log, year);
                }
            });
            ui.horizontal(|ui| {
                let resp = ui.add(egui::TextEdit::singleline(&mut translator.input_text).hint_text("Напиши вопрос жителю..."));
                let enter_pressed = resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                if (ui.button("Speak (LLM)").clicked() || enter_pressed) && !translator.is_busy {
                    let msg = translator.input_text.clone();
                    let target_cr = sim.selected_creature_id
                        .and_then(|cid| sim.creatures.iter().find(|c| c.id == cid))
                        .or_else(|| sim.creatures.iter().min_by(|a, b| a.pos.distance(avatar.pos).partial_cmp(&b.pos.distance(avatar.pos)).unwrap_or(std::cmp::Ordering::Equal)));
                    let temp_here = target_cr.map(|c| planet.local_temperature(c.pos)).unwrap_or(20.0);
                    let season_here = target_cr.map(|c| planet.season_name(c.pos)).unwrap_or("Лето");
                    translator.request_avatar_speak(msg, target_cr, &sim.creatures, temp_here, season_here.to_string());
                    translator.input_text.clear();
                }
            });
            if !translator.last_avatar_reply.is_empty() {
                ui.horizontal(|ui| { ui.label(format!("Tribe Response: {}", translator.last_avatar_reply)); if translator.is_busy && ui.button("Reset").clicked() { translator.is_busy = false; } });
            }
        }

        ui.separator();
        if let Some(cid) = sim.selected_creature_id {
            if let Some(cr) = sim.creatures.iter().find(|c| c.id == cid).cloned() {
                let sex = if cr.is_female { "Female" } else { "Male" };
                let role = cr.brain.emergent_role(&cr.endo, cr.age_years);
                let (rain, storm) = planet.local_weather(cr.pos);
                let emo = cr.endo.emotions(storm * 0.5);
                let friends_cnt = cr.brain.social_trust.values().filter(|&&v| v > 0.4).count();

                ui.horizontal(|ui| {
                    ui.strong(format!("{} '{}' (#{}) | Tribe #{} | {}", role, cr.self_name, cr.id % 10000, cr.tribe_id, sex));
                    if ui.button("X").clicked() { sim.selected_creature_id = None; sim.follow_selected = false; }
                });
                ui.label(format!("Bio: {}", cr.brain.autobiography(&cr.self_name, cr.age_years, &cr.endo)));
                ui.label(format!("Mind: {} | Causal Links: {} | Season: {} ({:.1} C)", cr.brain.mind_stage(), cr.lexicon.causal_links.len(), planet.season_name(cr.pos), planet.local_temperature(cr.pos)));
                ui.label(format!("Body Physics -> Temp: {:.1} C | Hydration: {:.0}% | PredErr: {:.2}", cr.body_temp_c, cr.hydration * 100.0, cr.brain.prediction_error));
                ui.strong(format!("Conscious Focus: {}", cr.brain.conscious_focus));
                ui.label(format!("Self-Model: {}", cr.brain.self_model_state));
                ui.label(format!("Mental Horizon: {} | Doubt: {:.2}", cr.brain.future_simulation, cr.brain.epistemic_doubt));
                ui.label(format!("Internal Debate: {}", cr.brain.internal_debate));
                ui.label(format!("Self-Esteem: {:.0}% | Cognitive Fatigue: {:.0}% | Place Cells: {}", cr.brain.self_esteem * 100.0, cr.brain.mental_fatigue * 100.0, cr.brain.place_cells.len()));
                if !cr.lexicon.abstract_concepts.is_empty() {
                    let abs_list: Vec<String> = cr.lexicon.abstract_concepts.iter().map(|(cat, w)| format!("{} ({})", w, cat)).collect();
                    ui.label(format!("Abstract Concepts: {}", abs_list.join("; ")));
                }
                ui.label(format!("Feelings -> Love:{:.2} Grief:{:.2} Curiosity:{:.2} Anger:{:.2} Awe:{:.2}", emo.love, emo.grief, emo.curiosity, emo.anger, emo.awe));
                ui.label(format!("Friends: {} | Rep: {:.1} | Memories: {}/500 | Talks: {}", friends_cnt, cr.brain.reputation, cr.brain.memories.len(), cr.dialogue_history.len()));
                ui.label(format!("Psyche: {} | Mask: {}", cr.brain.defense_state(), cr.social_mask()));
                ui.strong(format!("Inner Thought: {}", cr.brain.inner_monologue));
                ui.label(format!("Past Memory: {}", cr.brain.recalled_past));
                if !cr.partner_name.is_empty() {
                    ui.label(format!("Family Partner: {}", cr.partner_name));
                }
                if let Some(ref fb) = cr.brain.active_flashback {
                    ui.strong(format!("! {}", fb));
                }
                if !cr.brain.last_dream.is_empty() {
                    ui.label(format!("Last Dream: {}", cr.brain.last_dream));
                }
                if let Some(last_r) = cr.heard_rumors.last() {
                    ui.label(format!("Tribe Lore ({}): {}", cr.heard_rumors.len(), last_r));
                }
                if !cr.last_spoken_word.is_empty() {
                    ui.strong(format!("Speech: '{}' -> [{}]", cr.last_spoken_word, cr.last_spoken_meaning));
                }
                if !cr.lexicon.entries.is_empty() {
                    let dict: Vec<String> = cr.lexicon.entries.iter().rev().take(4).map(|e| format!("{} ({})", e.word, e.meaning.describe())).collect();
                    ui.label(format!("Lexicon ({}): {}", cr.lexicon.entries.len(), dict.join("; ")));
                }
                ui.horizontal(|ui| {
                    ui.checkbox(&mut sim.follow_selected, "Follow");
                    if ui.button("Translate Mind (LLM)").clicked() {
                        translator.request_translate_resident(&cr, planet.local_temperature(cr.pos), rain, planet.season_name(cr.pos).to_string());
                    }
                });
                if translator.last_translated_creature_id == Some(cr.id) && !translator.last_russian_translation.is_empty() {
                    ui.strong(format!("LLM Translation: {}", translator.last_russian_translation));
                }
            } else {
                ui.label("Selected individual died!");
                if ui.button("Clear").clicked() { sim.selected_creature_id = None; sim.follow_selected = false; }
            }
        } else {
            ui.label("RMB Click on any resident to inspect Mind Evolution & LLM Translation!");
        }

        ui.separator();
        egui::ScrollArea::vertical().max_height(60.0).show(ui, |ui| {
            for line in sim.event_log.iter().rev() { ui.label(line); }
        });
    });
}
