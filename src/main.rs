mod avatar;
mod biology;
mod brain;
mod chemistry;
mod creatures;
mod language;
mod planet;
mod translator;
mod ui;

use avatar::AvatarState;
use bevy::input::mouse::{MouseMotion, MouseWheel};
use bevy::prelude::*;
use bevy_egui::{EguiContexts, EguiPlugin};
use creatures::{PlantKind, PropKind};
use planet::{build_planet_mesh, PlanetConfig, PLANET_RADIUS};
use translator::TranslatorState;
use ui::{draw_ui_system, SimulationWorld};

#[derive(Component)]
struct OrbitCamera { pub radius: f32, pub yaw: f32, pub pitch: f32 }

#[derive(Component)]
struct SunLight;

#[derive(Component)]
struct CellVisual { pub index: usize }

#[derive(Component)]
struct CreatureVisual { pub index: usize }

#[derive(Component)]
struct PropVisual { pub index: usize }

#[derive(Component)]
struct SelectionMarker;

#[derive(Component)]
struct AvatarMarker;

fn main() {
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Genesis World - Evolutionary Mind & Avatar".into(),
                resolution: (1280.0_f32, 800.0_f32).into(),
                ..default()
            }),
            ..default()
        }))
        .add_plugins(EguiPlugin)
        .insert_resource(ClearColor(Color::srgb(0.01, 0.015, 0.03)))
        .init_resource::<PlanetConfig>()
        .init_resource::<SimulationWorld>()
        .init_resource::<AvatarState>()
        .init_resource::<TranslatorState>()
        .add_systems(Startup, setup_scene)
        .add_systems(Update, (avatar_control_system, pick_organism_system, orbit_camera_system, update_simulation_system, sync_visuals_system, draw_ui_system))
        .run();
}

fn setup_scene(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    planet: Res<PlanetConfig>,
    sim: Res<SimulationWorld>,
) {
    let planet_mesh = build_planet_mesh(&planet, 140);
    commands.spawn((
        Mesh3d(meshes.add(planet_mesh)),
        MeshMaterial3d(materials.add(StandardMaterial { base_color: Color::WHITE, perceptual_roughness: 0.9, reflectance: 0.1, ..default() })),
    ));
    commands.spawn((
        Mesh3d(meshes.add(Sphere::new(PLANET_RADIUS - 0.1).mesh().ico(4).unwrap())),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::srgb(0.03, 0.22, 0.48), perceptual_roughness: 0.35,
            alpha_mode: AlphaMode::Opaque, cull_mode: Some(bevy::render::render_resource::Face::Back), ..default()
        })),
    ));
    commands.spawn((
        DirectionalLight { illuminance: 24_000.0, shadows_enabled: false, ..default() },
        Transform::from_xyz(300.0, 80.0, 0.0).looking_at(Vec3::ZERO, Vec3::Y),
        SunLight,
    ));
    commands.insert_resource(AmbientLight { color: Color::srgb(0.35, 0.45, 0.65), brightness: 220.0 });
    commands.spawn((
        Camera3d::default(),
        Transform::from_xyz(0.0, 60.0, 220.0).looking_at(Vec3::ZERO, Vec3::Y),
        OrbitCamera { radius: 235.0, yaw: 0.0, pitch: 0.25 },
    ));
    commands.spawn((
        Mesh3d(meshes.add(Sphere::new(1.5).mesh().ico(2).unwrap())),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::srgb(1.0, 0.9, 0.1), emissive: LinearRgba::new(4.0, 3.5, 0.2, 1.0), unlit: true, ..default()
        })),
        Transform::default(), Visibility::Hidden, SelectionMarker,
    ));
    commands.spawn((
        Mesh3d(meshes.add(Capsule3d::new(0.45, 1.3).mesh())),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::srgb(1.0, 0.85, 0.2), emissive: LinearRgba::new(3.5, 2.5, 0.3, 1.0), unlit: true, ..default()
        })),
        Transform::default(), Visibility::Hidden, AvatarMarker,
    ));

    let grass_mesh = meshes.add(Sphere::new(0.45).mesh().ico(1).unwrap());
    let tree_mesh = meshes.add(Cylinder::new(0.35, 2.6).mesh());
    let grass_mat = materials.add(StandardMaterial { base_color: Color::srgb(0.15, 0.72, 0.22), ..default() });
    let tree_mat = materials.add(StandardMaterial { base_color: Color::srgb(0.42, 0.26, 0.12), ..default() });
    for p in &sim.plants {
        let up = p.pos.normalize_or_zero();
        let rot = Quat::from_rotation_arc(Vec3::Y, up);
        let (m, mat) = if p.kind == PlantKind::FruitTree { (tree_mesh.clone(), tree_mat.clone()) } else { (grass_mesh.clone(), grass_mat.clone()) };
        commands.spawn((Mesh3d(m), MeshMaterial3d(mat), Transform::from_translation(p.pos + up * (p.height * 0.4)).with_rotation(rot)));
        if p.kind == PlantKind::FruitTree {
            commands.spawn((Mesh3d(grass_mesh.clone()), MeshMaterial3d(grass_mat.clone()), Transform::from_translation(p.pos + up * (p.height * 0.85)).with_scale(Vec3::splat(2.4))));
        }
    }

    let prop_mesh = meshes.add(Cuboid::new(0.4, 0.4, 0.4).mesh());
    let stone_mat = materials.add(StandardMaterial { base_color: Color::srgb(0.6, 0.62, 0.65), ..default() });
    let stick_mat = materials.add(StandardMaterial { base_color: Color::srgb(0.55, 0.35, 0.15), ..default() });
    for i in 0..320 {
        let pr_pos = sim.props.get(i).map(|p| p.pos).unwrap_or(Vec3::ZERO);
        let mat = if i % 2 == 0 { stone_mat.clone() } else { stick_mat.clone() };
        commands.spawn((Mesh3d(prop_mesh.clone()), MeshMaterial3d(mat), Transform::from_translation(pr_pos), PropVisual { index: i }));
    }

    let cell_mesh = meshes.add(Sphere::new(0.55).mesh().ico(1).unwrap());
    let cell_mat = materials.add(StandardMaterial { base_color: Color::srgb(0.2, 0.9, 0.5), emissive: LinearRgba::new(0.2, 0.8, 0.4, 1.0), ..default() });
    for i in 0..2200 {
        commands.spawn((Mesh3d(cell_mesh.clone()), MeshMaterial3d(cell_mat.clone()), Transform::default(), Visibility::Hidden, CellVisual { index: i }));
    }

    let creature_mesh = meshes.add(Capsule3d::new(0.55, 1.4).mesh());
    let creature_mat = materials.add(StandardMaterial { base_color: Color::srgb(0.95, 0.55, 0.2), perceptual_roughness: 0.5, ..default() });
    for i in 0..260 {
        commands.spawn((Mesh3d(creature_mesh.clone()), MeshMaterial3d(creature_mat.clone()), Transform::default(), Visibility::Hidden, CreatureVisual { index: i }));
    }
}

fn avatar_control_system(
    mut contexts: EguiContexts,
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    planet: Res<PlanetConfig>,
    mut avatar: ResMut<AvatarState>,
) {
    if !avatar.active || contexts.ctx_mut().wants_keyboard_input() { return; }
    let dt = time.delta_secs().min(0.05);
    let up = avatar.pos.normalize_or_zero();
    let mut fwd = avatar.forward.reject_from_normalized(up).normalize_or_zero();
    if fwd.length_squared() < 0.1 { fwd = Vec3::Y.cross(up).normalize_or_zero(); }

    if keys.pressed(KeyCode::KeyA) { fwd = Quat::from_axis_angle(up, 2.2 * dt) * fwd; }
    if keys.pressed(KeyCode::KeyD) { fwd = Quat::from_axis_angle(up, -2.2 * dt) * fwd; }
    avatar.forward = fwd.reject_from_normalized(up).normalize_or_zero();

    let mut move_dir = Vec3::ZERO;
    if keys.pressed(KeyCode::KeyW) { move_dir += avatar.forward; }
    if keys.pressed(KeyCode::KeyS) { move_dir -= avatar.forward; }
    if move_dir.length_squared() > 0.01 {
        let next_pos = avatar.pos + move_dir.normalize() * 9.0 * dt;
        let next_up = next_pos.normalize_or_zero();
        let h = planet.sample_height(next_up).max(0.05);
        avatar.pos = next_up * (planet.radius + h);
    }
}

fn pick_organism_system(
    mouse_buttons: Res<ButtonInput<MouseButton>>,
    windows: Query<&Window>,
    camera_q: Query<(&Camera, &GlobalTransform), With<OrbitCamera>>,
    mut sim: ResMut<SimulationWorld>,
) {
    if !mouse_buttons.just_pressed(MouseButton::Right) { return; }
    let Ok(window) = windows.get_single() else { return; };
    let Some(cursor_pos) = window.cursor_position() else { return; };
    let Ok((camera, cam_transform)) = camera_q.get_single() else { return; };
    let Ok(ray) = camera.viewport_to_world(cam_transform, cursor_pos) else { return; };

    let mut best_creature = None;
    let mut best_c_dist = 5.5_f32;
    for cr in &sim.creatures {
        if (cr.pos - ray.origin).length() > ray.origin.length() { continue; }
        let to_cr = cr.pos - ray.origin;
        let proj = to_cr.dot(*ray.direction);
        if proj > 0.0 {
            let dist = (cr.pos - (ray.origin + *ray.direction * proj)).length();
            if dist < best_c_dist { best_c_dist = dist; best_creature = Some(cr.id); }
        }
    }
    if let Some(cid) = best_creature {
        sim.selected_creature_id = Some(cid);
        sim.selected_cell_id = None;
        return;
    }

    let mut best_cell = None;
    let mut best_dist = 4.5_f32;
    for cell in &sim.cells {
        let surface_pos = cell.pos.normalize_or_zero() * (PLANET_RADIUS + 0.15);
        if (surface_pos - ray.origin).length() > ray.origin.length() { continue; }
        let to_cell = surface_pos - ray.origin;
        let proj = to_cell.dot(*ray.direction);
        if proj > 0.0 {
            let dist = (surface_pos - (ray.origin + *ray.direction * proj)).length();
            if dist < best_dist { best_dist = dist; best_cell = Some(cell.id); }
        }
    }
    if let Some(id) = best_cell {
        sim.selected_cell_id = Some(id);
        sim.selected_creature_id = None;
    }
}

fn orbit_camera_system(
    mouse_buttons: Res<ButtonInput<MouseButton>>,
    mut mouse_motion: EventReader<MouseMotion>,
    mut mouse_wheel: EventReader<MouseWheel>,
    sim: Res<SimulationWorld>,
    avatar: Res<AvatarState>,
    mut query: Query<(&mut OrbitCamera, &mut Transform)>,
) {
    let Ok((mut orbit, mut transform)) = query.get_single_mut() else { return; };
    if avatar.active {
        let up = avatar.pos.normalize_or_zero();
        let cam_pos = avatar.pos - avatar.forward * 14.0 + up * 8.0;
        transform.translation = transform.translation.lerp(cam_pos, 0.15);
        transform.look_at(avatar.pos + up * 1.5, up);
        mouse_motion.clear();
        mouse_wheel.clear();
        return;
    }

    if mouse_buttons.pressed(MouseButton::Left) {
        for ev in mouse_motion.read() {
            orbit.yaw -= ev.delta.x * 0.005;
            orbit.pitch = (orbit.pitch + ev.delta.y * 0.005).clamp(-1.45, 1.45);
        }
    } else { mouse_motion.clear(); }
    for ev in mouse_wheel.read() { orbit.radius = (orbit.radius - ev.y * 8.0).clamp(112.0, 450.0); }

    if sim.follow_selected {
        let target_pos = sim.selected_creature_id
            .and_then(|cid| sim.creatures.iter().find(|c| c.id == cid).map(|c| c.pos))
            .or_else(|| sim.selected_cell_id.and_then(|id| sim.cells.iter().find(|c| c.id == id).map(|c| c.pos)));
        if let Some(p) = target_pos {
            let dir = p.normalize_or_zero();
            orbit.pitch = dir.y.asin().clamp(-1.4, 1.4);
            orbit.yaw = dir.x.atan2(dir.z);
        }
    }
    let x = orbit.radius * orbit.pitch.cos() * orbit.yaw.sin();
    let y = orbit.radius * orbit.pitch.sin();
    let z = orbit.radius * orbit.pitch.cos() * orbit.yaw.cos();
    transform.translation = Vec3::new(x, y, z);
    transform.look_at(Vec3::ZERO, Vec3::Y);
}

fn update_simulation_system(
    time: Res<Time>,
    mut planet: ResMut<PlanetConfig>,
    mut sim: ResMut<SimulationWorld>,
    mut sun_query: Query<&mut Transform, With<SunLight>>,
) {
    if sim.paused || sim.fast_forward_rx.is_some() { return; }
    let steps = sim.time_scale.max(1.0) as usize;
    let dt = time.delta_secs().min(0.05);
    for _ in 0..steps {
        planet.sun_angle += 0.08 * dt;
        sim.virtual_years += (0.01 * dt) as f64;
        planet.ozone_shield = ((sim.chem.global_oxygen() - 20.0) / 140.0).clamp(0.05, 1.0);
        planet.greenhouse_offset = ((sim.chem.global_carbon() - 80.0) * 0.06).clamp(-4.0, 8.0);
        let mut max_gen = sim.max_generation;
        let mut max_c_gen = sim.max_creature_gen;
        let mut new_events = Vec::new();
        let year = sim.virtual_years;
        let SimulationWorld { ref mut cells, ref mut creatures, ref mut plants, ref mut props, ref mut chem, .. } = *sim;
        SimulationWorld::step_simulation(cells, creatures, plants, props, chem, &planet, dt, &mut max_gen, &mut max_c_gen, &mut new_events, year);
        sim.max_generation = max_gen;
        sim.max_creature_gen = max_c_gen;
        for ev in new_events { sim.event_log.push(ev); }
    }
    if let Ok(mut sun_tf) = sun_query.get_single_mut() {
        let dir = planet.sun_direction();
        sun_tf.translation = dir * 300.0;
        sun_tf.look_at(Vec3::ZERO, Vec3::Y);
    }
}

fn sync_visuals_system(
    sim: Res<SimulationWorld>,
    avatar: Res<AvatarState>,
    mut cell_q: Query<(&CellVisual, &mut Transform, &mut Visibility), (Without<CreatureVisual>, Without<PropVisual>, Without<SelectionMarker>, Without<AvatarMarker>)>,
    mut cr_q: Query<(&CreatureVisual, &mut Transform, &mut Visibility), (Without<CellVisual>, Without<PropVisual>, Without<SelectionMarker>, Without<AvatarMarker>)>,
    mut prop_q: Query<(&PropVisual, &mut Transform), (Without<CellVisual>, Without<CreatureVisual>, Without<SelectionMarker>, Without<AvatarMarker>)>,
    mut marker_q: Query<(&mut Transform, &mut Visibility), (With<SelectionMarker>, Without<CellVisual>, Without<CreatureVisual>, Without<AvatarMarker>)>,
    mut av_q: Query<(&mut Transform, &mut Visibility), (With<AvatarMarker>, Without<CellVisual>, Without<CreatureVisual>, Without<SelectionMarker>)>,
) {
    if sim.fast_forward_rx.is_some() {
        for (_, _, mut vis) in cell_q.iter_mut() { *vis = Visibility::Hidden; }
        for (_, _, mut vis) in cr_q.iter_mut() { *vis = Visibility::Hidden; }
        if let Ok((_, mut m_vis)) = marker_q.get_single_mut() { *m_vis = Visibility::Hidden; }
        return;
    }

    for (visual, mut transform, mut vis) in cell_q.iter_mut() {
        if let Some(cell) = sim.cells.get(visual.index) {
            *vis = Visibility::Visible;
            transform.translation = cell.pos.normalize_or_zero() * (PLANET_RADIUS + 0.15);
            transform.scale = Vec3::splat(cell.genome.size);
        } else { *vis = Visibility::Hidden; }
    }

    for (visual, mut transform, mut vis) in cr_q.iter_mut() {
        if let Some(cr) = sim.creatures.get(visual.index) {
            *vis = Visibility::Visible;
            let up = cr.pos.normalize_or_zero();
            let fwd = cr.forward.reject_from_normalized(up).normalize_or_zero();
            let fwd = if fwd.length_squared() > 0.1 { fwd } else { Vec3::Y.cross(up).normalize_or_zero() };
            let right = fwd.cross(up).normalize_or_zero();
            let body_r = (cr.genome.size * 0.42).clamp(0.22, 0.45);
            let body_h = (cr.segments as f32 * 0.14).clamp(0.45, 1.1);

            if cr.bipedal_ratio > 0.5 {
                transform.scale = Vec3::new(body_r * 1.8, body_h, body_r * 1.8);
                transform.rotation = Quat::from_mat3(&Mat3::from_cols(right, up, -fwd));
                transform.translation = cr.pos + up * (body_h * 0.7 + body_r);
            } else {
                transform.scale = Vec3::new(body_r * 2.0, body_h, body_r * 1.6);
                transform.rotation = Quat::from_mat3(&Mat3::from_cols(right, fwd, up));
                transform.translation = cr.pos + up * (body_r * 0.8);
            }
        } else { *vis = Visibility::Hidden; }
    }

    for (visual, mut transform) in prop_q.iter_mut() {
        if let Some(pr) = sim.props.get(visual.index) {
            transform.translation = pr.pos;
            let s = match pr.kind { PropKind::Campfire => 1.8, PropKind::Shelter => 2.8, _ => 1.0 };
            transform.scale = Vec3::splat(s);
        }
    }

    if let Ok((mut m_tf, mut m_vis)) = marker_q.get_single_mut() {
        let target = sim.selected_creature_id
            .and_then(|cid| sim.creatures.iter().find(|c| c.id == cid).map(|c| c.pos + c.pos.normalize_or_zero() * 1.2))
            .or_else(|| sim.selected_cell_id.and_then(|id| sim.cells.iter().find(|c| c.id == id).map(|c| c.pos.normalize_or_zero() * (PLANET_RADIUS + 0.35))));
        if let Some(pos) = target { *m_vis = Visibility::Visible; m_tf.translation = pos; } else { *m_vis = Visibility::Hidden; }
    }

if let Ok((mut a_tf, mut a_vis)) = av_q.get_single_mut() {
if avatar.active {
*a_vis = Visibility::Visible;
let up = avatar.pos.normalize_or_zero();
a_tf.translation = avatar.pos + up * 1.1;
a_tf.rotation = Quat::from_rotation_arc(Vec3::Y, up);
} else { *a_vis = Visibility::Hidden; }
}
}

