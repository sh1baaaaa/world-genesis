use crate::chemistry::ElementPool;
use crate::language::{Lexicon, MeaningVector};
use bevy::prelude::Vec3;
use rand::Rng;
use std::collections::HashMap;

#[derive(Clone, Copy, Debug, Default)]
pub struct EndocrineSystem {
    pub dopamine: f32,
    pub serotonin: f32,
    pub norepinephrine: f32,
    pub adrenaline: f32,
    pub cortisol: f32,
    pub oxytocin: f32,
    pub vasopressin: f32,
    pub testosterone: f32,
    pub estrogen: f32,
    pub endorphin: f32,
    pub gaba: f32,
    pub glutamate: f32,
    pub acetylcholine: f32,
    pub histamine: f32,
    pub melatonin: f32,
    pub adenosine: f32,
    pub ghrelin: f32,
    pub leptin: f32,
    pub thyroxine: f32,
    pub anandamide: f32,
    pub prolactin: f32,
    pub growth_hormone: f32,
    pub insulin: f32,
    pub glucagon: f32,
    pub erythropoietin: f32,
    pub calcitonin: f32,
    pub parathyroid: f32,
    pub aldosterone: f32,
    pub substance_p: f32,
    pub dynorphin: f32,
    pub orexin: f32,
    pub neuropeptide_y: f32,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct EmotionalState {
    pub love: f32,
    pub grief: f32,
    pub curiosity: f32,
    pub anger: f32,
    pub awe: f32,
    pub pain: f32,
    pub thrill: f32,
    pub resilience: f32,
}

impl EndocrineSystem {
    pub fn update(
        &mut self,
        dt: f32,
        sens: f32,
        is_female: bool,
        age_years: f32,
        energy: f32,
        temp: f32,
        sun_dot: f32,
        local_o2: f32,
        danger: f32,
        pain_input: f32,
        allies_near: f32,
        kids_near: f32,
        elems: &ElementPool,
    ) {
        let decay = (0.35 * dt).min(0.5);
        self.ghrelin = ((65.0 - energy) / 65.0 * sens).clamp(0.0, 1.0);
        self.leptin = ((energy - 55.0) / 55.0 * sens).clamp(0.0, 1.0);
        self.insulin = (self.leptin * 0.85 * sens).clamp(0.0, 1.0);
        self.glucagon = (self.ghrelin * 0.85 * sens).clamp(0.0, 1.0);

        let target_mel = if sun_dot < 0.0 { 0.8 * sens } else { 0.05 };
        self.melatonin += (target_mel.clamp(0.0, 1.0) - self.melatonin) * decay;
        self.adenosine = (self.adenosine + 0.03 * dt * (1.0 - self.melatonin)).clamp(0.0, 1.0);
        if self.melatonin > 0.5 { self.adenosine = (self.adenosine - 0.15 * dt).max(0.0); }
        self.histamine = ((1.0 - self.melatonin) * 0.7 * sens).clamp(0.0, 1.0);

        let youth = if age_years < 18.0 { 1.0 } else { 0.12 };
        self.growth_hormone = (youth * (0.4 + self.melatonin * 0.6) * (elems.ca * 0.5).clamp(0.2, 1.3)).clamp(0.0, 1.0);
        self.calcitonin = ((elems.ca * 0.4) * sun_dot.max(0.1)).clamp(0.0, 1.0);
        self.parathyroid = ((1.0 - self.calcitonin) * 0.6).clamp(0.0, 1.0);

        let iodine_ok = (elems.i * 2.0).clamp(0.2, 1.5);
        let cold_stress = ((18.0 - temp) / 20.0).clamp(0.0, 1.0);
        let heat_stress = ((temp - 28.0) / 15.0).clamp(0.0, 1.0);
        self.thyroxine = (cold_stress * iodine_ok * sens).clamp(0.0, 1.0);
        self.aldosterone = (heat_stress * (1.0 / (elems.na + 0.3)).clamp(0.3, 1.5) * sens).clamp(0.0, 1.0);
        let hypoxia = ((90.0 - local_o2) / 60.0).clamp(0.0, 1.0);
        self.erythropoietin = (hypoxia * (elems.fe * 1.5).clamp(0.2, 1.5) * sens).clamp(0.0, 1.0);

        let mg_shield = (elems.mg * 0.5).clamp(0.2, 1.5);
        let cl_shield = (elems.cl * 0.4).clamp(0.2, 1.5);
        self.substance_p = (self.substance_p * (1.0 - 0.5 * dt) + pain_input * sens).clamp(0.0, 1.0);
        self.adrenaline = (self.adrenaline * (1.0 - decay) + (danger * 0.8 + pain_input * 0.5) * sens).clamp(0.0, 1.0);
        self.norepinephrine = (self.norepinephrine * (1.0 - decay) + (danger * 0.7 + self.ghrelin * 0.3) * sens).clamp(0.0, 1.0);
        self.cortisol = (self.cortisol * (1.0 - 0.15 * dt) + (self.ghrelin * 0.3 + danger * 0.4 + self.substance_p * 0.3) / mg_shield * dt).clamp(0.0, 1.0);
        self.dynorphin = (self.dynorphin * (1.0 - 0.25 * dt) + (self.cortisol * 0.4 + self.substance_p * 0.5) * dt).clamp(0.0, 1.0);
        self.neuropeptide_y = ((cold_stress * 0.5 + self.ghrelin * 0.5) * mg_shield).clamp(0.0, 1.0);
        self.gaba = ((self.leptin * 0.5 + (1.0 - danger) * 0.5) * cl_shield).clamp(0.0, 1.0);
        self.glutamate = ((1.0 - self.melatonin) * (0.4 + self.norepinephrine * 0.5)).clamp(0.0, 1.0);

        self.oxytocin = (self.oxytocin * (1.0 - 0.2 * dt) + allies_near * 0.4 * sens * dt).clamp(0.0, 1.0);
        let prol_cap = if is_female { 1.0 } else { 0.48 };
        self.prolactin = (self.prolactin * (1.0 - 0.2 * dt) + (kids_near * 0.65 + self.oxytocin * 0.25) * sens * dt).clamp(0.05, prol_cap);
        self.vasopressin = (self.vasopressin * (1.0 - 0.2 * dt) + (allies_near * danger) * 0.8 * sens).clamp(0.0, 1.0);
        self.serotonin = (self.serotonin * (1.0 - 0.15 * dt) + (self.leptin * 0.3 + allies_near * 0.2 - self.cortisol * 0.3) * dt).clamp(0.0, 1.0);

        let (t_base, e_base) = if is_female { (0.18, 0.85) } else { (0.85, 0.18) };
        self.testosterone = (self.testosterone * (1.0 - 0.15 * dt) + (t_base * (0.5 + elems.n * 0.04) * sens) * 0.15 * dt).clamp(0.05, 1.0);
        self.estrogen = (self.estrogen * (1.0 - 0.15 * dt) + (e_base * (0.5 + self.oxytocin * 0.5) * sens) * 0.15 * dt).clamp(0.05, 1.0);

        self.dopamine = (self.dopamine * (1.0 - 0.4 * dt)).clamp(0.0, 1.0);
        self.orexin = ((1.0 - self.melatonin) * (0.3 + self.ghrelin * 0.5 + self.dopamine * 0.3)).clamp(0.0, 1.0);
        self.acetylcholine = ((1.0 - self.melatonin) * (0.3 + self.orexin * 0.4 + self.dopamine * 0.3)).clamp(0.0, 1.0);
        self.endorphin = (self.endorphin * (1.0 - 0.3 * dt) + (self.adrenaline * 0.2 + self.substance_p * 0.3) * dt).clamp(0.0, 1.0);
        self.anandamide = ((self.leptin * (1.0 - self.cortisol) * (1.0 - danger)) * sens).clamp(0.0, 1.0);
    }

    pub fn emotions(&self, near_fire_or_storm: f32) -> EmotionalState {
        EmotionalState {
            love: ((self.oxytocin * 0.5 + self.prolactin * 0.3 + self.dopamine * 0.2)).clamp(0.0, 1.0),
            grief: ((self.dynorphin * 0.6 + self.cortisol * 0.4) * (1.0 - self.oxytocin)).clamp(0.0, 1.0),
            curiosity: ((self.dopamine * 0.4 + self.anandamide * 0.3 + self.orexin * 0.3) * (1.0 - self.cortisol)).clamp(0.0, 1.0),
            anger: ((self.testosterone * 0.4 + self.adrenaline * 0.4 + self.vasopressin * 0.3) * (1.0 - self.serotonin * 0.6)).clamp(0.0, 1.0),
            awe: ((near_fire_or_storm * 0.6 + self.anandamide * 0.3 + self.norepinephrine * 0.3)).clamp(0.0, 1.0),
            pain: self.substance_p,
            thrill: ((self.orexin * 0.5 + self.adrenaline * 0.3 + self.dopamine * 0.3)).clamp(0.0, 1.0),
            resilience: ((self.neuropeptide_y * 0.4 + self.gaba * 0.4 + self.endorphin * 0.3)).clamp(0.0, 1.0),
        }
    }
}

// Узел эпизодического графа памяти о прошлом (связан во времени и с участниками событий)
#[derive(Clone, Debug)]
pub struct MemoryRecord {
    pub concept: MeaningVector,
    pub location: Vec3,
    pub emotion_valence: f32,
    pub age_at_event: f32,
    pub peer_id: Option<u64>,
    pub consolidated: bool,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Temperament {
    pub boldness: f32,    // Смелость vs Осторожность
    pub empathy: f32,     // Эмпатия и альтруизм
    pub curiosity: f32,   // Тяга к новому
    pub neuroticism: f32, // Тревожность и склонность к стрессу
    pub sociability: f32, // Общительность и тяга к племени
}

impl Temperament {
    pub fn random(rng: &mut impl Rng) -> Self {
        Self {
            boldness: rng.gen_range(0.1..0.95),
            empathy: rng.gen_range(0.1..0.95),
            curiosity: rng.gen_range(0.1..0.95),
            neuroticism: rng.gen_range(0.1..0.95),
            sociability: rng.gen_range(0.1..0.95),
        }
    }

    pub fn mutate(&self, rng: &mut impl Rng) -> Self {
        Self {
            boldness: (self.boldness + rng.gen_range(-0.12..0.12)).clamp(0.05, 0.98),
            empathy: (self.empathy + rng.gen_range(-0.12..0.12)).clamp(0.05, 0.98),
            curiosity: (self.curiosity + rng.gen_range(-0.12..0.12)).clamp(0.05, 0.98),
            neuroticism: (self.neuroticism + rng.gen_range(-0.12..0.12)).clamp(0.05, 0.98),
            sociability: (self.sociability + rng.gen_range(-0.12..0.12)).clamp(0.05, 0.98),
        }
    }

    pub fn summary(&self) -> String {
        let mut traits = Vec::new();
        if self.boldness > 0.7 { traits.push("смелый"); } else if self.boldness < 0.3 { traits.push("осторожный"); }
        if self.empathy > 0.7 { traits.push("чуткий"); } else if self.empathy < 0.3 { traits.push("эгоистичный"); }
        if self.curiosity > 0.7 { traits.push("любознательный"); }
        if self.neuroticism > 0.7 { traits.push("тревожный"); } else if self.neuroticism < 0.3 { traits.push("хладнокровный"); }
        if self.sociability > 0.7 { traits.push("общительный"); } else if self.sociability < 0.3 { traits.push("замкнутый"); }
        if traits.is_empty() { "уравновешенный".into() } else { traits.join(", ") }
    }
}

#[derive(Clone, Debug)]
pub struct BrainNet {
    pub w_in_hid: [[f32; 10]; 16],
    pub w_rec: [[f32; 10]; 10],
    pub w_hid_out: [[f32; 5]; 10],
    pub hidden_state: [f32; 10],
    pub last_inputs: [f32; 16],
    pub last_outputs: [f32; 5],
    pub memories: Vec<MemoryRecord>,
    pub social_trust: HashMap<u64, f32>,
    // Свободный поток мыслей (свёрнутая внутренняя речь на языке особи + ассоциации из прошлого)
    pub inner_monologue: String,
    pub recalled_past: String,
    pub exp_hunting: f32,
    pub exp_foraging: f32,
    pub exp_fire_care: f32,
    pub exp_exploring: f32,
    pub cognitive_dims: usize,
    pub faith: f32,
    pub health: f32,
    pub kids_helped: u32,
    pub temperament: Temperament,
    pub active_flashback: Option<String>,
    pub dissonance: f32,
    pub last_dream: String,
    pub reputation: f32,
}

impl BrainNet {
    pub fn random(rng: &mut impl Rng) -> Self {
        let mut net = Self {
            w_in_hid: [[0.0; 10]; 16],
            w_rec: [[0.0; 10]; 10],
            w_hid_out: [[0.0; 5]; 10],
            hidden_state: [0.0; 10],
            last_inputs: [0.0; 16],
            last_outputs: [0.0; 5],
            memories: Vec::new(),
            social_trust: HashMap::new(),
            inner_monologue: "...".to_string(),
            recalled_past: "Нет ярких воспоминаний".to_string(),
            exp_hunting: 0.0,
            exp_foraging: 0.0,
            exp_fire_care: 0.0,
            exp_exploring: 0.0,
            cognitive_dims: 3,
            faith: 0.0,
            health: 1.0,
            kids_helped: 0,
            temperament: Temperament::random(rng),
            active_flashback: None,
            dissonance: 0.0,
            last_dream: String::new(),
            reputation: 0.0,
        };
        for i in 0..16 {
            for h in 0..10 { net.w_in_hid[i][h] = rng.gen_range(-0.55..0.55); }
        }
        for h1 in 0..10 {
            for h2 in 0..10 { net.w_rec[h1][h2] = rng.gen_range(-0.22..0.22); }
            for o in 0..5 { net.w_hid_out[h1][o] = rng.gen_range(-0.55..0.55); }
        }
        net
    }

    // Свободный поток мыслей без заготовленных скриптов: рождается из собственного словаря Lexicon и графа памяти!
    pub fn generate_free_thought(&mut self, current_vec: MeaningVector, lexicon: &Lexicon, age_now: f32) {
        // 1. Находим в личном словаре слово, наиболее близкое к текущему внутреннему состоянию
        let now_word = lexicon.entries.iter()
            .min_by(|a, b| a.meaning.distance(&current_vec).partial_cmp(&b.meaning.distance(&current_vec)).unwrap_or(std::cmp::Ordering::Equal))
            .map(|e| e.word.clone())
            .unwrap_or_else(|| "мм-а".to_string());

        // 2. Ассоциативный поиск в графе прошлого (ищем воспоминание, резонирующее с текущим состоянием)
        let mut best_mem: Option<&MemoryRecord> = None;
        let mut best_resonance = -999.0_f32;
        for m in &self.memories {
            let similarity = 1.0 - (m.concept.distance(&current_vec) * 0.5).min(1.0);
            let resonance = similarity * 0.6 + m.emotion_valence.abs() * 0.4;
            if resonance > best_resonance {
                best_resonance = resonance;
                best_mem = Some(m);
            }
        }

        if let Some(mem) = best_mem {
            let past_word = lexicon.entries.iter()
.min_by(|a, b| a.meaning.distance(&mem.concept).partial_cmp(&b.meaning.distance(&mem.concept)).unwrap_or(std::cmp::Ordering::Equal))
.map(|e| e.word.clone())
.unwrap_or_else(|| "та-о".to_string());
let years_ago = (age_now - mem.age_at_event).max(0.1);
let peer_tag = mem.peer_id.map(|id| format!(" с #{}", id % 10000)).unwrap_or_default();
self.recalled_past = format!(
"{:.1} л. назад{}: '{}' [{}] ({:+.1})",
years_ago, peer_tag, past_word, mem.concept.describe(), mem.emotion_valence
);
// Свободная внутренняя речь: связка [сейчас -> ассоциация из прошлого]
self.inner_monologue = format!("«{} -> {}» ({})", now_word, past_word, current_vec.describe());
} else {
self.inner_monologue = format!("«{}...» ({})", now_word, current_vec.describe());
}
}
pub fn autobiography(&self, name: &str, age: f32, endo: &EndocrineSystem) -> String {
        let role = self.emergent_role(endo, age);
        let friends = self.social_trust.values().filter(|&&v| v > 0.4).count();
        let faith_str = if self.faith > 0.6 { "глубоко верит в Небесного духа" }
            else if self.faith > 0.2 { "слышал предания о Небесном" }
            else { "опирается только на свои силы" };
        let health_str = if self.health < 0.65 { "ослаблен лихорадкой" } else { "здоров" };
        format!("{} ({}, характер: {}, {:.0} л., {}): {} друзей, помог детям {} раз, {}.", name, role, self.temperament.summary(), age, health_str, friends, self.kids_helped, faith_str)
    }

    pub fn mind_stage(&self) -> &'static str {
        match self.cognitive_dims {
            0..=4 => "Primitive (3D-4D Инстинкты)",
            5..=8 => "Early Human (5D-8D Практик)",
            9..=12 => "Sage (9D-12D Мудрец)",
            13..=31 => "Philosopher (13D-31D Философ)",
            _ => "Transcendent Mind (32D-64D Высший Разум)",
        }
    }

    pub fn emergent_role(&self, endo: &EndocrineSystem, age: f32) -> &'static str {
if age < 12.0 { return "Child (Ученик)"; }
let friends = self.social_trust.values().filter(|&&v| v > 0.45).count();
if age > 50.0 && friends > 8 { return "Chief / Elder (Вождь)"; }
if age > 58.0 { return "Elder (Старейшина)"; }
// Сбалансированные веса специализаций без перекоса в охотников
let hunt_score = self.exp_hunting * 1.4 + endo.testosterone * 0.7 + endo.orexin * 0.6;
let forage_score = self.exp_foraging * 1.2 + endo.estrogen * 0.8 + endo.prolactin * 0.8;
let fire_score = self.exp_fire_care * 1.5 + endo.oxytocin * 0.85 + endo.anandamide * 0.75;
let explore_score = self.exp_exploring * 1.5 + endo.erythropoietin * 1.1 + endo.dopamine * 0.7;
let max_s = hunt_score.max(forage_score).max(fire_score).max(explore_score);
if (max_s - hunt_score).abs() < 0.01 { "Hunter / Defender" }
else if (max_s - fire_score).abs() < 0.01 { "Firekeeper / Shaman" }
else if (max_s - explore_score).abs() < 0.01 { "Scout / Highlander" }
else { "Forager / Caregiver" }
}
pub fn recall_location(&self, target: MeaningVector) -> Option<Vec3> {
self.memories.iter().rev()
.find(|m| m.concept.distance(&target) < 0.65 && m.emotion_valence > 0.25)
.map(|m| m.location)
}
pub fn update_trust(&mut self, other_id: u64, delta: f32) {
let entry = self.social_trust.entry(other_id).or_insert(0.2);
*entry = (*entry + delta).clamp(-1.0, 1.0);
}
pub fn mutate(&self, rng: &mut impl Rng, zn_level: f32) -> Self {
let mut child = self.clone();
child.hidden_state = [0.0; 10];
child.memories.clear();
child.social_trust.clear();
child.exp_hunting = 0.0;
child.exp_foraging = 0.0;
child.exp_fire_care = 0.0;
child.exp_exploring = 0.0;
        child.faith = (self.faith * 0.5).clamp(0.0, 1.0);
        child.health = 1.0;
        child.kids_helped = 0;
        child.temperament = self.temperament.mutate(rng);
        child.active_flashback = None;
        child.dissonance = 0.0;
        child.last_dream = String::new();
        child.reputation = 0.0;
        if rng.gen_bool(0.12) && child.cognitive_dims < 64 { child.cognitive_dims += 1; }
let rate = if zn_level > 0.5 { 0.15 } else { 0.3 };
for i in 0..16 {
for h in 0..10 {
if rng.gen_bool(0.25) {
child.w_in_hid[i][h] = (child.w_in_hid[i][h] + rng.gen_range(-rate..rate)).clamp(-2.5, 2.5);
}
}
}
for h1 in 0..10 {
for o in 0..5 {
if rng.gen_bool(0.25) {
child.w_hid_out[h1][o] = (child.w_hid_out[h1][o] + rng.gen_range(-rate..rate)).clamp(-2.5, 2.5);
}
}
}
child
}
pub fn record_event(&mut self, concept: MeaningVector, loc: Vec3, valence: f32, age_now: f32, peer_id: Option<u64>) {
if valence.abs() > 0.4 {
if self.memories.len() > 23 { self.memories.remove(0); }
self.memories.push(MemoryRecord {
concept,
location: loc,
emotion_valence: valence,
age_at_event: age_now,
peer_id,
consolidated: false,
});
}
}
pub fn sleep_consolidate(&mut self, endo: &mut EndocrineSystem, lexicon: &mut Lexicon, age_now: f32) {
        let mut strongest: Option<&MemoryRecord> = None;
        for m in &self.memories {
            if strongest.map_or(true, |s| m.emotion_valence.abs() > s.emotion_valence.abs()) {
                strongest = Some(m);
            }
        }
        if let Some(mem) = strongest {
            let dream_word = lexicon.find_closest(&mem.concept)
                .map(|(i, _)| lexicon.entries[i].word.clone())
                .unwrap_or_else(|| "тень-сна".into());
            let tone = if mem.emotion_valence < -0.65 {
                endo.cortisol = (endo.cortisol + 0.12 * self.temperament.neuroticism).min(1.0);
                "тревожный сон"
            } else {
                endo.serotonin = (endo.serotonin + 0.1).min(1.0);
                "светлый сон"
            };
            self.last_dream = format!("{} ({:.1} л. назад): '{}' [{}]", tone, (age_now - mem.age_at_event).max(0.0), dream_word, mem.concept.describe());
            self.hebbian_learn(mem.emotion_valence.signum() * 0.5, 0.7);
        }
        for m in &mut self.memories {
            m.consolidated = true;
            if m.emotion_valence < 0.0 { m.emotion_valence *= 0.92; }
        }
    }

    pub fn process_dissonance_and_defenses(&mut self, endo: &mut EndocrineSystem, dt: f32) {
        let attachment_conflict = (endo.oxytocin.max(self.faith) * endo.cortisol.max(endo.dynorphin)).clamp(0.0, 1.0);
        let survival_conflict = (endo.ghrelin * endo.adrenaline).clamp(0.0, 1.0);
        let target_diss = attachment_conflict.max(survival_conflict);
        self.dissonance += (target_diss - self.dissonance) * (0.4 * dt).min(0.5);

        if self.dissonance > 0.45 {
            if self.temperament.boldness > 0.6 && self.temperament.neuroticism > 0.5 {
                endo.testosterone = (endo.testosterone + 0.15 * dt).min(1.0);
                endo.cortisol = (endo.cortisol - 0.1 * dt).max(0.0);
            } else if self.temperament.curiosity > 0.6 {
                endo.anandamide = (endo.anandamide + 0.15 * dt).min(1.0);
                endo.dopamine = (endo.dopamine + 0.12 * dt).min(1.0);
            } else {
                self.faith = (self.faith - 0.08 * dt).max(0.0);
                endo.gaba = (endo.gaba + 0.15 * dt).min(1.0);
            }
        }
    }

    pub fn defense_state(&self) -> &'static str {
        if self.dissonance <= 0.45 { return "Гармония (нет конфликта)"; }
        if self.temperament.boldness > 0.6 && self.temperament.neuroticism > 0.5 { "Проекция (выплеск гнева)" }
        else if self.temperament.curiosity > 0.6 { "Сублимация (уход в познание)" }
        else { "Отрицание (подавление боли/веры)" }
    }
pub fn imagine_and_decide(&mut self, inputs: [f32; 16], endo: &EndocrineSystem, na_k_ok: bool) -> [f32; 5] {
let base_out = self.forward(inputs, endo, na_k_ok);
let danger_memory = self.memories.iter().filter(|m| m.emotion_valence < -0.5).count() as f32;
let mut best_out = base_out;
let mut best_score = -999.0_f32;
let candidates = [
base_out,
[base_out[0] * 0.6, base_out[1] + 0.35, base_out[2], base_out[3] * 0.5, base_out[4]],
[base_out[0] * 1.1, base_out[1] - 0.25, base_out[2] + 0.3, base_out[3], base_out[4] + 0.3],
];
for cand in candidates {
let expected_food = inputs[1] * cand[0].max(0.0) * (1.0 + endo.ghrelin + endo.orexin * 0.4);
let expected_risk = (inputs[4] + danger_memory * 0.15 + endo.substance_p) * cand[0].max(0.0) * (1.0 + endo.cortisol);
let social_gain = inputs[5] * cand[4].max(0.0) * (endo.oxytocin + endo.prolactin * 0.5);
let score = expected_food + social_gain - expected_risk;
if score > best_score { best_score = score; best_out = cand; }
}
best_out
}
pub fn forward(&mut self, inputs: [f32; 16], endo: &EndocrineSystem, na_k_ok: bool) -> [f32; 5] {
self.last_inputs = inputs;
let signal_speed = if na_k_ok { 1.0 } else { 0.65 };
let focus = (0.7 + endo.acetylcholine * 0.4 - endo.gaba * 0.2).clamp(0.4, 1.4);
let mut next_hid = [0.0; 10];
for h in 0..10 {
let mut sum = 0.0;
for i in 0..16 { sum += inputs[i] * self.w_in_hid[i][h]; }
for r in 0..10 { sum += self.hidden_state[r] * self.w_rec[r][h] * 0.5; }
next_hid[h] = (sum * signal_speed * focus).tanh();
}
self.hidden_state = next_hid;
let mut out = [0.0; 5];
for o in 0..5 {
let mut sum = 0.0;
for h in 0..10 { sum += self.hidden_state[h] * self.w_hid_out[h][o]; }
out[o] = sum.tanh();
}
self.last_outputs = out;
out
}
pub fn hebbian_learn(&mut self, reward: f32, zn_level: f32) {
let plasticity = (0.02 * (0.5 + zn_level)).clamp(0.005, 0.05) * reward;
for h in 0..10 {
for o in 0..5 {
let delta = self.hidden_state[h] * self.last_outputs[o] * plasticity;
self.w_hid_out[h][o] = (self.w_hid_out[h][o] + delta).clamp(-2.5, 2.5);
}
}
}
}
