//! The phone client. It turns touches into actions and draws what the rules report.

pub mod controls;
pub mod measure;
pub mod phone_test;

use bevy::app::TaskPoolThreadAssignmentPolicy;
use bevy::prelude::*;
use bevy::render::RenderPlugin;
use bevy::render::pipelined_rendering::PipelinedRenderingPlugin;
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

/// `MainActivity` turns start options into these environment variables:
/// `FISHTANK_MODE` (`empty`, `load` or `scene`), `FISHTANK_THREADS` (`one`) and
/// `FISHTANK_GRAPHICS` (`simple`).
pub fn app() -> App {
    let mode = match option("FISHTANK_MODE").as_str() {
        "empty" => Mode::Empty,
        "load" => Mode::Load,
        _ => Mode::Scene,
    };
    let mut app = App::new();
    app.add_plugins((plugins(), PhoneTestPlugin(mode)));
    app
}

fn option(name: &str) -> String {
    std::env::var(name).unwrap_or_default()
}

fn plugins() -> bevy::app::PluginGroupBuilder {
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
    let plugins = DefaultPlugins.set(WindowPlugin {
        primary_window: Some(window),
        ..default()
    });
    let plugins = if option("FISHTANK_GRAPHICS") == "simple" {
        plugins.set(simple_graphics())
    } else {
        plugins
    };
    if option("FISHTANK_THREADS") != "one" {
        return plugins;
    }
    let one = TaskPoolThreadAssignmentPolicy {
        min_threads: 1,
        max_threads: 1,
        percent: 1.0,
        on_thread_spawn: None,
        on_thread_destroy: None,
    };
    plugins
        .disable::<PipelinedRenderingPlugin>()
        .set(TaskPoolPlugin {
            task_pool_options: TaskPoolOptions {
                min_total_threads: 1,
                max_total_threads: 1,
                io: one.clone(),
                async_compute: one.clone(),
                compute: one,
            },
        })
}

/// The simpler limits suggested in https://github.com/bevyengine/bevy/issues/26282
fn simple_graphics() -> RenderPlugin {
    RenderPlugin {
        render_creation: RenderCreation::Automatic(Box::new(WgpuSettings {
            priority: WgpuSettingsPriority::WebGL2,
            // Without these the GPU cannot be measured.
            features: WgpuFeatures::TIMESTAMP_QUERY
                | WgpuFeatures::TIMESTAMP_QUERY_INSIDE_ENCODERS
                | WgpuFeatures::TIMESTAMP_QUERY_INSIDE_PASSES,
            limits: WgpuLimits::downlevel_webgl2_defaults().using_resolution(WgpuLimits::default()),
            ..default()
        })),
        ..default()
    }
}
