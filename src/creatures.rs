use crate::biology::Genome;
use crate::brain::{BrainNet, EndocrineSystem};
use crate::chemistry::{ChemistryGrid, ElementPool};
use crate::language::{Lexicon, MeaningVector};
use crate::planet::PlanetConfig;
use bevy::prelude::*;
use rand::Rng;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlantKind { Grass, FruitTree, MedicinalHerb }

#[derive(Clone, Debug)]
pub struct Plant {
    pub id: u64,
    pub pos: Vec3,
    pub energy: f32,
    pub kind: PlantKind,
    pub height: f32,
    pub max_height: f32,
    pub burning: f32,
}

impl Plant {
    pub fn grow(&mut self, dt: f32, light: f32, rain: f32) {
        if self.burning > 0.0 {
            self.burning = (self.burning - dt * (1.0 + rain * 3.0)).max(0.0);
            self.energy = (self.energy - 4.0 * dt).max(2.0);
            return;
        }
        let max_e = match self.kind { PlantKind::FruitTree => 95.0, PlantKind::MedicinalHerb => 55.0, PlantKind::Grass => 45.0 };
        let rain_boost = 1.0 + rain * 1.5;
        if light > 0.15 {
            self.energy = (self.energy + 1.8 * light * rain_boost * dt).min(max_e);
            if self.height < self.max_height && self.energy > 30.0 {
                self.height = (self.height + 0.08 * light * rain_boost * dt).min(self.max_height);
            }
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PropKind { Stone, Stick, Campfire, Shelter, Torch }

#[derive(Clone, Debug)]
pub struct WorldProp { pub id: u64, pub pos: Vec3, pub kind: PropKind, pub held_by: Option<u64>, pub fuel: f32 }

#[derive(Clone, Debug)]
pub struct Creature {
    pub id: u64, pub self_name: String,
    pub parent_id: Option<u64>,
    pub parent_name: String,
    pub dialogue_history: Vec<String>,
    pub heard_rumors: Vec<String>,
    pub share_urge: f32,
    pub body_temp_c: f32,
    pub hydration: f32,
    pub partner_id: Option<u64>,
    pub partner_name: String, pub tribe_id: u32, pub is_female: bool, pub pos: Vec3,
    pub forward: Vec3, pub vel: Vec3, pub energy: f32, pub age_years: f32, pub generation: u32,
    pub segments: u8, pub bipedal_ratio: f32, pub has_hands: bool, pub holding_prop: Option<u64>,
    pub on_land: bool, pub genome: Genome, pub endo: EndocrineSystem, pub brain: BrainNet,
    pub lexicon: Lexicon, pub body_elements: ElementPool, pub last_spoken_word: String,
    pub last_spoken_vec: Option<MeaningVector>, pub last_spoken_meaning: String,
}

impl Creature {
    pub fn from_evolved_cell(pos: Vec3, genome: Genome, elems: ElementPool, gen: u32, rng: &mut impl Rng) -> Self {
        let up = pos.normalize_or_zero();
        let fwd = Vec3::Y.cross(up).normalize_or_zero();
        let mut endo = EndocrineSystem::default();
        endo.dopamine = 0.5;
        let tribe = rng.gen_range(1..=6);
        Self {
            id: rng.gen(), self_name: Lexicon::invent_word(tribe, rng),
            parent_id: None,
            parent_name: "Первопредок из океана".to_string(),
            dialogue_history: Vec::new(),
            heard_rumors: Vec::new(),
            share_urge: 0.0,
            body_temp_c: 36.8,
            hydration: 1.0,
            partner_id: None,
            partner_name: String::new(), tribe_id: tribe,
            is_female: rng.gen_bool(0.5), pos, forward: if fwd.length_squared() > 0.1 { fwd } else { Vec3::X },
            vel: Vec3::ZERO, energy: 140.0, age_years: 1.0, generation: gen, segments: rng.gen_range(4..=7),
            bipedal_ratio: 0.0, has_hands: false, holding_prop: None, on_land: false, genome, endo,
            brain: BrainNet::random(rng), lexicon: Lexicon::default(), body_elements: elems,
            last_spoken_word: String::new(), last_spoken_vec: None, last_spoken_meaning: String::new(),
        }
    }
    pub fn social_mask(&self) -> &'static str {
        let min_trust = self.brain.social_trust.values().copied().fold(0.0_f32, f32::min);
        if self.brain.temperament.empathy < 0.38 && (self.endo.cortisol > 0.55 || min_trust < -0.35) {
            "Лживая учтивость (скрывает обиду/страх)"
        } else if self.brain.dissonance > 0.55 {
            "Защитная закрытость (прячет внутренний разлад)"
        } else {
            "Искренность (говорит то, что чувствует)"
        }
    }

    pub fn is_humanoid(&self) -> bool { self.on_land && self.bipedal_ratio > 0.65 && self.has_hands }
}


impl Creature {
    pub fn update(
        &mut self,
        dt: f32,
        planet: &PlanetConfig,
        chem: &mut ChemistryGrid,
        plants: &mut Vec<Plant>,
        props: &mut Vec<WorldProp>,
        allies_near: f32,
        kids_near: f32,
        predator_dir: Option<Vec3>,
        heard_word: Option<(MeaningVector, String)>,
        rng: &mut impl Rng,
    ) -> Option<Creature> {
        self.age_years += dt * 0.25;
        self.share_urge = (self.share_urge - 0.015 * dt).max(0.0);
        let up = self.pos.normalize_or_zero();
        let h_ground = planet.sample_height(up);
        self.on_land = h_ground > 0.0;
        let (rain, storm) = planet.local_weather(self.pos);
        let mut temp = planet.local_temperature(self.pos);
        let local_o2 = planet.local_air_oxygen(self.pos, chem.global_oxygen());

        let mut near_fire = 0.0_f32;
        for pr in props.iter() {
            if (pr.kind == PropKind::Campfire || pr.kind == PropKind::Torch) && pr.fuel > 0.0 && pr.pos.distance(self.pos) < 9.0 {
                temp += 14.0;
                near_fire = 1.0;
                self.brain.exp_fire_care += 0.04 * dt;
            }
        }
        if h_ground > 2.2 { self.brain.exp_exploring += 0.05 * dt; }

        let sun_dot = up.dot(planet.sun_direction());
        let vision_range = if self.on_land {
            (8.0 + sun_dot.max(0.0) * 24.0 + near_fire * 18.0) * (1.0 - rain * 0.35)
        } else { 16.0 };

        let danger: f32 = if predator_dir.is_some() { (0.65 + self.brain.temperament.neuroticism * 0.45 - self.brain.temperament.boldness * 0.25).clamp(0.2, 1.0) } else { 0.0 };
        // Физика терморегуляции тела: метаболическое тепло + мышцы + костёр - конвекция и намокание под дождём
        let heat_production = 0.45 + self.vel.length() * 0.12 + self.endo.thyroxine * 0.4 + near_fire * 0.85;
        let wet_cooling = 1.0 + rain * 1.8 + if !self.on_land { 1.5 } else { 0.0 };
        let heat_loss = ((self.body_temp_c - temp).max(-5.0) * 0.028) * wet_cooling;
        self.body_temp_c = (self.body_temp_c + (heat_production - heat_loss) * 0.15 * dt).clamp(31.0, 41.5);

        // Водно-солевой баланс (обезвоживание в жару и при беге, пополнение у воды и из плодов)
        if !self.on_land || h_ground < 0.25 {
            self.hydration = (self.hydration + 0.25 * dt).min(1.0);
        } else {
            let sweat = (0.004 + (temp - 24.0).max(0.0) * 0.0008 + self.vel.length() * 0.0015) * dt;
            self.hydration = (self.hydration - sweat).max(0.1);
        }

        let thermal_pain = if self.body_temp_c < 35.0 { (35.0 - self.body_temp_c) * 0.25 }
            else if self.body_temp_c > 39.2 { (self.body_temp_c - 39.2) * 0.3 }
            else { 0.0 };
        let thirst_pain = if self.hydration < 0.35 { (0.35 - self.hydration) * 0.8 } else { 0.0 };
        let pain_input = (thermal_pain + thirst_pain + if storm > 0.7 && rng.gen_bool(0.005) { 0.35 } else { 0.0 }).clamp(0.0, 1.0);

        self.endo.update(dt, self.genome.receptor_sensitivity, self.is_female, self.age_years, self.energy, temp, sun_dot, local_o2, danger, pain_input, allies_near, kids_near, &self.body_elements);

        if self.is_humanoid() && self.endo.anandamide > 0.65 && self.endo.dopamine > 0.65 && self.brain.cognitive_dims < 18 && rng.gen_bool(0.004) {
            self.brain.cognitive_dims += 1;
        }
        let all_axes = [
            (self.endo.ghrelin * 0.85 - self.endo.leptin * 0.4).clamp(-1.0, 1.0),
            (danger + self.endo.adrenaline * 0.6).clamp(-1.0, 1.0),
            (allies_near + self.endo.oxytocin * 0.5).clamp(-1.0, 1.0),
            ((temp - 18.0) / 18.0 + near_fire * 0.5).clamp(-1.0, 1.0),
            (self.endo.anandamide * 0.5 + storm * 0.5 + near_fire * 0.4).clamp(-1.0, 1.0),
            (self.vel.length() * 0.2 - self.endo.melatonin * 0.8).clamp(-1.0, 1.0),
            ((self.endo.orexin - self.endo.melatonin) * 0.8).clamp(-1.0, 1.0),
            (if self.holding_prop.is_some() { 0.85 } else { self.brain.exp_fire_care * 0.4 }).clamp(-1.0, 1.0),
            ((self.endo.anandamide * 0.6 + self.endo.serotonin * 0.4) * (1.0 - danger)).clamp(-1.0, 1.0),
            ((self.endo.dynorphin * 0.7 + (self.age_years - 55.0).max(0.0) * 0.03)).clamp(-1.0, 1.0),
            ((self.endo.serotonin * 0.6 + self.endo.testosterone * 0.3 - self.endo.cortisol * 0.4)).clamp(-1.0, 1.0),
            ((self.bipedal_ratio * 0.5 + self.brain.memories.len() as f32 * 0.02)).clamp(-1.0, 1.0),
            ((self.endo.anandamide * 0.8 - self.endo.ghrelin * 0.5)).clamp(-1.0, 1.0),
            ((self.endo.serotonin * 0.7 + allies_near * 0.4 - danger)).clamp(-1.0, 1.0),
            ((self.endo.acetylcholine * 0.8 + self.brain.exp_exploring * 0.3)).clamp(-1.0, 1.0),
            ((self.endo.oxytocin * 0.6 + self.endo.prolactin * 0.5)).clamp(-1.0, 1.0),
        ];
        let take_dims = self.brain.cognitive_dims.min(all_axes.len());
        let current_meaning = MeaningVector(all_axes[..take_dims].to_vec());

        if let Some((speaker_vec, ref word)) = heard_word {
            let fire_bonus = if near_fire > 0.5 { 1.5 } else { 1.0 };
            let plasticity = (if self.age_years < 16.0 { 1.5 } else { 0.75 }) * (0.5 + self.body_elements.zn) * fire_bonus;
            self.lexicon.hear_sentence(word, &speaker_vec, &current_meaning, plasticity);
            self.brain.record_event(speaker_vec, self.pos, 0.55, self.age_years, None);
        }
        if self.endo.melatonin > 0.65 && rng.gen_bool(0.05) { self.brain.sleep_consolidate(&mut self.endo, &mut self.lexicon, self.age_years); }

        let mut nearest_food_vec = Vec3::ZERO;
        let mut nearest_food_dist = 999.0_f32;
        let mut nearest_food_idx = None;
        let mut is_high_fruit = false;
        let mut burning_tree_idx = None;

        for (idx, p) in plants.iter().enumerate() {
            let d = self.pos.distance(p.pos);
            if p.burning > 0.0 && d < 16.0 { burning_tree_idx = Some(idx); near_fire = 1.0; }
            if p.energy < 6.0 { continue; }
            if d < nearest_food_dist && d < vision_range {
                nearest_food_dist = d;
                nearest_food_vec = (p.pos - self.pos).reject_from_normalized(up).normalize_or_zero();
                nearest_food_idx = Some(idx);
                is_high_fruit = p.kind == PlantKind::FruitTree && p.height > 1.7;
            }
        }

        let mem_food_vec = if nearest_food_idx.is_none() && self.endo.ghrelin > 0.45 {
            self.brain.recall_location(MeaningVector(vec![0.8, 0.0, 0.0, 0.0, 0.0, 0.0]))
                .map(|loc| (loc - self.pos).reject_from_normalized(up).normalize_or_zero())
        } else { None };
        let food_angle = if nearest_food_idx.is_some() { self.forward.cross(nearest_food_vec).dot(up) }
            else if let Some(mv) = mem_food_vec { self.forward.cross(mv).dot(up) }
            else { 0.0 };
        let food_dist_norm = if nearest_food_idx.is_some() { (1.0 - nearest_food_dist / vision_range.max(1.0)).clamp(0.0, 1.0) } else { 0.0 };
        let danger_angle = if let Some(p_dir) = predator_dir { self.forward.cross(p_dir).dot(up) } else { 0.0 };

        let inputs = [
            food_angle, food_dist_norm, if is_high_fruit { 1.0 } else { 0.0 }, danger_angle, danger,
            ((allies_near + self.share_urge * 0.6) * (0.6 + self.brain.temperament.sociability * 0.6)).clamp(0.0, 1.0), self.endo.ghrelin, self.endo.adrenaline, self.endo.oxytocin,
            self.endo.melatonin, if self.on_land { 1.0 } else { -1.0 }, (temp / 40.0).clamp(0.0, 1.0),
            rain, (local_o2 / 150.0).clamp(0.0, 1.5), self.endo.substance_p, near_fire,
        ];

        if self.is_humanoid() && rng.gen_bool(0.18) {
            let local_valence = (self.endo.dopamine + self.endo.serotonin - self.endo.cortisol - self.endo.substance_p).clamp(-1.0, 1.0);
            self.brain.update_hippocampus_and_esteem(self.pos, local_valence, &mut self.endo, near_fire > 0.5, dt * 5.0);
            self.brain.update_predictive_workspace(inputs, &mut self.endo, self.age_years, self.energy, self.body_temp_c, self.body_elements.zn);
            // Спонтанный инсайт у очага после умственного напряжения
            if near_fire > 0.5 && self.brain.mental_fatigue > 0.45 && rng.gen_bool(0.02) && self.lexicon.entries.len() >= 2 {
                let w1 = self.lexicon.entries[rng.gen_range(0..self.lexicon.entries.len())].word.clone();
                let w2 = self.lexicon.entries[rng.gen_range(0..self.lexicon.entries.len())].word.clone();
                self.lexicon.record_causality(&w1, &w2, 0.45);
                self.endo.anandamide = (self.endo.anandamide + 0.3).min(1.0);
            }
        }
        let na_k_ok = self.body_elements.na > 0.6 && self.body_elements.k > 0.6 && self.hydration > 0.3;
        let out = if self.bipedal_ratio > 0.4 { self.brain.imagine_and_decide(inputs, &self.endo, na_k_ok) }
            else { self.brain.forward(inputs, &self.endo, na_k_ok) };

        let impulse_damp = 1.0 - (self.brain.willpower * 0.35);
        let turn = (out[1] * impulse_damp).clamp(-0.6, 0.6) * 1.1 * dt;
        self.forward = (Quat::from_axis_angle(up, turn) * self.forward).reject_from_normalized(up).normalize_or_zero();
        if self.forward.length_squared() < 0.1 { self.forward = Vec3::Y.cross(up).normalize_or_zero(); }

        let quadruped_speed_bonus = 1.25 - self.bipedal_ratio * 0.35;
        let age_factor = if self.age_years < 10.0 { 0.7 } else if self.age_years > 55.0 { 0.75 } else { 1.0 };
        let sleep_slow = 1.0 - self.endo.melatonin * 0.65;
        let muscle_power = (1.0 + self.endo.adrenaline * 0.45 + self.endo.testosterone * 0.25) * (1.0 + self.endo.erythropoietin * 0.25);
        let move_speed = (out[0].max(-0.3) + 0.35) * self.genome.speed * quadruped_speed_bonus * age_factor * muscle_power * sleep_slow;
        self.vel = self.forward * move_speed;
        self.pos += self.vel * dt;

        let new_up = self.pos.normalize_or_zero();
        let new_h = planet.sample_height(new_up);
        if (self.on_land && self.bipedal_ratio > 0.2 && new_h <= 0.05) || new_h > 4.2 || (new_h - h_ground) > 0.35 {
            self.pos -= self.vel * dt * 1.2;
            self.forward = (-self.forward + Vec3::Y.cross(up) * 0.5).reject_from_normalized(up).normalize_or_zero();
        } else if new_h > 0.0 && planet.ozone_shield < 0.65 {
            self.pos -= self.vel * dt * 1.5;
        } else {
            let target_r = if new_h > 0.0 { planet.radius + new_h } else { planet.radius - 0.15 };
            self.pos = new_up * target_r;
        }
        self.forward = self.forward.reject_from_normalized(new_up).normalize_or_zero();

        if let Some(f_idx) = nearest_food_idx {
            if nearest_food_dist < 2.3 {
                let reach_height = 0.6 + self.bipedal_ratio * 2.3 + if self.holding_prop.is_some() { 1.0 } else { 0.0 };
                if !is_high_fruit || reach_height > 1.65 || out[2] > 0.25 {
                    let bite = (18.0 * dt).min(plants[f_idx].energy);
                    if plants[f_idx].kind == PlantKind::MedicinalHerb {
                        self.brain.health = (self.brain.health + 0.35).min(1.0);
                        self.endo.cortisol = (self.endo.cortisol - 0.25).max(0.0);
                        self.brain.exp_fire_care += 0.25 * dt;
                    }
                    plants[f_idx].energy -= bite;
                    self.energy += bite * 2.2;
                    self.hydration = (self.hydration + bite * 0.015).min(1.0);
                    self.body_elements.c += bite * 0.3;
                    self.body_elements.n += bite * 0.15;
                    self.body_elements.p += bite * 0.1;
                    self.body_elements.na += bite * 0.1;
                    self.body_elements.k += bite * 0.1;
                    self.body_elements.ca += bite * 0.12;
                    self.body_elements.i += bite * 0.02;
                    self.endo.dopamine = (self.endo.dopamine + 0.45).min(1.0);
                    self.brain.exp_foraging += 0.15 * dt;
                    self.brain.hebbian_learn(1.0, self.body_elements.zn);
                    self.brain.record_event(MeaningVector(vec![0.9, 0.0, 0.2, 0.1, 0.2, 0.0]), self.pos, 0.8, self.age_years, None);
                    if is_high_fruit && self.genome.predation_gene < 0.42 && self.genome.receptor_sensitivity > 0.95 {
                        self.bipedal_ratio = (self.bipedal_ratio + 0.035).min(1.0);
                        if self.bipedal_ratio > 0.55 { self.has_hands = true; }
                    }
                }
            }
        }

        if self.genome.predation_gene > 0.5 && self.endo.orexin > 0.5 && out[3] > 0.35 {
            self.brain.exp_hunting += 0.12 * dt;
        }

        if self.on_land && (self.has_hands || self.bipedal_ratio > 0.4) {
            if self.holding_prop.is_none() && out[2] > 0.3 {
                for prop in props.iter_mut() {
                    if prop.held_by.is_none() && (prop.kind == PropKind::Stone || prop.kind == PropKind::Stick) && prop.pos.distance(self.pos) < 2.2 {
                        prop.held_by = Some(self.id);
                        self.holding_prop = Some(prop.id);
                        self.has_hands = true;
                        self.endo.dopamine = (self.endo.dopamine + 0.35).min(1.0);
                        break;
                    }
                }
            } else if let Some(pid) = self.holding_prop {
                if let Some(p_idx) = props.iter().position(|p| p.id == pid) {
                    props[p_idx].pos = self.pos + new_up * (0.6 + self.bipedal_ratio * 0.8) + self.forward * 0.5;
                    if props[p_idx].kind == PropKind::Stick && burning_tree_idx.is_some() && self.endo.cortisol < 0.55 {
                        props[p_idx].kind = PropKind::Torch;
                        props[p_idx].fuel = 90.0;
                        self.endo.dopamine = 1.0;
                        self.brain.exp_fire_care += 0.5;
                        self.brain.record_event(MeaningVector(vec![0.0, 0.1, 0.4, 0.9, 0.8, 0.0]), self.pos, 0.95, self.age_years, None);
                    } else if self.is_humanoid() && allies_near > 0.3 && out[3] > 0.4 && props.len() < 320 {
                        if props[p_idx].kind == PropKind::Torch || (self.brain.exp_fire_care > 0.3 && self.endo.thyroxine > 0.55) {
                            props[p_idx].held_by = None;
                            props[p_idx].kind = PropKind::Campfire;
                            props[p_idx].fuel = 280.0;
                            props[p_idx].pos = self.pos + self.forward * 1.5;
                            self.holding_prop = None;
                        } else if props[p_idx].kind == PropKind::Stone && props.iter().filter(|x| x.kind == PropKind::Shelter).count() < 65 {
                            props[p_idx].held_by = None;
                            props[p_idx].kind = PropKind::Shelter;
                            props[p_idx].fuel = 250.0;
                            props[p_idx].pos = self.pos + self.forward * 1.5;
                            self.holding_prop = None;
                        }
                    }
                }
            }
        }

        if self.is_humanoid() && out[4] > 0.28 {
            let prev_v = self.last_spoken_vec.clone();
            let (sentence, gloss) = self.lexicon.compose_causal_thought(
                prev_v.as_ref(),
                &current_meaning,
                &self.self_name,
                self.tribe_id,
                &self.brain.conscious_focus,
                rng,
            );
            self.last_spoken_word = sentence;
            self.last_spoken_vec = Some(current_meaning.clone());
            self.last_spoken_meaning = gloss;
        }

        if self.is_humanoid() {
            self.brain.process_dissonance_and_defenses(&mut self.endo, dt);
            self.brain.generate_free_thought(current_meaning.clone(), &self.lexicon, self.age_years);
        }

        let sec = ChemistryGrid::sector_index(self.pos);
        if chem.sectors[sec].na > 0.2 {
            chem.sectors[sec].na -= 0.05 * dt;
            self.body_elements.na += 0.05 * dt;
            self.body_elements.k += 0.05 * dt;
        }

        if self.on_land && temp < 6.0 && self.endo.cortisol > 0.6 && self.body_elements.zn < 0.4 {
            self.brain.health = (self.brain.health - 0.012 * dt).max(0.2);
        } else {
            self.brain.health = (self.brain.health + 0.008 * dt).min(1.0);
        }
        let gravity_cost = if self.on_land { 0.85 } else { 0.65 } * (1.35 - self.brain.health * 0.35);
        self.energy -= self.genome.metabolism * gravity_cost * (0.42 + move_speed * 0.14) * sleep_slow * dt;

        if self.age_years > 12.0 && self.age_years < 58.0 && self.energy > 125.0 && self.body_elements.c > 9.0 {
            self.energy *= 0.48;
            self.body_elements.c *= 0.48;
            self.body_elements.ca *= 0.48;
            let mut child_genome = self.genome.mutate(rng, self.body_elements.zn);
            child_genome.speed = child_genome.speed.clamp(1.2, 8.5);
            let child_bipedal = if self.genome.predation_gene > 0.42 { (self.bipedal_ratio * 0.8).clamp(0.0, 0.25) } else { (self.bipedal_ratio + rng.gen_range(-0.04..0.05)).clamp(0.0, 1.0) };
            let child_segs = if rng.gen_bool(0.15) { (self.segments as i8 + rng.gen_range(-1..=1)).clamp(3, 10) as u8 } else { self.segments };

            return Some(Creature {
                id: rng.gen(), self_name: Lexicon::invent_word(self.tribe_id, rng), parent_id: Some(self.id), parent_name: self.self_name.clone(), dialogue_history: Vec::new(),
            heard_rumors: self.heard_rumors.iter().rev().take(3).map(|r| format!("Предание предков (от {}): {}", self.self_name, r)).collect(),
            share_urge: 0.0,
            body_temp_c: 36.8,
            hydration: 1.0,
            partner_id: None,
            partner_name: String::new(), tribe_id: self.tribe_id,
                is_female: rng.gen_bool(0.5), pos: self.pos - self.forward * 1.2, forward: self.forward,
                vel: Vec3::ZERO, energy: self.energy, age_years: 0.5, generation: self.generation + 1,
                segments: child_segs, bipedal_ratio: child_bipedal, has_hands: child_bipedal > 0.55 || self.has_hands,
                holding_prop: None, on_land: self.on_land, genome: child_genome, endo: self.endo,
                brain: self.brain.mutate(rng, self.body_elements.zn), lexicon: self.lexicon.inherit_partial(rng),
                body_elements: self.body_elements, last_spoken_word: String::new(),
                last_spoken_vec: None, last_spoken_meaning: String::new(),
            });
        }
        if let Some(f_idx) = nearest_food_idx {
            if nearest_food_dist < 2.3 {
                let reach_height = 0.6 + self.bipedal_ratio * 2.3 + if self.holding_prop.is_some() { 1.0 } else { 0.0 };
                if !is_high_fruit || reach_height > 1.65 || out[2] > 0.25 {
                    let bite = (18.0 * dt).min(plants[f_idx].energy);
                    if plants[f_idx].kind == PlantKind::MedicinalHerb {
                        self.brain.health = (self.brain.health + 0.35).min(1.0);
                        self.endo.cortisol = (self.endo.cortisol - 0.25).max(0.0);
                        self.brain.exp_fire_care += 0.25 * dt;
                    }
                    plants[f_idx].energy -= bite;
                    self.energy += bite * 2.2;
                    self.hydration = (self.hydration + bite * 0.015).min(1.0);
                    self.body_elements.c += bite * 0.3;
                    self.body_elements.n += bite * 0.15;
                    self.body_elements.p += bite * 0.1;
                    self.body_elements.na += bite * 0.1;
                    self.body_elements.k += bite * 0.1;
                    self.body_elements.ca += bite * 0.12;
                    self.body_elements.i += bite * 0.02;
                    self.endo.dopamine = (self.endo.dopamine + 0.45).min(1.0);
                    self.brain.exp_foraging += 0.15 * dt;
                    self.brain.hebbian_learn(1.0, self.body_elements.zn);
                    self.brain.record_event(MeaningVector(vec![0.9, 0.0, 0.2, 0.1, 0.2, 0.0]), self.pos, 0.8, self.age_years, None);
                    if is_high_fruit && self.genome.predation_gene < 0.42 && self.genome.receptor_sensitivity > 0.95 {
                        self.bipedal_ratio = (self.bipedal_ratio + 0.035).min(1.0);
                        if self.bipedal_ratio > 0.55 { self.has_hands = true; }
                    }
                }
            }
        }

        if self.genome.predation_gene > 0.5 && self.endo.orexin > 0.5 && out[3] > 0.35 {
            self.brain.exp_hunting += 0.12 * dt;
        }

        if self.on_land && (self.has_hands || self.bipedal_ratio > 0.4) {
            if self.holding_prop.is_none() && out[2] > 0.3 {
                for prop in props.iter_mut() {
                    if prop.held_by.is_none() && (prop.kind == PropKind::Stone || prop.kind == PropKind::Stick) && prop.pos.distance(self.pos) < 2.2 {
                        prop.held_by = Some(self.id);
                        self.holding_prop = Some(prop.id);
                        self.has_hands = true;
                        self.endo.dopamine = (self.endo.dopamine + 0.35).min(1.0);
                        break;
                    }
                }
            } else if let Some(pid) = self.holding_prop {
                if let Some(p_idx) = props.iter().position(|p| p.id == pid) {
                    props[p_idx].pos = self.pos + new_up * (0.6 + self.bipedal_ratio * 0.8) + self.forward * 0.5;
                    if props[p_idx].kind == PropKind::Stick && burning_tree_idx.is_some() && self.endo.cortisol < 0.55 {
                        props[p_idx].kind = PropKind::Torch;
                        props[p_idx].fuel = 90.0;
                        self.endo.dopamine = 1.0;
                        self.brain.exp_fire_care += 0.5;
                        self.brain.record_event(MeaningVector(vec![0.0, 0.1, 0.4, 0.9, 0.8, 0.0]), self.pos, 0.95, self.age_years, None);
                    } else if self.is_humanoid() && allies_near > 0.3 && out[3] > 0.4 && props.len() < 320 {
                        if props[p_idx].kind == PropKind::Torch || (self.brain.exp_fire_care > 0.3 && self.endo.thyroxine > 0.55) {
                            props[p_idx].held_by = None;
                            props[p_idx].kind = PropKind::Campfire;
                            props[p_idx].fuel = 280.0;
                            props[p_idx].pos = self.pos + self.forward * 1.5;
                            self.holding_prop = None;
                        } else if props[p_idx].kind == PropKind::Stone && props.iter().filter(|x| x.kind == PropKind::Shelter).count() < 65 {
                            props[p_idx].held_by = None;
                            props[p_idx].kind = PropKind::Shelter;
                            props[p_idx].fuel = 250.0;
                            props[p_idx].pos = self.pos + self.forward * 1.5;
                            self.holding_prop = None;
                        }
                    }
                }
            }
        }

        if self.is_humanoid() && out[4] > 0.28 {
            let prev_v = self.last_spoken_vec.clone();
            let (sentence, gloss) = self.lexicon.compose_causal_thought(
                prev_v.as_ref(),
                &current_meaning,
                &self.self_name,
                self.tribe_id,
                &self.brain.conscious_focus,
                rng,
            );
            self.last_spoken_word = sentence;
            self.last_spoken_vec = Some(current_meaning.clone());
            self.last_spoken_meaning = gloss;
        }

        if self.is_humanoid() {
            self.brain.generate_free_thought(current_meaning.clone(), &self.lexicon, self.age_years);
        }

        let sec = ChemistryGrid::sector_index(self.pos);
        if chem.sectors[sec].na > 0.2 {
            chem.sectors[sec].na -= 0.05 * dt;
            self.body_elements.na += 0.05 * dt;
            self.body_elements.k += 0.05 * dt;
        }

        if self.on_land && temp < 6.0 && self.endo.cortisol > 0.6 && self.body_elements.zn < 0.4 {
            self.brain.health = (self.brain.health - 0.012 * dt).max(0.2);
        } else {
            self.brain.health = (self.brain.health + 0.008 * dt).min(1.0);
        }
        let gravity_cost = if self.on_land { 0.85 } else { 0.65 } * (1.35 - self.brain.health * 0.35);
        self.energy -= self.genome.metabolism * gravity_cost * (0.42 + move_speed * 0.14) * sleep_slow * dt;

        if self.age_years > 12.0 && self.age_years < 58.0 && self.energy > 125.0 && self.body_elements.c > 9.0 {
            self.energy *= 0.48;
            self.body_elements.c *= 0.48;
            self.body_elements.ca *= 0.48;
            let mut child_genome = self.genome.mutate(rng, self.body_elements.zn);
            child_genome.speed = child_genome.speed.clamp(1.2, 8.5);
            let child_bipedal = if self.genome.predation_gene > 0.42 { (self.bipedal_ratio * 0.8).clamp(0.0, 0.25) } else { (self.bipedal_ratio + rng.gen_range(-0.04..0.05)).clamp(0.0, 1.0) };
            let child_segs = if rng.gen_bool(0.15) { (self.segments as i8 + rng.gen_range(-1..=1)).clamp(3, 10) as u8 } else { self.segments };

            return Some(Creature {
                id: rng.gen(), self_name: Lexicon::invent_word(self.tribe_id, rng), parent_id: Some(self.id), parent_name: self.self_name.clone(), dialogue_history: Vec::new(),
            heard_rumors: self.heard_rumors.iter().rev().take(3).map(|r| format!("Предание предков (от {}): {}", self.self_name, r)).collect(),
            share_urge: 0.0,
            body_temp_c: 36.8,
            hydration: 1.0,
            partner_id: None,
            partner_name: String::new(), tribe_id: self.tribe_id,
                is_female: rng.gen_bool(0.5), pos: self.pos - self.forward * 1.2, forward: self.forward,
                vel: Vec3::ZERO, energy: self.energy, age_years: 0.5, generation: self.generation + 1,
                segments: child_segs, bipedal_ratio: child_bipedal, has_hands: child_bipedal > 0.55 || self.has_hands,
                holding_prop: None, on_land: self.on_land, genome: child_genome, endo: self.endo,
                brain: self.brain.mutate(rng, self.body_elements.zn), lexicon: self.lexicon.inherit_partial(rng),
                body_elements: self.body_elements, last_spoken_word: String::new(),
                last_spoken_vec: None, last_spoken_meaning: String::new(),
            });
        }
        None
    }
}
