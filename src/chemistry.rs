use bevy::prelude::*;
use rand::Rng;

#[derive(Clone, Copy, Debug, Default)]
pub struct ElementPool {
    pub c: f32,
    pub h: f32,
    pub n: f32,
    pub o: f32,
    pub p: f32,
    pub s: f32,
    pub na: f32,
    pub k: f32,
    pub ca: f32,
    pub mg: f32,
    pub cl: f32,
    pub fe: f32,
    pub zn: f32,
    pub i: f32,
    pub si: f32,
    pub tox: f32,
}

impl ElementPool {
    pub fn early_ocean() -> Self {
        Self {
            c: 130.0, h: 120.0, n: 70.0, o: 12.0, p: 45.0, s: 55.0,
            na: 60.0, k: 55.0, ca: 45.0, mg: 40.0, cl: 60.0,
            fe: 35.0, zn: 20.0, i: 15.0, si: 35.0, tox: 4.0,
        }
    }
}

pub const GRID_SECTORS: usize = 64;

pub struct ChemistryGrid {
    pub sectors: Vec<ElementPool>,
}

impl ChemistryGrid {
    pub fn new() -> Self {
        let mut rng = rand::thread_rng();
        let mut sectors = Vec::with_capacity(GRID_SECTORS);
        for _ in 0..GRID_SECTORS {
            let mut pool = ElementPool::early_ocean();
            pool.fe *= rng.gen_range(0.6..1.6);
            pool.s *= rng.gen_range(0.6..1.6);
            pool.si *= rng.gen_range(0.7..1.5);
            pool.zn *= rng.gen_range(0.7..1.5);
            pool.tox *= rng.gen_range(0.2..1.5);
            sectors.push(pool);
        }
        Self { sectors }
    }

    pub fn sector_index(pos: Vec3) -> usize {
        let dir = pos.normalize_or_zero();
        let lat = ((dir.y + 1.0) * 3.99).clamp(0.0, 7.0) as usize;
        let lon = (((dir.z.atan2(dir.x) + std::f32::consts::PI) / std::f32::consts::TAU) * 7.99)
            .clamp(0.0, 7.0) as usize;
        (lat * 8 + lon) % GRID_SECTORS
    }

    pub fn global_oxygen(&self) -> f32 {
        self.sectors.iter().map(|s| s.o).sum::<f32>() / GRID_SECTORS as f32
    }

    pub fn global_carbon(&self) -> f32 {
        self.sectors.iter().map(|s| s.c).sum::<f32>() / GRID_SECTORS as f32
    }

    pub fn step_environment(&mut self, dt: f32) {
        for s in &mut self.sectors {
            s.c = (s.c + 0.65 * dt).min(180.0);
            s.n = (s.n + 0.35 * dt).min(140.0);
            s.p = (s.p + 0.25 * dt).min(100.0);
            s.ca = (s.ca + 0.2 * dt).min(100.0);
            s.h = (s.h + 0.4 * dt).min(160.0);
            s.s = (s.s + 0.4 * dt).min(120.0);
            s.fe = (s.fe + 0.25 * dt).min(80.0);
            s.na = (s.na + 0.2 * dt).min(100.0);
            s.k = (s.k + 0.2 * dt).min(100.0);
            s.cl = (s.cl + 0.2 * dt).min(100.0);
            s.mg = (s.mg + 0.15 * dt).min(90.0);
            s.si = (s.si + 0.2 * dt).min(90.0);
            s.zn = (s.zn + 0.1 * dt).min(60.0);
            s.i = (s.i + 0.08 * dt).min(50.0);
            s.tox = (s.tox * (1.0 - 0.08 * dt)).max(0.5);
        }

        let snapshot = self.sectors.clone();
        let diff_rate = (0.15 * dt).min(0.2);
        for i in 0..GRID_SECTORS {
            let left = (i + GRID_SECTORS - 1) % GRID_SECTORS;
            let right = (i + 1) % GRID_SECTORS;
            self.sectors[i].o += ((snapshot[left].o + snapshot[right].o) * 0.5 - snapshot[i].o) * diff_rate;
            self.sectors[i].c += ((snapshot[left].c + snapshot[right].c) * 0.5 - snapshot[i].c) * diff_rate;
            self.sectors[i].tox += ((snapshot[left].tox + snapshot[right].tox) * 0.5 - snapshot[i].tox) * diff_rate;
        }
    }

    pub fn recycle_dead_cell(&mut self, pos: Vec3, body: &ElementPool) {
        let idx = Self::sector_index(pos);
        let s = &mut self.sectors[idx];
        s.c = (s.c + body.c * 0.9).min(200.0);
        s.h = (s.h + body.h * 0.9).min(180.0);
        s.n = (s.n + body.n * 0.9).min(150.0);
        s.p = (s.p + body.p * 0.9).min(120.0);
        s.na = (s.na + body.na * 0.95).min(120.0);
        s.k = (s.k + body.k * 0.95).min(120.0);
        s.cl = (s.cl + body.cl * 0.95).min(120.0);
        s.ca = (s.ca + body.ca * 0.95).min(120.0);
        s.fe = (s.fe + body.fe * 0.95).min(100.0);
        s.s = (s.s + body.s * 0.9).min(120.0);
        s.si = (s.si + body.si * 0.95).min(100.0);
        s.zn = (s.zn + body.zn * 0.95).min(80.0);
        s.i = (s.i + body.i * 0.95).min(70.0);
        s.tox = (s.tox + 0.35).min(60.0);
    }
}
