//! The scene that decides whether Bevy is good enough on a phone. It is not the game: it shows
//! everything, including what a player must not see.

use crate::controls::{BITE_BUTTON, BUTTON_RADIUS, SPECIAL_BUTTON, Thumbs, read_thumbs};
use crate::measure::{MeasurePlugin, Measurements};
use bevy::camera::ScalingMode;
use bevy::prelude::*;
use rules::bots::Bot;
use rules::game::{Game, PLAYER};
use rules::geometry::Point;
use rules::pace::Pace;
use rules::round::{Action, Round, Species};
use rules::tank::{Layout, Opening};
use rules::tuning::BODY;
use std::f32::consts::{FRAC_PI_2, TAU};
use std::time::Duration;

/// Three rounds.
const LENGTH: Duration = Duration::from_secs(9 * 60);
const CAMERA_PITCH: f32 = 50.0;
const CAMERA_WIDTH: f32 = 16.0;

/// What to show, chosen when the app starts.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    /// A colored screen.
    Empty,
    /// The empty app with a lot of extra CPU and GPU work, to prove both can be measured.
    Load,
    Scene,
}

pub struct PhoneTestPlugin(pub Mode);

#[derive(Resource)]
struct Running {
    game: Game,
    before: Round,
    pace: Pace,
    /// Swims for the player while nobody touches the screen, so the camera follows the fights.
    autopilot: Bot,
}

#[derive(Component)]
struct Body(usize);

#[derive(Component)]
struct ReportText;

impl Plugin for PhoneTestPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(MeasurePlugin)
            .insert_resource(ClearColor(Color::srgb(0.05, 0.35, 0.45)))
            .add_systems(Startup, show_report)
            .add_systems(Update, update_report);
        match self.0 {
            Mode::Empty => {
                app.add_systems(Startup, |mut commands: Commands| {
                    commands.spawn((Camera3d::default(), Msaa::Off));
                });
            }
            Mode::Load => {
                app.add_systems(Startup, load_gpu)
                    .add_systems(Update, load_cpu);
            }
            Mode::Scene => {
                app.insert_resource(start_round(1))
                    .init_resource::<Thumbs>()
                    .add_systems(Startup, (build_tank, build_creatures, build_buttons))
                    .add_systems(Update, (read_thumbs, step, draw).chain());
            }
        }
    }
}

fn start_round(seed: u64) -> Running {
    let game = Game::start(Species::Shark, seed);
    Running {
        before: game.round,
        game,
        pace: Pace::default(),
        autopilot: Bot::new(seed),
    }
}

fn step(time: Res<Time<Real>>, mut running: ResMut<Running>, mut thumbs: ResMut<Thumbs>) {
    let running = &mut *running;
    for _ in 0..running.pace.steps(time.delta().as_micros() as u64) {
        running.before = running.game.round;
        let action = match thumbs.take() {
            nothing if nothing == Action::default() => {
                let known = running.game.knowledge(PLAYER);
                running.autopilot.decide(&known, &running.game.tank)
            }
            action => action,
        };
        running.game.advance(action);
    }
    if running.game.round.is_over() {
        *running = start_round(running.game.round.step.into());
    }
}

/// A place on the tank floor, in body lengths.
fn place(at: Point) -> Vec3 {
    let scale = 1.0 / BODY as f32;
    Vec3::new(at.x as f32 * scale, 0.0, at.y as f32 * scale)
}

fn draw(
    running: Res<Running>,
    mut bodies: Query<(&Body, &mut Transform, &mut Visibility), Without<Camera3d>>,
    mut camera: Single<&mut Transform, With<Camera3d>>,
) {
    let between = running.pace.between_steps();
    let position = |index: usize| {
        let before = place(running.before.creatures[index].position);
        let after = place(running.game.round.creatures[index].position);
        // A creature that returns appears at once. It does not slide across the tank.
        if before.distance(after) > 1.0 {
            return after;
        }
        before.lerp(after, between)
    };
    for (body, mut transform, mut visibility) in &mut bodies {
        let creature = &running.game.round.creatures[body.0];
        transform.translation = position(body.0) + Vec3::Y * 0.5;
        transform.rotation =
            Quat::from_rotation_y(-(creature.facing.y as f32).atan2(creature.facing.x as f32));
        visibility.set_if_neq(if creature.in_play() {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
    }
    **camera = camera_at(position(PLAYER));
}

fn camera_at(target: Vec3) -> Transform {
    let pitch = CAMERA_PITCH.to_radians();
    let away = Vec3::new(0.0, pitch.sin(), pitch.cos()) * 30.0;
    Transform::from_translation(target + away).looking_at(target, Vec3::Y)
}

fn build_tank(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    running: Res<Running>,
) {
    let mut paint = |red: f32, green: f32, blue: f32| {
        materials.add(StandardMaterial {
            base_color: Color::srgb(red, green, blue),
            perceptual_roughness: 0.9,
            ..default()
        })
    };
    let (sand, wood, stone, leaf) = (
        paint(0.75, 0.68, 0.5),
        paint(0.4, 0.27, 0.17),
        paint(0.45, 0.47, 0.5),
        paint(0.2, 0.55, 0.3),
    );
    let tank = &running.game.tank;
    let layout: &Layout = &tank.layout;
    let size = place(layout.size);
    commands.spawn((
        Mesh3d(meshes.add(Plane3d::default().mesh().size(size.x, size.z))),
        MeshMaterial3d(sand),
        Transform::from_translation(size / 2.0),
    ));
    // The wreck is two halves, with the small gap between them.
    let (from, to) = (place(layout.wreck.min), place(layout.wreck.max));
    let middle = place(tank.opening(Opening::First)).z;
    for (near, far) in [(from.z, middle - 0.25), (middle + 0.25, to.z)] {
        commands.spawn((
            Mesh3d(meshes.add(Cuboid::new(to.x - from.x, 1.6, far - near))),
            MeshMaterial3d(wood.clone()),
            Transform::from_xyz((from.x + to.x) / 2.0, 0.8, (near + far) / 2.0),
        ));
    }
    for rock in &layout.rocks {
        let radius = rock.radius as f32 / BODY as f32;
        commands.spawn((
            Mesh3d(meshes.add(Sphere::new(radius).mesh().ico(3).expect("a small sphere"))),
            MeshMaterial3d(stone.clone()),
            Transform::from_translation(place(rock.center)),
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
                Transform::from_translation(place(plant.center) + around + Vec3::Y * 0.6),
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

fn build_creatures(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    running: Res<Running>,
) {
    let shark_skin = materials.add(Color::srgb(0.35, 0.45, 0.6));
    let octopus_skin = materials.add(Color::srgb(0.85, 0.4, 0.35));
    let shimmer = materials.add(StandardMaterial {
        base_color: Color::srgba(0.8, 0.95, 1.0, 0.3),
        alpha_mode: AlphaMode::Blend,
        ..default()
    });
    let shark = meshes.add(Capsule3d::new(0.28, 0.44));
    let fin = meshes.add(Cone::new(0.18, 0.4));
    let head = meshes.add(Sphere::new(0.32));
    let arm = meshes.add(Capsule3d::new(0.06, 0.3));
    let bubble = meshes.add(Sphere::new(0.5));
    for (index, creature) in running.game.round.creatures.iter().enumerate() {
        let mut body = commands.spawn((Body(index), Transform::default(), Visibility::default()));
        body.with_children(|parts| {
            // Every creature has a see-through part, which is more than the game will show.
            parts.spawn((Mesh3d(bubble.clone()), MeshMaterial3d(shimmer.clone())));
            match creature.species {
                Species::Shark => {
                    parts.spawn((
                        Mesh3d(shark.clone()),
                        MeshMaterial3d(shark_skin.clone()),
                        Transform::from_rotation(Quat::from_rotation_z(FRAC_PI_2)),
                    ));
                    parts.spawn((
                        Mesh3d(fin.clone()),
                        MeshMaterial3d(shark_skin.clone()),
                        Transform::from_xyz(-0.05, 0.4, 0.0),
                    ));
                }
                Species::Octopus => {
                    parts.spawn((
                        Mesh3d(head.clone()),
                        MeshMaterial3d(octopus_skin.clone()),
                        Transform::from_xyz(0.0, 0.15, 0.0),
                    ));
                    for index in 0..8 {
                        let turn = Quat::from_rotation_y(index as f32 * TAU / 8.0);
                        parts.spawn((
                            Mesh3d(arm.clone()),
                            MeshMaterial3d(octopus_skin.clone()),
                            Transform::from_translation(turn * Vec3::new(0.3, -0.3, 0.0))
                                .with_rotation(turn * Quat::from_rotation_z(1.0)),
                        ));
                    }
                }
            }
        });
    }
}

fn build_buttons(mut commands: Commands) {
    for (label, center) in [("Bite", BITE_BUTTON), ("Charge", SPECIAL_BUTTON)] {
        commands.spawn((
            Node {
                position_type: PositionType::Absolute,
                right: px(center.x - BUTTON_RADIUS),
                bottom: px(center.y - BUTTON_RADIUS),
                width: px(BUTTON_RADIUS * 2.0),
                height: px(BUTTON_RADIUS * 2.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                border_radius: BorderRadius::MAX,
                ..default()
            },
            BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.45)),
            children![(Text::new(label), TextFont::from_font_size(16.0))],
        ));
    }
}

/// Hundreds of large see-through layers, which every pixel has to draw.
fn load_gpu(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let layer = meshes.add(Rectangle::new(20.0, 20.0));
    let glass = materials.add(StandardMaterial {
        base_color: Color::srgba(1.0, 1.0, 1.0, 0.01),
        alpha_mode: AlphaMode::Blend,
        ..default()
    });
    for index in 0..60 {
        commands.spawn((
            Mesh3d(layer.clone()),
            MeshMaterial3d(glass.clone()),
            Transform::from_xyz(0.0, 0.0, index as f32 * -0.01),
        ));
    }
    commands.spawn((
        Camera3d::default(),
        Msaa::Off,
        Transform::from_xyz(0.0, 0.0, 5.0),
    ));
}

/// About 5 ms of pointless work in every frame.
fn load_cpu() {
    let start = std::time::Instant::now();
    while start.elapsed() < Duration::from_millis(5) {
        std::hint::spin_loop();
    }
}

fn show_report(mut commands: Commands) {
    commands.spawn((
        ReportText,
        Text::default(),
        TextFont::from_font_size(14.0),
        Node {
            position_type: PositionType::Absolute,
            left: px(48),
            top: px(12),
            ..default()
        },
    ));
}

/// Shows the results once a second. At the end they stay on screen, and are logged once.
fn update_report(
    time: Res<Time<Real>>,
    measured: Res<Measurements>,
    mut text: Single<&mut Text, With<ReportText>>,
    mut shown_at: Local<u64>,
    mut finished: Local<bool>,
) {
    let second = time.elapsed().as_secs();
    if *finished || *shown_at == second {
        return;
    }
    *shown_at = second;
    let report = measured.report();
    if second.is_multiple_of(10) {
        info!("phone test at {second} s: {report}");
    }
    if time.elapsed() < LENGTH {
        text.0 = format!("{}:{:02}  {report}", second / 60, second % 60);
        return;
    }
    *finished = true;
    let smooth = measured.frames().is_some_and(|frames| frames.is_smooth());
    let result = if smooth { "SMOOTH" } else { "NOT SMOOTH" };
    info!("phone test finished: {result}: {report}");
    text.0 = format!("Finished: {result}\n{report}");
}
