#![allow(dead_code)]

mod physics;

use bevy::prelude::*;
use physics::{Event, Point, Trajectory};

use crate::physics::gamma;

// ============================================================================
// Constants
// ============================================================================

const PX_PER_DIST_UNIT: f32 = 60.0;
const SEC_PER_TIME_UNIT: f32 = 1.0;
const PLAYER_ACCELERATION: f64 = 0.3;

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
    trajectory: Trajectory,
}

#[derive(Component)]
struct ClockLongHand;

#[derive(Component)]
struct ClockShortHand;

// ============================================================================
// Main
// ============================================================================

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_systems(Startup, setup)
        .add_systems(
            Update,
            (move_player, update_camera, update_field_clock_hands).chain(),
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
    commands.spawn(Camera2dBundle::default());

    spawn_field(&mut commands, &mut meshes, &mut materials);
    spawn_player(&mut commands, &mut meshes, &mut materials);
}

fn spawn_field(
    commands: &mut Commands,
    meshes: &mut ResMut<Assets<Mesh>>,
    materials: &mut ResMut<Assets<ColorMaterial>>,
) {
    let field = (-10..=10)
        .flat_map(|x| {
            (-10..=10).map(move |y| Trajectory::new(Event::new(0.0, x as f64, y as f64), vec![]))
        })
        .collect::<Vec<_>>();

    let long_hand_length = PX_PER_DIST_UNIT / 3.0;
    let short_hand_length = PX_PER_DIST_UNIT / 5.0;
    let hand_width = PX_PER_DIST_UNIT / 30.0;

    let long_hand_mesh = meshes.add(create_hand_mesh(hand_width, long_hand_length));
    let short_hand_mesh = meshes.add(create_hand_mesh(hand_width, short_hand_length));
    let hand_material = materials.add(Color::srgb(0.9, 0.9, 0.9));

    for trajectory in field {
        let pos = trajectory.first().r;
        let clock_pos = Vec3::new(
            pos.x as f32 * PX_PER_DIST_UNIT,
            pos.y as f32 * PX_PER_DIST_UNIT,
            0.0,
        );

        commands
            .spawn((
                FieldElement { trajectory },
                SpatialBundle {
                    transform: Transform::from_translation(clock_pos),
                    ..default()
                },
            ))
            .with_children(|parent| {
                parent.spawn((
                    ClockLongHand,
                    ColorMesh2dBundle {
                        mesh: long_hand_mesh.clone().into(),
                        material: hand_material.clone(),
                        transform: Transform::from_xyz(0.0, 0.0, 0.1),
                        ..default()
                    },
                ));

                parent.spawn((
                    ClockShortHand,
                    ColorMesh2dBundle {
                        mesh: short_hand_mesh.clone().into(),
                        material: hand_material.clone(),
                        transform: Transform::from_xyz(0.0, 0.0, 0.2),
                        ..default()
                    },
                ));
            });
    }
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
    const MAX_DT_CHUNK: f64 = 0.1;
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

fn update_field_clock_hands(
    player_query: Query<&Player>,
    mut field_query: Query<
        (&FieldElement, &Children, &mut Transform),
        (Without<ClockLongHand>, Without<ClockShortHand>),
    >,
    mut long_hand_query: Query<
        &mut Transform,
        (
            With<ClockLongHand>,
            Without<ClockShortHand>,
            Without<FieldElement>,
        ),
    >,
    mut short_hand_query: Query<
        &mut Transform,
        (
            With<ClockShortHand>,
            Without<ClockLongHand>,
            Without<FieldElement>,
        ),
    >,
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
        let event_on_lightcone = field_element
            .trajectory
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

        // Counter-rotate children to cancel out parent's rotation
        let counter_rotation = clock_transform.rotation.inverse();

        for &child in children.iter() {
            if let Ok(mut transform) = long_hand_query.get_mut(child) {
                transform.rotation = counter_rotation * Quat::from_rotation_z(-long_angle);
            }
            if let Ok(mut transform) = short_hand_query.get_mut(child) {
                transform.rotation = counter_rotation * Quat::from_rotation_z(-short_angle);
            }
        }
    }
}
