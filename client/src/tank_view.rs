//! The grey-box tank and its creatures, in 3D.

use crate::play::{Playing, Start, Step, on_floor};
use crate::screens::Screen;
use bevy::camera::ScalingMode;
use bevy::prelude::*;
use rules::game::PLAYER;
use rules::geometry::Direction;
use rules::round::{CREATURES, Species};
use rules::tank::Opening;
use rules::tuning::{BODY, SIGHT_ACROSS};
use std::f32::consts::{FRAC_PI_2, TAU};

/// How far the camera looks down, in degrees.
const CAMERA_PITCH: f32 = 50.0;
const CAMERA_WIDTH: f32 = 2.0 * SIGHT_ACROSS as f32 / BODY as f32;
/// Half the width of the small gap, as drawn.
const GAP: f32 = 0.35;

/// What a creature looks like.
#[derive(Component, Clone, Copy, Debug)]
pub struct Body {
    /// Its place in the line-up.
    pub creature: usize,
    pub species: Species,
}

/// The see-through sign of a hidden octopus nearby. There is one for each creature that could be
/// hiding, and it does not say which one that is.
#[derive(Component, Clone, Copy, Debug)]
pub struct Shimmer(pub usize);

/// The see-through bubble around the player's own creature while it is hidden.
#[derive(Component)]
pub struct OwnBubble;

/// The ring around the creature that a tapped bite would choose.
#[derive(Component)]
pub struct TargetRing;

/// The ring under the player's own creature.
#[derive(Component)]
pub struct OwnRing;

#[derive(Resource)]
struct Looks {
    shark: Handle<Mesh>,
    fin: Handle<Mesh>,
    head: Handle<Mesh>,
    arm: Handle<Mesh>,
    bubble: Handle<Mesh>,
    ring: Handle<Mesh>,
    shark_skin: Handle<StandardMaterial>,
    octopus_skin: Handle<StandardMaterial>,
    shimmer: Handle<StandardMaterial>,
    target: Handle<StandardMaterial>,
    own: Handle<StandardMaterial>,
}

pub struct TankViewPlugin;

impl Plugin for TankViewPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(ClearColor(Color::srgb(0.05, 0.35, 0.45)))
            .add_systems(Startup, (build_looks, build_tank))
            .add_systems(OnEnter(Screen::Round), build_creatures.after(Start))
            .add_systems(
                Update,
                draw.in_set(Draw)
                    .after(Step)
                    .run_if(in_state(Screen::Round)),
            );
    }
}

/// Moves everything to where it is in this frame.
#[derive(SystemSet, Clone, Debug, PartialEq, Eq, Hash)]
pub struct Draw;

fn build_looks(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let mut glowing = |color: Color| {
        materials.add(StandardMaterial {
            base_color: color,
            unlit: true,
            ..default()
        })
    };
    let (target, own) = (
        glowing(Color::srgb(1.0, 0.25, 0.15)),
        glowing(Color::srgb(0.95, 0.95, 0.95)),
    );
    commands.insert_resource(Looks {
        shark: meshes.add(Capsule3d::new(0.28, 0.44)),
        fin: meshes.add(Cone::new(0.18, 0.4)),
        head: meshes.add(Sphere::new(0.32)),
        arm: meshes.add(Capsule3d::new(0.06, 0.3)),
        bubble: meshes.add(Sphere::new(0.5)),
        ring: meshes.add(Torus::new(0.6, 0.7)),
        shark_skin: materials.add(Color::srgb(0.35, 0.45, 0.6)),
        octopus_skin: materials.add(Color::srgb(0.85, 0.4, 0.35)),
        shimmer: materials.add(StandardMaterial {
            base_color: Color::srgba(0.8, 0.95, 1.0, 0.18),
            alpha_mode: AlphaMode::Blend,
            ..default()
        }),
        target,
        own,
    });
}

fn build_tank(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    playing: Res<Playing>,
) {
    let mut paint = |red: f32, green: f32, blue: f32| {
        materials.add(StandardMaterial {
            base_color: Color::srgb(red, green, blue),
            perceptual_roughness: 0.9,
            ..default()
        })
    };
    let (sand, wood, deck, stone, leaf) = (
        paint(0.75, 0.68, 0.5),
        paint(0.4, 0.27, 0.17),
        paint(0.24, 0.16, 0.11),
        paint(0.45, 0.47, 0.5),
        paint(0.2, 0.55, 0.3),
    );
    let tank = &playing.game.tank;
    let layout = &tank.layout;
    let size = on_floor(layout.size);
    commands.spawn((
        Mesh3d(meshes.add(Plane3d::default().mesh().size(size.x, size.z))),
        MeshMaterial3d(sand),
        Transform::from_translation(size / 2.0),
    ));
    // The wreck is two halves with the small gap between them. A dark deck covers the gap, so
    // nobody can look inside, and shows where it runs.
    let (from, to) = (on_floor(layout.wreck.min), on_floor(layout.wreck.max));
    let middle = on_floor(tank.opening(Opening::First)).z;
    let parts = [
        (from.z, middle - GAP, 0.0, &wood),
        (middle + GAP, to.z, 0.0, &wood),
        (middle - GAP, middle + GAP, 1.1, &deck),
    ];
    for (near, far, bottom, material) in parts {
        let height = 1.6 - bottom;
        commands.spawn((
            Mesh3d(meshes.add(Cuboid::new(to.x - from.x, height, far - near))),
            MeshMaterial3d(material.clone()),
            Transform::from_xyz(
                (from.x + to.x) / 2.0,
                bottom + height / 2.0,
                (near + far) / 2.0,
            ),
        ));
    }
    for rock in &layout.rocks {
        let radius = rock.radius as f32 / BODY as f32;
        let shape = Sphere::new(radius).mesh().ico(3).expect("a small sphere");
        commands.spawn((
            Mesh3d(meshes.add(shape)),
            MeshMaterial3d(stone.clone()),
            Transform::from_translation(on_floor(rock.center)),
        ));
    }
    let blade = meshes.add(Capsule3d::new(0.09, 1.1));
    for plant in &layout.plants {
        let radius = plant.radius as f32 / BODY as f32;
        for index in 0..7 {
            let around = Quat::from_rotation_y(index as f32 * TAU / 7.0) * Vec3::X * radius * 0.7;
            commands.spawn((
                Mesh3d(blade.clone()),
                MeshMaterial3d(leaf.clone()),
                Transform::from_translation(on_floor(plant.center) + around + Vec3::Y * 0.6),
            ));
        }
    }
    commands.spawn((
        DirectionalLight {
            shadow_maps_enabled: true,
            illuminance: 9_000.0,
            ..default()
        },
        Transform::from_xyz(-8.0, 20.0, 6.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));
    commands.spawn((
        Camera3d::default(),
        Msaa::Off,
        Projection::from(OrthographicProjection {
            scaling_mode: ScalingMode::FixedHorizontal {
                viewport_width: CAMERA_WIDTH,
            },
            ..OrthographicProjection::default_3d()
        }),
        camera_at(size / 2.0),
    ));
}

pub fn camera_at(target: Vec3) -> Transform {
    let pitch = CAMERA_PITCH.to_radians();
    let away = Vec3::new(0.0, pitch.sin(), pitch.cos()) * 30.0;
    Transform::from_translation(target + away).looking_at(target, Vec3::Y)
}

fn build_creatures(mut commands: Commands, looks: Res<Looks>, playing: Res<Playing>) {
    let round_only = || (DespawnOnExit(Screen::Round), Visibility::Hidden);
    let bubble = || {
        (
            Mesh3d(looks.bubble.clone()),
            MeshMaterial3d(looks.shimmer.clone()),
        )
    };
    for (index, creature) in playing.game.round.creatures.iter().enumerate() {
        commands
            .spawn((
                Body {
                    creature: index,
                    species: creature.species,
                },
                Transform::default(),
                round_only(),
            ))
            .with_children(|parts| match creature.species {
                Species::Shark => build_shark(parts, &looks),
                Species::Octopus => build_octopus(parts, &looks),
            });
    }
    for index in 0..CREATURES - 1 {
        commands.spawn((Shimmer(index), bubble(), round_only()));
    }
    commands.spawn((OwnBubble, bubble(), round_only()));
    let ring = |material: &Handle<StandardMaterial>| {
        (Mesh3d(looks.ring.clone()), MeshMaterial3d(material.clone()))
    };
    commands.spawn((TargetRing, ring(&looks.target), round_only()));
    commands.spawn((OwnRing, ring(&looks.own), round_only()));
}

fn build_shark(parts: &mut ChildSpawnerCommands, looks: &Looks) {
    parts.spawn((
        Mesh3d(looks.shark.clone()),
        MeshMaterial3d(looks.shark_skin.clone()),
        Transform::from_rotation(Quat::from_rotation_z(FRAC_PI_2)),
    ));
    parts.spawn((
        Mesh3d(looks.fin.clone()),
        MeshMaterial3d(looks.shark_skin.clone()),
        Transform::from_xyz(-0.05, 0.4, 0.0),
    ));
}

fn build_octopus(parts: &mut ChildSpawnerCommands, looks: &Looks) {
    parts.spawn((
        Mesh3d(looks.head.clone()),
        MeshMaterial3d(looks.octopus_skin.clone()),
        Transform::from_xyz(0.0, 0.15, 0.0),
    ));
    for index in 0..8 {
        let turn = Quat::from_rotation_y(index as f32 * TAU / 8.0);
        parts.spawn((
            Mesh3d(looks.arm.clone()),
            MeshMaterial3d(looks.octopus_skin.clone()),
            Transform::from_translation(turn * Vec3::new(0.3, -0.3, 0.0))
                .with_rotation(turn * Quat::from_rotation_z(1.0)),
        ));
    }
}

/// Which one thing an entity shows, so one system can place them all.
type Things<'a> = (
    Option<&'a Body>,
    Option<&'a Shimmer>,
    Has<OwnBubble>,
    Has<TargetRing>,
    Has<OwnRing>,
);

fn draw(
    playing: Res<Playing>,
    mut things: Query<(Things, &mut Transform, &mut Visibility), Without<Camera3d>>,
    mut camera: Single<&mut Transform, With<Camera3d>>,
) {
    let known = &playing.now;
    let own = playing.place(PLAYER);
    for ((body, shimmer, own_bubble, target_ring, own_ring), mut transform, mut visibility) in
        &mut things
    {
        let (place, height) = match (body, shimmer) {
            (Some(body), _) => (playing.place(body.creature), 0.5),
            (_, Some(shimmer)) => (known.shimmers.get(shimmer.0).map(|at| on_floor(*at)), 0.5),
            _ if own_bubble => (own.filter(|_| known.own.hidden), 0.5),
            _ if target_ring => (known.tap_target.and_then(|index| playing.place(index)), 0.1),
            _ if own_ring => (own, 0.05),
            // Part of the tank, or of a body.
            _ => continue,
        };
        visibility.set_if_neq(if place.is_some() {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
        let Some(place) = place else {
            continue;
        };
        transform.translation = place + Vec3::Y * height;
        if let Some(facing) = body.and_then(|body| facing(&playing, body.creature)) {
            let angle = (facing.y as f32).atan2(facing.x as f32);
            transform.rotation = Quat::from_rotation_y(-angle);
        }
    }
    **camera = camera_at(playing.own_place());
}

fn facing(playing: &Playing, creature: usize) -> Option<Direction> {
    if creature == PLAYER {
        return Some(playing.now.own.facing);
    }
    let seen = playing
        .now
        .seen
        .iter()
        .find(|seen| seen.index == creature)?;
    Some(seen.facing)
}
