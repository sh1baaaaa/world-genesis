use bevy::prelude::*;
use bevy::render::mesh::{Indices, PrimitiveTopology};
use bevy::render::render_asset::RenderAssetUsages;
use noise::{NoiseFn, Perlin};

pub const PLANET_RADIUS: f32 = 100.0;

#[derive(Resource)]
pub struct PlanetConfig {
    pub radius: f32,
    pub sun_angle: f32,
    pub greenhouse_offset: f32,
    pub ozone_shield: f32,
    pub perlin: Perlin,
}

impl Default for PlanetConfig {
    fn default() -> Self {
        Self {
            radius: PLANET_RADIUS,
            sun_angle: 0.4,
            greenhouse_offset: 3.5,
            ozone_shield: 0.1,
            perlin: Perlin::new(42),
        }
    }
}

impl PlanetConfig {
    pub fn sample_height(&self, dir: Vec3) -> f32 {
        let n1 = self.perlin.get([dir.x as f64 * 1.9, dir.y as f64 * 1.9, dir.z as f64 * 1.9]) as f32;
        let n2 = self.perlin.get([dir.x as f64 * 4.8, dir.y as f64 * 4.8, dir.z as f64 * 4.8]) as f32 * 0.42;
        let n3 = self.perlin.get([dir.x as f64 * 11.0, dir.y as f64 * 11.0, dir.z as f64 * 11.0]) as f32 * 0.15;
        (n1 + n2 + n3) * 9.0
    }

    pub fn season_name(&self, pos: Vec3) -> &'static str {
        let tilt = (self.sun_angle * 0.08).sin();
        let prod = pos.normalize_or_zero().y * tilt;
        if prod > 0.15 { "Лето" } else if prod < -0.15 { "Зима" } else { "Межсезонье" }
    }

    pub fn sun_direction(&self) -> Vec3 {
        Vec3::new(self.sun_angle.cos(), 0.25, self.sun_angle.sin()).normalize()
    }

    // Физика погоды: возвращает (влажность/дождь 0..1, грозовая активность 0..1)
    pub fn local_weather(&self, pos: Vec3) -> (f32, f32) {
        let dir = pos.normalize_or_zero();
        let t = self.sun_angle * 0.4;
        let w = self.perlin.get([
            dir.x as f64 * 3.5 + t.cos() as f64,
            dir.y as f64 * 3.5,
            dir.z as f64 * 3.5 + t.sin() as f64,
        ]) as f32;
        let rain = ((w - 0.15) * 1.8).clamp(0.0, 1.0);
        let storm = ((w - 0.52) * 3.2).clamp(0.0, 1.0);
        (rain, storm)
    }

    // Барометрическая формула: в горах воздух разрежен и кислорода меньше
    pub fn local_air_oxygen(&self, pos: Vec3, base_o2: f32) -> f32 {
        let h = (pos.length() - self.radius).max(0.0);
        let altitude_factor = (-h * 0.16).exp();
        base_o2 * altitude_factor
    }

    pub fn local_temperature(&self, pos: Vec3) -> f32 {
        let dir = pos.normalize_or_zero();
        let sun_dot = dir.dot(self.sun_direction()).max(-0.5);
        let season_tilt = (self.sun_angle * 0.08).sin() * 0.42;
        let latitude = 1.0 - (dir.y - season_tilt).abs().clamp(0.0, 1.0);
        let h = pos.length() - self.radius;
        let depth = (-h).max(0.0);
        let altitude_cold = h.max(0.0) * 2.8; // В горах холоднее (адиабатический градиент)
        let (rain, _) = self.local_weather(pos);
        let vent_noise = self.perlin.get([dir.x as f64 * 8.0, dir.y as f64 * 8.0, dir.z as f64 * 8.0]) as f32;
        let hydrothermal = if depth > 3.5 && vent_noise > 0.25 { 24.0 } else { 0.0 };
        2.0 + latitude * 22.0 + sun_dot * 14.0 + hydrothermal + self.greenhouse_offset - altitude_cold - rain * 4.5
    }

    pub fn uv_radiation(&self, pos: Vec3) -> f32 {
        let dir = pos.normalize_or_zero();
        let sun_dot = dir.dot(self.sun_direction()).max(0.0);
        let depth = (self.radius - pos.length()).max(0.0);
        let water_attenuation = (-depth * 0.8).exp();
        sun_dot * water_attenuation * (1.0 - self.ozone_shield * 0.92)
    }

    pub fn ocean_current(&self, pos: Vec3) -> Vec3 {
        let dir = pos.normalize_or_zero();
        let east = Vec3::Y.cross(dir).normalize_or_zero();
        let north = dir.cross(east).normalize_or_zero();
        let t = self.sun_angle * 0.35;
        let lon = dir.z.atan2(dir.x) + t;
        let lat = dir.y * std::f32::consts::PI;
        let u_flow = (lat * 2.0).cos() * lon.cos() * 0.9 + lat.cos() * 0.4;
        let v_flow = (lat * 2.0).sin() * lon.sin() * 0.9;
        (east * u_flow + north * v_flow).reject_from_normalized(dir)
    }
}

pub fn build_planet_mesh(config: &PlanetConfig, subdivisions: u32) -> Mesh {
    let mut positions = Vec::new();
    let mut colors = Vec::new();
    let mut indices = Vec::new();

    let lat_steps = subdivisions;
    let lon_steps = subdivisions * 2;

    for lat in 0..=lat_steps {
        let v = lat as f32 / lat_steps as f32;
        let theta = v * std::f32::consts::PI;
        for lon in 0..=lon_steps {
            let u = lon as f32 / lon_steps as f32;
            let phi = u * std::f32::consts::TAU;

            let dir = Vec3::new(theta.sin() * phi.cos(), theta.cos(), theta.sin() * phi.sin()).normalize();
            let h = config.sample_height(dir);
            let r = config.radius + h;
            let pos = dir * r;
            positions.push([pos.x, pos.y, pos.z]);

            let color = if h > 5.2 {
                [0.92, 0.94, 0.98, 1.0]
            } else if h > 2.8 {
                [0.45, 0.43, 0.40, 1.0]
            } else if h > 0.45 {
                [0.14, 0.44, 0.18, 1.0]
            } else if h > -0.15 {
                [0.84, 0.76, 0.52, 1.0]
            } else {
                [0.04, 0.12, 0.25, 1.0]
            };
            colors.push(color);
        }
    }

    for lat in 0..lat_steps {
        for lon in 0..lon_steps {
            let first = lat * (lon_steps + 1) + lon;
            let second = first + lon_steps + 1;
            indices.extend_from_slice(&[first, first + 1, second, second, first + 1, second + 1]);
        }
    }

    let mut mesh = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default());
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, colors);
    mesh.insert_indices(Indices::U32(indices));
    mesh.compute_smooth_normals();
    mesh
}
