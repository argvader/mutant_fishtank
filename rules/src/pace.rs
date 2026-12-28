//! Turns the uneven time between drawn frames into whole steps of the rules.

use crate::tuning::STEPS_PER_SECOND;

/// The most steps after one frame. After a longer stall the round continues from where it was,
/// instead of rushing ahead.
pub const MOST_STEPS: u64 = 12;

const MICROSECONDS: u64 = 1_000_000;

/// Time that has passed but has not yet become a step.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Pace {
    /// In microseconds times steps per second, so that nothing is rounded away.
    owed: u64,
}

impl Pace {
    /// How many steps to run after a frame that took this long.
    pub fn steps(&mut self, frame_microseconds: u64) -> u64 {
        self.owed += frame_microseconds * u64::from(STEPS_PER_SECOND);
        let due = self.owed / MICROSECONDS;
        self.owed %= MICROSECONDS;
        due.min(MOST_STEPS)
    }

    /// How far the time is between the last step and the next one, from 0 to 1.
    pub fn between_steps(&self) -> f32 {
        self.owed as f32 / MICROSECONDS as f32
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_time_is_lost_between_frames() {
        let mut pace = Pace::default();
        let steps: u64 = (0..90).map(|_| pace.steps(11_111)).sum();
        // 90 frames of 11.111 ms are 0.99999 seconds.
        assert_eq!(steps, 59);
        assert_eq!(pace.steps(10), 1);
    }

    #[test]
    fn a_long_stall_does_not_rush_the_round() {
        let mut pace = Pace::default();
        assert_eq!(pace.steps(30 * MICROSECONDS), MOST_STEPS);
        assert_eq!(pace.steps(0), 0);
    }
}
