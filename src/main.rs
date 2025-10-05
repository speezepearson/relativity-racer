#![allow(dead_code)]

mod physics;

use bevy::prelude::*;
use bevy::render::camera::ClearColorConfig;
use physics::{Event, Point, Trajectory};

use crate::physics::gamma;

// ============================================================================
// Constants
// ============================================================================

const PX_PER_DIST_UNIT: f32 = 60.0;
const SEC_PER_TIME_UNIT: f32 = 1.0;
const PLAYER_ACCELERATION: f64 = 0.3;
const MAX_DT_CHUNK: f64 = 0.1; // Max time step for smooth relativistic integration
const CLOCK_SPAWN_DISTANCE: f64 = 15.0; // Spawn clocks within this distance
const CLOCK_DESPAWN_DISTANCE: f64 = 20.0; // Despawn clocks beyond this distance
const DEBUG_UI_OFFSET_X: f32 = 350.0; // Debug UI horizontal offset from camera center
const DEBUG_UI_OFFSET_Y: f32 = 280.0; // Debug UI vertical offset from camera center

// ============================================================================
// Components
// ============================================================================

#[derive(Component)]
struct Player {
    position: Point,
    velocity: physics::Vector,
    time: f64,
}

#[derive(Component)]
struct FieldElement {
    grid_x: i64,
    grid_y: i64,
}

// Resource to track which clocks have been spawned
#[derive(Resource, Default)]
struct SpawnedClocks {
    clocks: std::collections::HashSet<(i64, i64)>,
}

// Resource for shared clock assets to avoid creating new meshes per clock
#[derive(Resource)]
struct ClockAssets {
    long_hand_mesh: Handle<Mesh>,
    short_hand_mesh: Handle<Mesh>,
}

#[derive(Component)]
struct ClockLongHand;

#[derive(Component)]
struct ClockShortHand;

#[derive(Component)]
struct DebugUI;

#[derive(Component)]
struct DebugText;

// ============================================================================
// Main
// ============================================================================

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .init_resource::<SpawnedClocks>()
        .add_systems(Startup, (setup, setup_clock_assets).chain())
        .add_systems(
            Update,
            (
                move_player,
                update_camera,
                spawn_nearby_clocks,
                despawn_distant_clocks,
                update_field_clock_hands,
                update_debug_text,
            )
                .chain(),
        )
        .run();
}

// ============================================================================
// Setup Systems
// ============================================================================

fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
) {
    commands.spawn(Camera2dBundle {
        camera: Camera {
            clear_color: ClearColorConfig::Custom(Color::BLACK),
            ..default()
        },
        ..default()
    });
    spawn_player(&mut commands, &mut meshes, &mut materials);
    spawn_debug_ui(&mut commands, &mut meshes, &mut materials);
}

fn setup_clock_assets(mut commands: Commands, mut meshes: ResMut<Assets<Mesh>>) {
    let long_hand_length = PX_PER_DIST_UNIT / 3.0;
    let short_hand_length = PX_PER_DIST_UNIT / 5.0;
    let hand_width = PX_PER_DIST_UNIT / 30.0;

    commands.insert_resource(ClockAssets {
        long_hand_mesh: meshes.add(create_hand_mesh(hand_width, long_hand_length)),
        short_hand_mesh: meshes.add(create_hand_mesh(hand_width, short_hand_length)),
    });
}

fn spawn_debug_ui(
    commands: &mut Commands,
    meshes: &mut ResMut<Assets<Mesh>>,
    materials: &mut ResMut<Assets<ColorMaterial>>,
) {
    let box_mesh = meshes.add(Rectangle::new(200.0, 80.0));
    let box_material = materials.add(Color::srgba(0.0, 0.0, 0.0, 0.7));

    commands
        .spawn((
            DebugUI,
            ColorMesh2dBundle {
                mesh: box_mesh.into(),
                material: box_material,
                transform: Transform::from_xyz(DEBUG_UI_OFFSET_X, DEBUG_UI_OFFSET_Y, 99.0),
                ..default()
            },
        ))
        .with_children(|parent| {
            parent.spawn((
                DebugText,
                Text2dBundle {
                    text: Text::from_section(
                        "",
                        TextStyle {
                            font_size: 20.0,
                            color: Color::WHITE,
                            ..default()
                        },
                    ),
                    transform: Transform::from_xyz(0.0, 0.0, 1.0),
                    ..default()
                },
            ));
        });
}

fn spawn_clock_at(
    commands: &mut Commands,
    clock_assets: &ClockAssets,
    materials: &mut ResMut<Assets<ColorMaterial>>,
    grid_x: i64,
    grid_y: i64,
) {
    let trajectory = Trajectory::new(Event::new(0.0, grid_x as f64, grid_y as f64), vec![]);
    let pos = trajectory.first().r;
    let clock_pos = Vec3::new(
        pos.x as f32 * PX_PER_DIST_UNIT,
        pos.y as f32 * PX_PER_DIST_UNIT,
        0.0,
    );

    // Create individual materials for this clock (will be updated each frame for Doppler shift)
    let hand_material = materials.add(Color::srgba(0.9, 0.9, 0.9, 1.0));

    commands
        .spawn((
            FieldElement { grid_x, grid_y },
            SpatialBundle {
                transform: Transform::from_translation(clock_pos),
                ..default()
            },
        ))
        .with_children(|parent| {
            parent.spawn((
                ClockLongHand,
                ColorMesh2dBundle {
                    mesh: clock_assets.long_hand_mesh.clone().into(),
                    material: hand_material.clone(),
                    transform: Transform::from_xyz(0.0, 0.0, 0.1),
                    ..default()
                },
            ));

            parent.spawn((
                ClockShortHand,
                ColorMesh2dBundle {
                    mesh: clock_assets.short_hand_mesh.clone().into(),
                    material: hand_material.clone(),
                    transform: Transform::from_xyz(0.0, 0.0, 0.2),
                    ..default()
                },
            ));
        });
}

fn spawn_player(
    commands: &mut Commands,
    meshes: &mut ResMut<Assets<Mesh>>,
    materials: &mut ResMut<Assets<ColorMaterial>>,
) {
    let circle_mesh = meshes.add(Circle::new(1.0));
    let red_material = materials.add(Color::srgb(0.8, 0.2, 0.2));

    commands.spawn((
        Player {
            position: Point::new(0.0, 0.0),
            velocity: physics::Vector::zero(),
            time: 0.0,
        },
        ColorMesh2dBundle {
            mesh: circle_mesh.into(),
            material: red_material,
            transform: Transform::from_xyz(0.0, 0.0, 1.0).with_scale(Vec3::splat(8.0)),
            ..default()
        },
    ));
}

// ============================================================================
// Helper Functions
// ============================================================================

/// Create a rectangle mesh with pivot at the bottom (for clock hands).
fn create_hand_mesh(width: f32, height: f32) -> Mesh {
    let hw = width / 2.0;
    Mesh::new(
        bevy::render::mesh::PrimitiveTopology::TriangleList,
        bevy::render::render_asset::RenderAssetUsages::default(),
    )
    .with_inserted_attribute(
        Mesh::ATTRIBUTE_POSITION,
        vec![
            [-hw, 0.0, 0.0],    // bottom left
            [hw, 0.0, 0.0],     // bottom right
            [hw, height, 0.0],  // top right
            [-hw, height, 0.0], // top left
        ],
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, vec![[0.0, 0.0, 1.0]; 4])
    .with_inserted_attribute(
        Mesh::ATTRIBUTE_UV_0,
        vec![[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]],
    )
    .with_inserted_indices(bevy::render::mesh::Indices::U32(vec![0, 1, 2, 0, 2, 3]))
}

// ============================================================================
// Update Systems
// ============================================================================

fn move_player(
    keyboard: Res<ButtonInput<KeyCode>>,
    time: Res<Time>,
    mut query: Query<(&mut Transform, &mut Player)>,
) {
    let (mut transform, mut player) = query.single_mut();

    let dt_sec = time.delta_seconds();
    let mut dt = (dt_sec / SEC_PER_TIME_UNIT) as f64 * gamma(&player.velocity);

    // Determine acceleration direction
    let mut accel_x = 0.0;
    let mut accel_y = 0.0;

    if keyboard.pressed(KeyCode::ArrowLeft) {
        accel_x -= PLAYER_ACCELERATION;
    }
    if keyboard.pressed(KeyCode::ArrowRight) {
        accel_x += PLAYER_ACCELERATION;
    }
    if keyboard.pressed(KeyCode::ArrowUp) {
        accel_y += PLAYER_ACCELERATION;
    }
    if keyboard.pressed(KeyCode::ArrowDown) {
        accel_y -= PLAYER_ACCELERATION;
    }

    // Apply acceleration in small chunks for smooth relativistic effects
    while dt > 0.0 {
        let dt_chunk = dt.min(MAX_DT_CHUNK);

        let delta_v =
            physics::Vector::<physics::MaybeZero>::new(accel_x * dt_chunk, accel_y * dt_chunk);
        player.velocity = physics::add_velocity(&player.velocity, &delta_v);

        player.position.x += player.velocity.dx * dt_chunk;
        player.position.y += player.velocity.dy * dt_chunk;
        player.time += dt_chunk;

        dt -= dt_chunk;
    }

    transform.translation.x = player.position.x as f32 * PX_PER_DIST_UNIT;
    transform.translation.y = player.position.y as f32 * PX_PER_DIST_UNIT;
}

fn update_camera(
    player_query: Query<&Transform, With<Player>>,
    mut camera_query: Query<&mut Transform, (With<Camera>, Without<Player>)>,
) {
    let player_transform = player_query.single();
    let mut camera_transform = camera_query.single_mut();

    camera_transform.translation.x = player_transform.translation.x;
    camera_transform.translation.y = player_transform.translation.y;
}

fn spawn_nearby_clocks(
    mut commands: Commands,
    clock_assets: Res<ClockAssets>,
    mut materials: ResMut<Assets<ColorMaterial>>,
    player_query: Query<&Player>,
    mut spawned_clocks: ResMut<SpawnedClocks>,
) {
    let player = player_query.single();
    let player_gamma = physics::gamma(&player.velocity);

    // Expand search range to account for length contraction
    // Objects far away in the rest frame can appear close due to contraction
    let search_distance = CLOCK_SPAWN_DISTANCE * player_gamma;

    let min_x = (player.position.x - search_distance).floor() as i64;
    let max_x = (player.position.x + search_distance).ceil() as i64;
    let min_y = (player.position.y - search_distance).floor() as i64;
    let max_y = (player.position.y + search_distance).ceil() as i64;

    for grid_x in min_x..=max_x {
        for grid_y in min_y..=max_y {
            let grid_pos = (grid_x, grid_y);

            // Check if already spawned
            if spawned_clocks.clocks.contains(&grid_pos) {
                continue;
            }

            // Calculate contracted distance (what the player sees)
            let displacement = physics::Vector::<physics::MaybeZero>::new(
                grid_x as f64 - player.position.x,
                grid_y as f64 - player.position.y,
            );

            let contracted_displacement =
                match (displacement.as_nonzero(), player.velocity.as_nonzero()) {
                    (None, _) => displacement,
                    (Some(_), None) => displacement,
                    (Some(displacement), Some(v_nonzero)) => {
                        let (par, perp) = displacement.parperp(&v_nonzero);
                        par / player_gamma + perp
                    }
                };

            let contracted_distance = contracted_displacement.norm();

            if contracted_distance <= CLOCK_SPAWN_DISTANCE {
                spawn_clock_at(&mut commands, &clock_assets, &mut materials, grid_x, grid_y);
                spawned_clocks.clocks.insert(grid_pos);
            }
        }
    }
}

fn despawn_distant_clocks(
    mut commands: Commands,
    player_query: Query<&Player>,
    clock_query: Query<(Entity, &FieldElement)>,
    mut spawned_clocks: ResMut<SpawnedClocks>,
) {
    let player = player_query.single();
    let player_gamma = physics::gamma(&player.velocity);

    for (entity, field_element) in clock_query.iter() {
        // Calculate contracted distance (what the player sees)
        let displacement = physics::Vector::<physics::MaybeZero>::new(
            field_element.grid_x as f64 - player.position.x,
            field_element.grid_y as f64 - player.position.y,
        );

        let contracted_displacement =
            match (displacement.as_nonzero(), player.velocity.as_nonzero()) {
                (None, _) => displacement,
                (Some(_), None) => displacement,
                (Some(displacement), Some(v_nonzero)) => {
                    let (par, perp) = displacement.parperp(&v_nonzero);
                    par / player_gamma + perp
                }
            };

        let contracted_distance = contracted_displacement.norm();

        if contracted_distance > CLOCK_DESPAWN_DISTANCE {
            commands.entity(entity).despawn_recursive();
            spawned_clocks
                .clocks
                .remove(&(field_element.grid_x, field_element.grid_y));
        }
    }
}

fn update_debug_text(
    player_query: Query<&Player>,
    camera_query: Query<&Transform, With<Camera>>,
    clock_query: Query<&FieldElement>,
    mut ui_query: Query<&mut Transform, (With<DebugUI>, Without<Camera>)>,
    mut text_query: Query<&mut Text, With<DebugText>>,
) {
    let player = player_query.single();
    let camera_transform = camera_query.single();
    let clock_count = clock_query.iter().count();

    let velocity = player.velocity.norm();
    let gamma = physics::gamma(&player.velocity);

    // Update parent position to follow camera
    if let Ok(mut ui_transform) = ui_query.get_single_mut() {
        ui_transform.translation.x = camera_transform.translation.x + DEBUG_UI_OFFSET_X;
        ui_transform.translation.y = camera_transform.translation.y + DEBUG_UI_OFFSET_Y;
    }

    // Update text content (child automatically follows parent)
    if let Ok(mut text) = text_query.get_single_mut() {
        text.sections[0].value = format!(
            "Velocity: {:.3}\nGamma: {:.3}\nClocks: {}",
            velocity, gamma, clock_count
        );
    }
}

fn update_field_clock_hands(
    player_query: Query<&Player>,
    mut field_query: Query<
        (&FieldElement, &Children, &mut Transform),
        (Without<ClockLongHand>, Without<ClockShortHand>),
    >,
    mut long_hand_query: Query<
        (&mut Transform, &Handle<ColorMaterial>),
        (
            With<ClockLongHand>,
            Without<ClockShortHand>,
            Without<FieldElement>,
        ),
    >,
    mut short_hand_query: Query<
        (&mut Transform, &Handle<ColorMaterial>),
        (
            With<ClockShortHand>,
            Without<ClockLongHand>,
            Without<FieldElement>,
        ),
    >,
    mut materials: ResMut<Assets<ColorMaterial>>,
) {
    let player = player_query.single();
    let player_event = Event::new(player.time, player.position.x, player.position.y);
    let player_gamma = physics::gamma(&player.velocity);
    // println!(
    //     "v = {}, player_gamma: {}",
    //     player.velocity.norm(),
    //     player_gamma
    // );

    for (field_element, children, mut clock_transform) in field_query.iter_mut() {
        let event_on_lightcone =
            Trajectory::stationary_xy(field_element.grid_x as f64, field_element.grid_y as f64)
                .interpolate_on_past_lightcone(&player_event);
        let time = event_on_lightcone.t;

        // Apply length contraction
        let displacement = event_on_lightcone.r - player.position;

        let contracted_displacement =
            match (displacement.as_nonzero(), player.velocity.as_nonzero()) {
                (None, _) => displacement,
                (Some(_), None) => displacement,
                (Some(displacement), Some(v_nonzero)) => {
                    // if field_element.trajectory.first().r.x == 0.0
                    //     && field_element.trajectory.first().r.y == 0.0
                    // {
                    //     println!("displacement: {:?}", displacement);
                    // }
                    let (par, perp) = displacement.parperp(&v_nonzero);
                    par / player_gamma + perp
                }
            };

        let contracted_pos = player.position + contracted_displacement;

        clock_transform.translation.y = contracted_pos.y as f32 * PX_PER_DIST_UNIT;
        clock_transform.translation.x = contracted_pos.x as f32 * PX_PER_DIST_UNIT;

        // Apply length contraction scaling to the clock itself
        // Squash along the velocity direction by rotating, scaling, then counter-rotating children
        if let Some(v_nonzero) = player.velocity.as_nonzero() {
            let v_angle = v_nonzero.dy.atan2(v_nonzero.dx) as f32;
            let scale_factor = 1.0 / player_gamma as f32;

            // Rotate clock to align with velocity, then scale x-axis
            clock_transform.rotation = Quat::from_rotation_z(v_angle);
            clock_transform.scale = Vec3::new(scale_factor, 1.0, 1.0);
        } else {
            clock_transform.rotation = Quat::IDENTITY;
            clock_transform.scale = Vec3::ONE;
        }

        // Long hand: one rotation per 10 time units
        let long_angle = (time / 10.0 * std::f64::consts::TAU) as f32;
        // Short hand: one rotation per 100 time units
        let short_angle = (time / 100.0 * std::f64::consts::TAU) as f32;

        // Calculate Doppler shift color and opacity
        // S = velocity of clock toward player in player's rest frame
        let s = if let Some(v_nonzero) = player.velocity.as_nonzero() {
            let clock_pos = Point::new(field_element.grid_x as f64, field_element.grid_y as f64);
            let displacement = clock_pos - player.position;
            if let Some(displacement_nonzero) = displacement.as_nonzero() {
                let unit_displacement = displacement_nonzero.unit();
                // Relative velocity of clock in player's frame is -player.velocity
                v_nonzero.dot(&unit_displacement)
            } else {
                0.0
            }
        } else {
            0.0
        };

        // Map S to hue: -1=red (0°), 0=green (120°), 1=blue (240°)
        let hue = if s < 0.0 {
            // Between red and green: 0° to 120°
            let t = (s + 1.0).max(0.0); // 0 at s=-1, 1 at s=0
            t * 120.0
        } else {
            // Between green and blue: 120° to 240°
            let t = s.min(1.0); // 0 at s=0, 1 at s=1
            120.0 + t * 120.0
        };

        // Lightness using tanh: clocks behind are dim, clocks in front are bright
        let lightness = ((1.0 + s.tanh()) / 2.0) as f32;
        let color = Color::hsl(hue as f32, 1.0, lightness);

        // Counter-rotate children to cancel out parent's rotation
        let counter_rotation = clock_transform.rotation.inverse();

        for &child in children.iter() {
            if let Ok((mut transform, material_handle)) = long_hand_query.get_mut(child) {
                transform.rotation = counter_rotation * Quat::from_rotation_z(-long_angle);
                if let Some(material) = materials.get_mut(material_handle) {
                    material.color = color;
                }
            }
            if let Ok((mut transform, material_handle)) = short_hand_query.get_mut(child) {
                transform.rotation = counter_rotation * Quat::from_rotation_z(-short_angle);
                if let Some(material) = materials.get_mut(material_handle) {
                    material.color = color;
                }
            }
        }
    }
}
