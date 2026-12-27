use crate::creatures::{Creature, Plant, PlantKind, PropKind, WorldProp};
use crate::language::MeaningVector;
use crate::planet::PlanetConfig;
use bevy::prelude::*;
use rand::Rng;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MiracleKind {
    HealingLight,
    GiftOfTrees,
    SkyFire,
}

#[derive(Resource)]
pub struct AvatarState {
    pub active: bool,
    pub pos: Vec3,
    pub forward: Vec3,
    pub last_miracle_timer: f32,
    pub last_miracle_name: String,
    pub last_spoken_by_avatar: String,
    pub believer_count: usize,
}

impl Default for AvatarState {
    fn default() -> Self {
        Self {
            active: false,
            pos: Vec3::new(0.0, 102.0, 0.0),
            forward: Vec3::Z,
            last_miracle_timer: 0.0,
            last_miracle_name: String::new(),
            last_spoken_by_avatar: String::new(),
            believer_count: 0,
        }
    }
}

impl AvatarState {
    pub fn descend_near(&mut self, creatures: &[Creature], planet: &PlanetConfig) {
        if let Some(target) = creatures.iter().find(|c| c.is_humanoid()) {
            let up = target.pos.normalize_or_zero();
            let tangent = Vec3::Y.cross(up).normalize_or_zero();
            let spawn_dir = (target.pos + tangent * 4.5).normalize_or_zero();
            let h = planet.sample_height(spawn_dir).max(0.1);
            self.pos = spawn_dir * (planet.radius + h);
            self.forward = (target.pos - self.pos).reject_from_normalized(spawn_dir).normalize_or_zero();
        } else {
            let dir = Vec3::new(0.5, 0.3, 0.8).normalize();
            let h = planet.sample_height(dir).max(0.2);
            self.pos = dir * (planet.radius + h);
        }
        self.active = true;
    }

    pub fn cast_miracle(
        &mut self,
        kind: MiracleKind,
        creatures: &mut [Creature],
        plants: &mut Vec<Plant>,
        props: &mut Vec<WorldProp>,
        planet: &PlanetConfig,
        events: &mut Vec<String>,
        year: f64,
    ) {
        let mut rng = rand::thread_rng();
        let up = self.pos.normalize_or_zero();
        self.last_miracle_timer = 3.0;

        match kind {
            MiracleKind::HealingLight => { self.last_miracle_name = "Свет Исцеления".into(); }
            MiracleKind::GiftOfTrees => {
                self.last_miracle_name = "Дар Плодовой Рощи".into();
                for i in 0..4 {
                    let offset = Quat::from_axis_angle(up, i as f32 * 1.5) * self.forward * 2.5;
                    let dir = (self.pos + offset).normalize_or_zero();
                    let h = planet.sample_height(dir);
                    if h > 0.0 {
                        plants.push(Plant {
                            id: rng.gen(), pos: dir * (planet.radius + h), energy: 95.0,
                            kind: PlantKind::FruitTree, height: 2.8, max_height: 3.5, burning: 0.0,
                        });
                    }
                }
            }
            MiracleKind::SkyFire => {
                self.last_miracle_name = "Небесный Огонь".into();
                let f_dir = (self.pos + self.forward * 2.2).normalize_or_zero();
                let h = planet.sample_height(f_dir).max(0.0);
                props.push(WorldProp {
                    id: rng.gen(), pos: f_dir * (planet.radius + h + 0.2),
                    kind: PropKind::Campfire, held_by: None, fuel: 240.0,
                });
            }
        }

        let sky_meaning = MeaningVector(vec![0.4, 0.2, 0.8, 0.5, 1.0, 0.3, 0.8, 0.5, 0.9, 0.4, 0.9, 0.8, 0.9, 0.9]);
        let mut witnesses = 0;
        for cr in creatures.iter_mut() {
            if cr.pos.distance(self.pos) < 24.0 {
                witnesses += 1;
                cr.endo.dopamine = 1.0;
                cr.endo.anandamide = 1.0;
                cr.endo.serotonin = 1.0;
                cr.brain.faith = 1.0;
                cr.brain.health = 1.0;
                if kind == MiracleKind::HealingLight {
                    cr.energy = (cr.energy + 60.0).min(200.0);
                    cr.endo.cortisol = 0.0;
                    cr.endo.substance_p = 0.0;
                    cr.endo.oxytocin = 1.0;
                } else if kind == MiracleKind::SkyFire {
                    cr.endo.adrenaline = 0.85;
                }
                cr.brain.record_event(sky_meaning.clone(), self.pos, 1.0, cr.age_years, None);
                let (word, _) = cr.lexicon.compose_sentence(&sky_meaning, &cr.self_name, cr.tribe_id, &mut rng); {
                    cr.last_spoken_word = word;
                    cr.last_spoken_vec = Some(sky_meaning.clone());
                    cr.last_spoken_meaning = "Небесный / Чудо".into();
                }
            }
        }
        if witnesses > 0 {
            events.push(format!("Year {:.1}: Avatar performed '{}' ({} witnesses)!", year, self.last_miracle_name, witnesses));
        }
    }
}
