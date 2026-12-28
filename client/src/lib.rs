//! The phone client. It turns touches into actions and draws what the rules report.

pub mod controls;
pub mod measure;
pub mod phone_test;

use bevy::prelude::*;
use bevy::render::RenderPlugin;
use bevy::render::settings::{
    RenderCreation, WgpuFeatures, WgpuLimits, WgpuSettings, WgpuSettingsPriority,
};
use bevy::window::WindowMode;
use phone_test::{Mode, PhoneTestPlugin};

/// Starts the app. `bevy_main` adds the entry point Android needs.
#[bevy_main]
pub fn main() {
    app().run();
}

/// `MainActivity` turns start options into environment variables: `FISHTANK_MODE` (`empty`,
/// `load` or `scene`) and `FISHTANK_GRAPHICS` (`stock` or `simple`).
pub fn app() -> App {
    let mode = match option("FISHTANK_MODE").as_str() {
        "empty" => Mode::Empty,
        "load" => Mode::Load,
        _ => Mode::Scene,
    };
    let graphics = match option("FISHTANK_GRAPHICS").as_str() {
        "stock" => WgpuSettings::default(),
        "simple" => simple_graphics(),
        _ => safe_graphics(),
    };
    let window = Window {
        title: "Mutant Fishtank".to_string(),
        mode: if cfg!(target_os = "android") {
            WindowMode::BorderlessFullscreen(MonitorSelection::Primary)
        } else {
            WindowMode::Windowed
        },
        resolution: (900, 415).into(),
        ..default()
    };
    let plugins = DefaultPlugins
        .set(WindowPlugin {
            primary_window: Some(window),
            ..default()
        })
        .set(RenderPlugin {
            render_creation: RenderCreation::Automatic(Box::new(graphics)),
            ..default()
        });
    let mut app = App::new();
    app.add_plugins((plugins, PhoneTestPlugin(mode)));
    app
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
