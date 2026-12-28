//! Measures whether frames arrive on time. `sample-phone.sh` measures the phone's chips, because
//! Bevy's own GPU times are wrong on the Adreno 830.

use bevy::prelude::*;
use bevy::window::AppLifecycle;
use std::time::Duration;

/// Frames before this are not counted, while the app starts or returns from the background.
const SETTLING: Duration = Duration::from_secs(5);

pub const SLOW_FRAME_MS: f32 = 20.0;
const LEAST_SHARE_ON_TIME: f32 = 0.99;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FrameSummary {
    pub frames: usize,
    pub average_fps: f32,
    /// The share of frames that took less than 20 ms, from 0 to 1.
    pub on_time: f32,
}

impl FrameSummary {
    pub fn is_smooth(&self) -> bool {
        self.average_fps.round() >= 60.0 && self.on_time >= LEAST_SHARE_ON_TIME
    }
}

/// Sums up frame times in milliseconds, or nothing if there were no frames.
pub fn summarize(frame_times: &[f32]) -> Option<FrameSummary> {
    if frame_times.is_empty() {
        return None;
    }
    let frames = frame_times.len();
    let total: f64 = frame_times.iter().map(|time| f64::from(*time)).sum();
    let on_time = frame_times
        .iter()
        .filter(|time| **time < SLOW_FRAME_MS)
        .count();
    Some(FrameSummary {
        frames,
        average_fps: (frames as f64 * 1_000.0 / total) as f32,
        on_time: on_time as f32 / frames as f32,
    })
}

#[derive(Resource, Default)]
pub struct Measurements {
    frame_times: Vec<f32>,
    settled_after: Option<Duration>,
}

impl Measurements {
    pub fn frames(&self) -> Option<FrameSummary> {
        summarize(&self.frame_times)
    }

    pub fn report(&self) -> String {
        let Some(frames) = self.frames() else {
            return "Settling".to_string();
        };
        format!(
            "{:.1} fps | {:.2}% under 20 ms | {} frames",
            frames.average_fps,
            frames.on_time * 100.0,
            frames.frames,
        )
    }
}

pub struct MeasurePlugin;

impl Plugin for MeasurePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Measurements>()
            .add_systems(PostUpdate, measure);
    }
}

fn measure(
    time: Res<Time<Real>>,
    mut lifecycle: MessageReader<AppLifecycle>,
    mut measured: ResMut<Measurements>,
) {
    if lifecycle.read().count() > 0 {
        measured.settled_after = None;
    }
    let settled_after = *measured
        .settled_after
        .get_or_insert(time.elapsed() + SETTLING);
    if time.elapsed() >= settled_after {
        measured.frame_times.push(time.delta_secs() * 1_000.0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_frames_give_no_summary() {
        assert_eq!(summarize(&[]), None);
    }

    #[test]
    fn a_frame_of_exactly_20_ms_is_slow() {
        let summary = summarize(&[10.0, 19.9, 20.0, 50.1]).unwrap();
        assert_eq!(summary.frames, 4);
        assert_eq!(summary.on_time, 0.5);
        assert!((summary.average_fps - 40.0).abs() < 0.001);
        assert!(!summary.is_smooth());
    }
}
