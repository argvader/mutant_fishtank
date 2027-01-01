//! Ways to start the app that show whether a phone keeps up.

use crate::measure::{MeasurePlugin, Measurements};
use crate::play::Autopilot;
use crate::screens::{Picked, Screen};
use bevy::prelude::*;
use rules::bots::Bot;
use rules::round::Species;
use std::time::Duration;

/// Three rounds.
const LENGTH: Duration = Duration::from_secs(9 * 60);
/// How long the game's other screens stay open when it plays by itself.
const LOOK_AT_SCREEN: Duration = Duration::from_secs(2);

#[derive(Component)]
struct ReportText;

/// Measures frame times and shows them on screen.
pub struct ReportPlugin;

impl Plugin for ReportPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(MeasurePlugin)
            .add_systems(Startup, show_report)
            .add_systems(Update, update_report);
    }
}

/// Only a colored screen.
pub fn empty(app: &mut App) {
    app.insert_resource(ClearColor(Color::srgb(0.05, 0.35, 0.45)))
        .add_systems(Startup, |mut commands: Commands| {
            commands.spawn((Camera3d::default(), Msaa::Off));
        });
}

/// A lot of CPU and GPU work, to prove that both can be measured.
pub fn load(app: &mut App) {
    app.add_systems(Startup, load_gpu)
        .add_systems(Update, load_cpu);
}

/// The game plays round after round by itself, until someone touches the screen.
pub fn play_alone(app: &mut App) {
    app.insert_resource(Autopilot(Bot::new(1)))
        .insert_resource(Picked(Some(Species::Shark)))
        .add_systems(Update, move_on.run_if(not(in_state(Screen::Round))));
}

fn move_on(
    time: Res<Time<Real>>,
    screen: Res<State<Screen>>,
    mut next: ResMut<NextState<Screen>>,
    mut shown_for: Local<Duration>,
) {
    *shown_for += time.delta();
    if *shown_for < LOOK_AT_SCREEN {
        return;
    }
    *shown_for = Duration::ZERO;
    next.set(match screen.get() {
        Screen::Choice => Screen::Round,
        _ => Screen::Choice,
    });
}

/// Large see-through layers, which every pixel has to draw.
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
        TextFont::from_font_size(12.0),
        GlobalZIndex(1),
        Node {
            position_type: PositionType::Absolute,
            left: px(48),
            bottom: px(6),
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
    text.0 = format!("Finished: {result}  {report}");
}
