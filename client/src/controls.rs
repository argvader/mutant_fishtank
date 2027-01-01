//! Turns two thumbs into an action. The left half of the screen swims. The right side has the
//! bite button and the special button.

use bevy::input::touch::{Touch, Touches};
use bevy::prelude::*;
use rules::geometry::{Direction, FULL};
use rules::round::{Action, Bite};

/// How far the left thumb moves for full speed, in logical pixels.
const STICK_REACH: f32 = 60.0;
/// A smaller movement of the left thumb does nothing.
const STICK_REST: f32 = 8.0;
/// Dragging the bite button farther than this aims the bite.
const AIM_FROM: f32 = 30.0;
pub const BUTTON_RADIUS: f32 = 42.0;

/// Button centers, measured from the bottom right corner of the screen.
pub const BITE_BUTTON: Vec2 = Vec2::new(80.0, 80.0);
pub const SPECIAL_BUTTON: Vec2 = Vec2::new(180.0, 60.0);

/// What the player's thumbs ask for. Presses wait here until the rules' next step.
#[derive(Resource, Default, Debug)]
pub struct Thumbs {
    swim: Direction,
    bite: Option<Bite>,
    special: bool,
    /// Fingers that came down during this round. The one that pressed Start does not count.
    fingers: Vec<u64>,
}

impl Thumbs {
    /// The action for the next step. A press counts once. Swimming goes on until released.
    pub fn take(&mut self) -> Action {
        Action {
            swim: self.swim,
            bite: self.bite.take(),
            special: std::mem::take(&mut self.special),
        }
    }
}

pub fn forget_thumbs(mut thumbs: ResMut<Thumbs>) {
    *thumbs = Thumbs::default();
}

pub fn read_thumbs(window: Single<&Window>, touches: Res<Touches>, mut thumbs: ResMut<Thumbs>) {
    let size = window.size();
    let starts_on = |touch: &Touch, button: Vec2| {
        touch.start_position().distance(size - button) <= BUTTON_RADIUS
    };
    for touch in touches.iter_just_pressed() {
        thumbs.fingers.push(touch.id());
        thumbs.special |= starts_on(touch, SPECIAL_BUTTON);
    }
    thumbs.swim = touches
        .iter()
        .filter(|touch| thumbs.fingers.contains(&touch.id()))
        .find(|touch| touch.start_position().x < size.x / 2.0)
        .map_or(Direction::NONE, |touch| stick(touch.distance()));
    for touch in touches.iter_just_released() {
        if starts_on(touch, BITE_BUTTON) && thumbs.fingers.contains(&touch.id()) {
            thumbs.bite = Some(bite(touch.distance()));
        }
    }
    let ended: Vec<u64> = touches
        .iter_just_released()
        .chain(touches.iter_just_canceled())
        .map(Touch::id)
        .collect();
    thumbs.fingers.retain(|finger| !ended.contains(finger));
}

fn stick(moved: Vec2) -> Direction {
    if moved.length() < STICK_REST {
        return Direction::NONE;
    }
    whole(moved / STICK_REACH).limited()
}

fn bite(dragged: Vec2) -> Bite {
    if dragged.length() < AIM_FROM {
        return Bite::Tap;
    }
    Bite::Aim(whole(dragged.normalize()))
}

/// The rules use whole numbers. Down on the screen is down in the tank.
fn whole(direction: Vec2) -> Direction {
    let scaled = direction * FULL as f32;
    Direction {
        x: scaled.x.round() as i32,
        y: scaled.y.round() as i32,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_stick_has_a_rest_area_and_a_limit() {
        assert_eq!(stick(Vec2::new(7.0, 0.0)), Direction::NONE);
        assert_eq!(stick(Vec2::new(30.0, 0.0)), Direction { x: 500, y: 0 });
        assert_eq!(stick(Vec2::new(0.0, 200.0)), Direction::DOWN);
    }

    #[test]
    fn a_short_drag_is_still_a_tap() {
        assert_eq!(bite(Vec2::new(29.0, 0.0)), Bite::Tap);
        assert_eq!(bite(Vec2::new(-31.0, 0.0)), Bite::Aim(Direction::LEFT));
    }
}
