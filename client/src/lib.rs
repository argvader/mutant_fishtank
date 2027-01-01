//! The phone client. It turns touches into actions and draws what the player's creature knows.

pub mod controls;
pub mod measure;
pub mod overlay;
pub mod phone_test;
pub mod play;
pub mod screens;
pub mod tank_view;

pub use bevy;

use bevy::log::LogPlugin;
use bevy::prelude::*;
use bevy::render::RenderPlugin;
use bevy::render::settings::{
    RenderCreation, WgpuFeatures, WgpuLimits, WgpuSettings, WgpuSettingsPriority,
};
use bevy::window::WindowMode;
use bevy::winit::WinitPlugin;

/// Starts the app. `bevy_main` adds the entry point Android needs.
///
/// `MainActivity` turns start options into environment variables: `FISHTANK_MODE` (`empty`,
/// `load` or `alone`, see [`phone_test`]) and `FISHTANK_GRAPHICS` (`stock` or `simple`).
#[bevy_main]
pub fn main() {
    let graphics = match option("FISHTANK_GRAPHICS").as_str() {
        "stock" => WgpuSettings::default(),
        "simple" => simple_graphics(),
        _ => safe_graphics(),
    };
    let mut app = App::new();
    app.add_plugins(engine(graphics));
    let mode = option("FISHTANK_MODE");
    match mode.as_str() {
        "empty" => phone_test::empty(&mut app),
        "load" => phone_test::load(&mut app),
        _ => add_game(&mut app),
    }
    if mode == "alone" {
        phone_test::play_alone(&mut app);
    }
    if !mode.is_empty() {
        app.add_plugins(phone_test::ReportPlugin);
    }
    app.run();
}

/// The whole game without a window or a graphics chip, so tests can run it.
pub fn app_without_screen() -> App {
    let nothing = WgpuSettings {
        backends: None,
        ..default()
    };
    let mut app = App::new();
    app.add_plugins(
        engine(nothing)
            .disable::<WinitPlugin>()
            .disable::<LogPlugin>(),
    );
    add_game(&mut app);
    app
}

fn add_game(app: &mut App) {
    app.add_plugins((
        screens::ScreensPlugin,
        play::PlayPlugin,
        tank_view::TankViewPlugin,
        overlay::OverlayPlugin,
    ));
}

fn engine(graphics: WgpuSettings) -> bevy::app::PluginGroupBuilder {
    let window = Window {
        title: "Mutant Fishtank".to_string(),
        mode: if cfg!(target_os = "android") {
            WindowMode::BorderlessFullscreen(MonitorSelection::Primary)
        } else {
            WindowMode::Windowed
        },
        // The Galaxy S25's screen, in logical pixels.
        resolution: (780, 360).into(),
        ..default()
    };
    DefaultPlugins
        .set(WindowPlugin {
            primary_window: Some(window),
            ..default()
        })
        .set(RenderPlugin {
            render_creation: RenderCreation::Automatic(Box::new(graphics)),
            ..default()
        })
}

fn option(name: &str) -> String {
    std::env::var(name).unwrap_or_default()
}

/// Turns off indirect drawing. On the Adreno 830 it hides see-through objects and can hang the
/// GPU: https://github.com/bevyengine/bevy/pull/26405 and
/// https://github.com/bevyengine/bevy/issues/26691
fn safe_graphics() -> WgpuSettings {
    WgpuSettings {
        disabled_features: Some(WgpuFeatures::INDIRECT_FIRST_INSTANCE),
        ..default()
    }
}

/// The simpler limits suggested in https://github.com/bevyengine/bevy/issues/26282
fn simple_graphics() -> WgpuSettings {
    WgpuSettings {
        priority: WgpuSettingsPriority::WebGL2,
        limits: WgpuLimits::downlevel_webgl2_defaults().using_resolution(WgpuLimits::default()),
        ..default()
    }
}
