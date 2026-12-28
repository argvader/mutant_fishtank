//! Turns two thumbs into an action. The left half of the screen swims. The right side has the
//! bite button and the special button.

use bevy::input::touch::Touches;
use bevy::prelude::*;
use rules::geometry::Direction;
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

pub fn read_thumbs(window: Single<&Window>, touches: Res<Touches>, mut thumbs: ResMut<Thumbs>) {
    let size = window.size();
    let starts_on = |start: Vec2, button: Vec2| start.distance(size - button) <= BUTTON_RADIUS;
    thumbs.swim = touches
        .iter()
        .find(|touch| touch.start_position().x < size.x / 2.0)
        .map_or(Direction::NONE, |touch| stick(touch.distance()));
    for touch in touches.iter_just_pressed() {
        thumbs.special |= starts_on(touch.start_position(), SPECIAL_BUTTON);
    }
    for touch in touches.iter_just_released() {
        if starts_on(touch.start_position(), BITE_BUTTON) {
            thumbs.bite = Some(bite(touch.distance()));
        }
    }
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
    let scaled = direction * rules::geometry::FULL as f32;
    Direction {
        x: scaled.x.round() as i32,
        y: scaled.y.round() as i32,
    }
}
