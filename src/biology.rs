use crate::chemistry::{ChemistryGrid, ElementPool};
use crate::planet::PlanetConfig;
use bevy::prelude::*;
use rand::Rng;

#[derive(Clone, Copy, Debug)]
pub struct Genome {
    pub speed: f32,
    pub size: f32,
    pub metabolism: f32,
    pub receptor_sensitivity: f32,
    pub buoyancy_gene: f32,
    pub photosynthesis_ratio: f32,
    pub predation_gene: f32, // Склонность поглощать мелкие клетки при столкновении
    pub color: [f32; 3],
}

impl Genome {
    pub fn random(rng: &mut impl Rng) -> Self {
        let photo = rng.gen_range(0.0..1.0);
        Self {
            speed: rng.gen_range(1.5..4.5),
            size: rng.gen_range(0.35..0.75),
            metabolism: rng.gen_range(0.6..1.4),
            receptor_sensitivity: rng.gen_range(0.7..1.3),
            buoyancy_gene: if photo > 0.5 { rng.gen_range(0.1..0.6) } else { rng.gen_range(-0.6..-0.1) },
            photosynthesis_ratio: photo,
            predation_gene: rng.gen_range(0.0..0.6),
            color: [
if photo > 0.5 { 0.15 } else { 0.85 },
if photo > 0.5 { 0.90 } else { 0.45 },
if photo > 0.5 { 0.45 } else { 0.20 },
],
}
}
pub fn mutate(&self, rng: &mut impl Rng, zn_level: f32) -> Self {
// Цинк (Zn) стабилизирует ДНК: при дефиците Zn мутации становятся более резкими
let mut_scale = if zn_level > 0.5 { 1.0 } else { 1.8 };
let mut child = *self;
child.speed = (child.speed + rng.gen_range(-0.35..0.35) * mut_scale).clamp(0.5, 9.5);
child.size = (child.size + rng.gen_range(-0.06..0.06) * mut_scale).clamp(0.25, 1.5);
child.metabolism = (child.metabolism + rng.gen_range(-0.1..0.1) * mut_scale).clamp(0.3, 2.5);
child.receptor_sensitivity = (child.receptor_sensitivity + rng.gen_range(-0.1..0.1) * mut_scale).clamp(0.3, 2.0);
child.buoyancy_gene = (child.buoyancy_gene + rng.gen_range(-0.12..0.12) * mut_scale).clamp(-1.0, 1.0);
child.photosynthesis_ratio = (child.photosynthesis_ratio + rng.gen_range(-0.1..0.1) * mut_scale).clamp(0.0, 1.0);
child.predation_gene = (child.predation_gene + rng.gen_range(-0.08..0.08) * mut_scale).clamp(0.0, 1.0);
child.color[0] = ((1.0 - child.photosynthesis_ratio) * 0.75 + child.predation_gene * 0.25).clamp(0.1, 1.0);
child.color[1] = (child.photosynthesis_ratio * 0.85 + 0.1).clamp(0.1, 1.0);
child.color[2] = (child.predation_gene * 0.6 + 0.15).clamp(0.1, 0.9);
child
}
}
#[derive(Clone, Copy, Debug, Default)]
pub struct BaseHormones {
pub ghrelin: f32,
pub dopamine: f32,
pub adrenaline: f32,
pub melatonin: f32,
}
#[derive(Clone, Debug)]
pub struct Protocell {
pub id: u64,
pub pos: Vec3,
pub vel: Vec3,
pub energy: f32,
pub age: f32,
pub generation: u32,
pub mitochondria: u32, // Количество симбиотических митохондрий (эндосимбиоз!)
pub genome: Genome,
pub hormones: BaseHormones,
pub body_elements: ElementPool,
}
impl Protocell {
pub fn mass(&self) -> f32 {
let mineral_mass = (self.body_elements.fe + self.body_elements.ca + self.body_elements.si) * 0.02;
(self.genome.size.powi(3) * 4.0 + mineral_mass).max(0.2)
}
pub fn update(
&mut self,
dt: f32,
planet: &PlanetConfig,
chem: &mut ChemistryGrid,
rng: &mut impl Rng,
) -> Option<Protocell> {
self.age += dt;
let temp = planet.local_temperature(self.pos);
let uv = planet.uv_radiation(self.pos);
let dir_up = self.pos.normalize_or_zero();
let sun_dot = dir_up.dot(planet.sun_direction());
let depth = (planet.radius - self.pos.length()).max(0.0);
let light = (sun_dot.max(0.0) * (1.0 - depth / 6.0).max(0.0)).clamp(0.0, 1.0);
let sec_idx = ChemistryGrid::sector_index(self.pos);
let sector = &mut chem.sectors[sec_idx];
let sens = self.genome.receptor_sensitivity;
self.hormones.ghrelin = ((60.0 - self.energy) / 60.0 * sens).clamp(0.0, 1.0);
self.hormones.melatonin = if sun_dot < 0.0 { (0.75 * sens).clamp(0.0, 1.0) } else { 0.1 };
let toxic_stress = (sector.tox / 25.0).clamp(0.0, 1.0);
self.hormones.adrenaline = if temp > 36.0 || temp < 2.0 || toxic_stress > 0.4 || uv > 0.6 {
((0.6 + toxic_stress * 0.3 + uv * 0.3) * sens).clamp(0.0, 1.0)
} else {
0.1
};
self.hormones.dopamine = (self.hormones.dopamine * (1.0 - 0.5 * dt)).clamp(0.0, 1.0);
let intake = (0.8 + self.hormones.ghrelin * 1.4) * dt;
let p_ratio = self.genome.photosynthesis_ratio;
// 1. Фотосинтез (берёт C и H, выделяет O2)
if p_ratio > 0.2 && light > 0.15 && sector.c > intake {
let photo_gain = intake * p_ratio * light;
sector.c -= photo_gain;
sector.h = (sector.h - photo_gain * 0.5).max(0.0);
sector.o = (sector.o + photo_gain * 1.8).min(200.0);
self.body_elements.c += photo_gain;
self.body_elements.h += photo_gain * 0.5;
self.energy += photo_gain * 5.2;
self.hormones.dopamine = (self.hormones.dopamine + 0.25 * sens).min(1.0);
}
// 2. Хемосинтез (берёт S, Fe, H)
let chemo_ratio = 1.0 - p_ratio;
if chemo_ratio > 0.2 && sector.s > intake * 0.5 && sector.fe > intake * 0.2 {
let chemo_gain = intake * chemo_ratio;
sector.s -= chemo_gain * 0.5;
sector.fe -= chemo_gain * 0.2;
self.body_elements.s += chemo_gain * 0.5;
self.body_elements.fe += chemo_gain * 0.2;
let heat_bonus = if temp > 22.0 { 1.4 } else { 0.9 };
self.energy += chemo_gain * 4.2 * heat_bonus;
self.hormones.dopamine = (self.hormones.dopamine + 0.2 * sens).min(1.0);
}
// 3. Поглощение всех остальных элементов (N, P, Na, K, Cl, Ca, Mg, Si, Zn, I)
if sector.p > intake * 0.2 {
sector.p -= intake * 0.2;
sector.n = (sector.n - intake * 0.3).max(0.0);
sector.na = (sector.na - intake * 0.2).max(0.0);
sector.k = (sector.k - intake * 0.2).max(0.0);
sector.cl = (sector.cl - intake * 0.2).max(0.0);
sector.ca = (sector.ca - intake * 0.08).max(0.0);
sector.mg = (sector.mg - intake * 0.08).max(0.0);
sector.si = (sector.si - intake * 0.08).max(0.0);
sector.zn = (sector.zn - intake * 0.04).max(0.0);
sector.i = (sector.i - intake * 0.03).max(0.0);
self.body_elements.p += intake * 0.2;
self.body_elements.n += intake * 0.3;
self.body_elements.na += intake * 0.2;
self.body_elements.k += intake * 0.2;
self.body_elements.cl += intake * 0.2;
self.body_elements.ca += intake * 0.08;
self.body_elements.mg += intake * 0.08;
self.body_elements.si += intake * 0.08;
self.body_elements.zn += intake * 0.04;
self.body_elements.i += intake * 0.03;
}
// Аэробное дыхание + бонус митохондрий (эндосимбиоз!)
let mito_bonus = 1.0 + (self.mitochondria as f32 * 0.35);
if sector.o > 1.0 { let o_take = (0.08 * dt).min(sector.o); sector.o -= o_take; self.body_elements.o = (self.body_elements.o + o_take * 0.5).min(6.0); }
        let oxygen_bonus = if sector.o > 25.0 { 1.25 * mito_bonus } else { 1.0 };
// Йод (I) ускоряет тиреоидный метаболизм и активность
let iodine_factor = if self.body_elements.i > 0.3 { 1.15 } else { 0.9 };
let electrolyte_boost = if self.body_elements.na > 0.8 && self.body_elements.k > 0.8 { 1.15 } else { 0.8 };
let sleep_factor = 1.0 - self.hormones.melatonin * 0.5;
let swim_speed = self.genome.speed
* electrolyte_boost
* iodine_factor
* sleep_factor
* (1.0 + self.hormones.adrenaline * 0.5 + self.hormones.ghrelin * 0.3);
let random_tangent = Vec3::new(
rng.gen_range(-1.0..1.0),
rng.gen_range(-1.0..1.0),
rng.gen_range(-1.0..1.0),
)
.reject_from_normalized(dir_up)
.normalize_or_zero();
let current_vel = planet.ocean_current(self.pos) * 0.25;
let mineral_weight = (self.body_elements.fe * 0.04 + self.body_elements.ca * 0.02 + self.body_elements.si * 0.02).min(1.5);
let thermal_lift = (temp - 15.0) * 0.03;
let buoyancy_force = dir_up * (self.genome.buoyancy_gene + thermal_lift - mineral_weight);
let target_vel = random_tangent * swim_speed + current_vel + buoyancy_force;
let drag = (2.5 / self.mass()).clamp(0.5, 6.0);
self.vel += (target_vel - self.vel) * (drag * dt).min(1.0);
let next_pos = self.pos + self.vel * dt;
let next_dir = next_pos.normalize_or_zero();
if planet.sample_height(next_dir) > -0.35 {
let push_away = (self.pos - next_pos).reject_from_normalized(dir_up).normalize_or_zero();
self.vel = self.vel.reject_from_normalized(push_away) * 0.4 + push_away * 1.2;
} else {
self.pos = next_pos;
}
let new_dir = self.pos.normalize_or_zero();
let ground_r = planet.radius + planet.sample_height(new_dir);
let sea_r = planet.radius - 0.25;
let min_r = (ground_r + 0.4).min(sea_r - 0.2);
let r = self.pos.length();
if r < min_r {
self.pos = new_dir * min_r;
self.vel = self.vel.reject_from_normalized(new_dir);
} else if r > sea_r {
self.pos = new_dir * sea_r;
self.vel = self.vel.reject_from_normalized(new_dir);
}
// Кремний (Si) защищает от УФ-радиации Солнца; Хлор (Cl) защищает от кислотно-токсического шока
let si_shield = (1.0 - (self.body_elements.si * 0.15).min(0.75)).max(0.25);
let cl_buffer = if self.body_elements.cl > 0.5 { 0.7 } else { 1.2 };
let uv_damage = uv * 1.8 * si_shield;
let cold_penalty = if temp < 10.0 { 1.25 } else { 1.0 };
let detox_cost = toxic_stress * 0.6 * cl_buffer;
let cost = (self.genome.metabolism * (0.4 + swim_speed * 0.12) * sleep_factor * cold_penalty + detox_cost + uv_damage) * dt / oxygen_bonus;
self.energy -= cost;
// Деление клетки
if self.energy > 95.0 && self.body_elements.c > 7.0 {
self.energy *= 0.45;
self.body_elements.c *= 0.45;
self.body_elements.fe *= 0.5;
self.body_elements.ca *= 0.5;
self.body_elements.s *= 0.5;
self.body_elements.si *= 0.48;
            self.body_elements.h *= 0.48;
            self.body_elements.n *= 0.48;
            self.body_elements.o *= 0.48;
            self.body_elements.p *= 0.48;
            self.body_elements.na *= 0.48;
            self.body_elements.k *= 0.48;
            self.body_elements.mg *= 0.48;
            self.body_elements.cl *= 0.48;
            self.body_elements.zn *= 0.48;
            self.body_elements.i *= 0.48;
let child_genome = self.genome.mutate(rng, self.body_elements.zn);
return Some(Protocell {
id: rng.gen(),
pos: self.pos + random_tangent * 0.6,
vel: -self.vel * 0.5,
energy: self.energy,
age: 0.0,
generation: self.generation + 1,
mitochondria: self.mitochondria,
genome: child_genome,
hormones: self.hormones,
body_elements: self.body_elements,
});
}
None
}
}
pub fn resolve_cell_collisions(cells: &mut [Protocell]) {
let len = cells.len();
if len < 2 {
return;
}
let mut rng = rand::thread_rng();
let mut buckets: Vec<Vec<usize>> = vec![Vec::new(); 64];
for (i, c) in cells.iter().enumerate() {
let sec = ChemistryGrid::sector_index(c.pos);
buckets[sec].push(i);
}
for bucket in &buckets {
let b_len = bucket.len();
for i in 0..b_len {
for j in (i + 1)..b_len {
let idx_a = bucket[i];
let idx_b = bucket[j];
if cells[idx_a].energy <= 0.0 || cells[idx_b].energy <= 0.0 {
continue;
}
let delta = cells[idx_b].pos - cells[idx_a].pos;
let dist_sq = delta.length_squared();
let min_dist = (cells[idx_a].genome.size + cells[idx_b].genome.size) * 0.65;
if dist_sq > 0.0001 && dist_sq < min_dist * min_dist {
let size_a = cells[idx_a].genome.size;
let size_b = cells[idx_b].genome.size;
// Хищничество (фагоцитоз) или Эндосимбиоз (захват митохондрии)
if size_a > size_b * 1.45 && cells[idx_a].genome.predation_gene > 0.35 && cells[idx_a].hormones.ghrelin > 0.3 {
if cells[idx_a].mitochondria < 3 && rng.gen_bool(0.08) {
// Эндосимбиоз! Мелкая клетка стала митохондрией внутри крупной
cells[idx_a].mitochondria += 1;
cells[idx_a].genome.size = (cells[idx_a].genome.size + 0.05).min(1.6);
} else {
// Хищничество: поглощение энергии и элементов жертвы
cells[idx_a].energy += cells[idx_b].energy * 0.75;
cells[idx_a].body_elements.c += cells[idx_b].body_elements.c * 0.8;
cells[idx_a].body_elements.n += cells[idx_b].body_elements.n * 0.8;
cells[idx_a].body_elements.p += cells[idx_b].body_elements.p * 0.8;
cells[idx_a].hormones.dopamine = 1.0;
}
cells[idx_b].energy = -10.0;
continue;
}
let dist = dist_sq.sqrt();
let normal = delta / dist;
let overlap = min_dist - dist;
let m_a = cells[idx_a].mass();
let m_b = cells[idx_b].mass();
let total_m = m_a + m_b;
cells[idx_a].pos -= normal * (overlap * (m_b / total_m));
cells[idx_b].pos += normal * (overlap * (m_a / total_m));
let rel_vel = cells[idx_b].vel - cells[idx_a].vel;
let vel_along_normal = rel_vel.dot(normal);
if vel_along_normal < 0.0 {
let restitution = 0.75;
let impulse = -(1.0 + restitution) * vel_along_normal / (1.0 / m_a + 1.0 / m_b);
let impulse_vec = normal * impulse;
cells[idx_a].vel -= impulse_vec / m_a;
cells[idx_b].vel += impulse_vec / m_b;
}
}
}
}
}
}
