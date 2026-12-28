//! Measures how well the phone keeps up: frame times, CPU work and GPU work.

use bevy::diagnostic::DiagnosticsStore;
use bevy::prelude::*;
use bevy::render::diagnostic::RenderDiagnosticsPlugin;
use bevy::window::AppLifecycle;
use std::time::Duration;

/// Frames before this are not counted, while the app starts or returns from the background.
const SETTLING: Duration = Duration::from_secs(3);

pub const SLOW_FRAME_MS: f32 = 20.0;
const MOST_WORK_MS: f32 = 8.0;
const LEAST_SHARE_ON_TIME: f32 = 0.99;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FrameSummary {
    pub frames: usize,
    pub average_fps: f32,
    /// The share of frames that took less than 20 ms, from 0 to 1.
    pub on_time: f32,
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

/// Adds up GPU times by path, without counting work twice that is part of a larger measurement.
pub fn total_gpu(times: &[(String, f64)]) -> f64 {
    let is_part_of_another = |path: &str| {
        times
            .iter()
            .any(|(other, _)| path.len() > other.len() && path.starts_with(&format!("{other}/")))
    };
    times
        .iter()
        .filter(|(path, _)| !is_part_of_another(path))
        .map(|(_, time)| time)
        .sum()
}

/// CPU time this app has used on all threads, in milliseconds.
fn cpu_time_used() -> Option<f64> {
    const MS_PER_TICK: f64 = 10.0;
    let stat = std::fs::read_to_string("/proc/self/stat").ok()?;
    // The app's name comes first, in brackets, and may contain spaces.
    let mut fields = stat.rsplit_once(')')?.1.split_whitespace().skip(11);
    let user: f64 = fields.next()?.parse().ok()?;
    let system: f64 = fields.next()?.parse().ok()?;
    Some((user + system) * MS_PER_TICK)
}

#[derive(Resource, Default)]
pub struct Measurements {
    frame_times: Vec<f32>,
    gpu_total: f64,
    gpu_frames: u32,
    cpu_total: f64,
    cpu_last: Option<f64>,
    settled_after: Option<Duration>,
}

impl Measurements {
    pub fn frames(&self) -> Option<FrameSummary> {
        summarize(&self.frame_times)
    }

    /// Average CPU work per frame, on all threads together.
    pub fn cpu_ms(&self) -> Option<f32> {
        let frames = self.frame_times.len();
        (frames > 0 && self.cpu_last.is_some()).then_some((self.cpu_total / frames as f64) as f32)
    }

    pub fn gpu_ms(&self) -> Option<f32> {
        (self.gpu_frames > 0).then(|| (self.gpu_total / f64::from(self.gpu_frames)) as f32)
    }

    pub fn passes(&self) -> bool {
        let within = |time: Option<f32>| time.is_some_and(|time| time <= MOST_WORK_MS);
        let smooth = self.frames().is_some_and(|frames| {
            frames.average_fps.round() >= 60.0 && frames.on_time >= LEAST_SHARE_ON_TIME
        });
        smooth && within(self.cpu_ms()) && within(self.gpu_ms())
    }

    pub fn report(&self) -> String {
        let show = |time: Option<f32>| {
            time.map_or("not available".to_string(), |time| format!("{time:.2} ms"))
        };
        let Some(frames) = self.frames() else {
            return "Settling".to_string();
        };
        format!(
            "{:.1} fps | {:.2}% under 20 ms | CPU {} | GPU {} | {} frames",
            frames.average_fps,
            frames.on_time * 100.0,
            show(self.cpu_ms()),
            show(self.gpu_ms()),
            frames.frames,
        )
    }
}

pub struct MeasurePlugin;

impl Plugin for MeasurePlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(RenderDiagnosticsPlugin)
            .init_resource::<Measurements>()
            .add_systems(PostUpdate, measure);
    }
}

fn measure(
    time: Res<Time<Real>>,
    diagnostics: Res<DiagnosticsStore>,
    mut lifecycle: MessageReader<AppLifecycle>,
    mut measured: ResMut<Measurements>,
) {
    let cpu_now = cpu_time_used();
    let cpu_before = std::mem::replace(&mut measured.cpu_last, cpu_now);
    if lifecycle.read().count() > 0 {
        measured.settled_after = None;
    }
    let settled_after = *measured
        .settled_after
        .get_or_insert(time.elapsed() + SETTLING);
    if time.elapsed() < settled_after {
        return;
    }
    measured.frame_times.push(time.delta_secs() * 1_000.0);
    if let (Some(before), Some(now)) = (cpu_before, cpu_now) {
        measured.cpu_total += now - before;
    }
    let gpu_times: Vec<(String, f64)> = diagnostics
        .iter()
        .filter_map(|diagnostic| {
            let path = diagnostic.path().as_str().strip_suffix("/elapsed_gpu")?;
            Some((path.to_string(), diagnostic.value()?))
        })
        .collect();
    if !gpu_times.is_empty() {
        measured.gpu_total += total_gpu(&gpu_times);
        measured.gpu_frames += 1;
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
    }

    #[test]
    fn nested_gpu_work_is_counted_once() {
        let times = [
            ("render/shadows".to_string(), 2.0),
            ("render/shadows/one".to_string(), 1.5),
            ("render/shadows_other".to_string(), 1.0),
            ("render/opaque".to_string(), 3.0),
        ];
        assert_eq!(total_gpu(&times), 6.0);
    }

    #[test]
    fn the_test_fails_without_a_gpu_measurement() {
        let mut measured = Measurements {
            frame_times: vec![16.6; 100],
            cpu_total: 500.0,
            cpu_last: Some(1.0),
            gpu_total: 500.0,
            gpu_frames: 100,
            settled_after: None,
        };
        assert!(measured.passes());
        measured.gpu_frames = 0;
        assert!(!measured.passes());
    }
}
