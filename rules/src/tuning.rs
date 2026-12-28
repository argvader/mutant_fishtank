//! Every number that playtests may change.
//!
//! Distances are whole units: 1 body length is [`BODY`]. Times are whole steps.

/// One body length. Creatures are circles this wide.
pub const BODY: i32 = 1_000;
/// Half a body length.
pub const RADIUS: i32 = BODY / 2;

/// How many times the rules advance each second.
pub const STEPS_PER_SECOND: u32 = 60;

/// Turns tenths of a second into steps.
pub const fn tenths(count: u32) -> u32 {
    count * STEPS_PER_SECOND / 10
}

/// Turns seconds into steps.
pub const fn seconds(count: u32) -> u32 {
    count * STEPS_PER_SECOND
}

pub const ROUND_LENGTH: u32 = seconds(180);

pub const BITE_REACH: i32 = BODY;
pub const BITE_PAUSE: u32 = seconds(1);
pub const RECOVERY: u32 = seconds(5);
pub const RESPAWN_WAIT: u32 = seconds(3);
pub const PROTECTION: u32 = seconds(2);

pub const OCTOPUS_SPEED: i32 = 50;
pub const COVER_REACH: i32 = BODY;
pub const HIDE_WAIT: u32 = seconds(3);
pub const SHIMMER_RANGE: i32 = 3 * BODY;

pub const SHARK_SPEED: i32 = 55;
pub const CHARGE_SPEED: i32 = 200;
pub const CHARGE_STEPS: u32 = 25;
pub const CHARGE_DISTANCE: i32 = CHARGE_SPEED * CHARGE_STEPS as i32;
pub const CHARGE_WAIT: u32 = seconds(8);
pub const STUN: u32 = seconds(1);

/// How far a creature sees to each side, and up and down the screen.
/// The camera shows this area, so bots and players see equally far.
pub const SIGHT_ACROSS: i32 = 8 * BODY;
pub const SIGHT_DEEP: i32 = 5 * BODY;

/// How close an octopus must be to the middle of an opening to be guided in.
pub const GAP_GUIDE: i32 = 700;
/// How far an octopus may drift from the middle of the small gap.
pub const GAP_DRIFT: i32 = 200;

pub const BOT_REACTION: (u32, u32) = (tenths(2), tenths(8));
pub const BOT_HIDE: (u32, u32) = (seconds(6), seconds(15));
/// How long a shark bot guards an opening before it gives up.
pub const BOT_GUARD: u32 = seconds(10);
/// How close a creature must be before a shark bot chases it.
pub const BOT_CHASE_RANGE: i32 = 5 * BODY;
/// How far a bot will go after a Weakened creature.
pub const BOT_FINISH_RANGE: i32 = 4 * BODY;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn times_and_speeds_are_whole_numbers_of_steps_and_units() {
        assert_eq!(STEPS_PER_SECOND % 10, 0, "0.1 seconds is whole steps");
        assert_eq!(tenths(1), 6);
        assert_eq!(ROUND_LENGTH, 10_800);
        assert_eq!(OCTOPUS_SPEED * STEPS_PER_SECOND as i32, 3 * BODY);
        assert_eq!(SHARK_SPEED * STEPS_PER_SECOND as i32, 33 * BODY / 10);
        assert_eq!(CHARGE_SPEED * STEPS_PER_SECOND as i32, 12 * BODY);
        assert_eq!(CHARGE_DISTANCE, 5 * BODY);
    }
}
