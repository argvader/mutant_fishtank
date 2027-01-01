//! Runs a round: thumbs in, steps of the rules, and what the player's creature knows out.

use crate::controls::{Thumbs, forget_thumbs, read_thumbs};
use crate::screens::{Picked, Screen};
use bevy::prelude::*;
use bevy::window::AppLifecycle;
use rules::bots::Bot;
use rules::game::{Game, PLAYER};
use rules::geometry::Point;
use rules::knowledge::Knowledge;
use rules::pace::Pace;
use rules::round::{Action, Species};
use rules::tuning::BODY;
use std::time::SystemTime;

/// The round being played, or the one that has just ended.
#[derive(Resource)]
pub struct Playing {
    pub game: Game,
    pace: Pace,
    /// What the player's creature knew after the last two steps. Everything on screen comes from
    /// these, so the screen cannot show what the player must not see.
    before: Knowledge,
    pub now: Knowledge,
}

/// Plays for the player while nobody touches the screen. Only the phone test uses it.
#[derive(Resource)]
pub struct Autopilot(pub Bot);

impl Playing {
    pub fn new(species: Species, seed: u64) -> Playing {
        let game = Game::start(species, seed);
        let now = game.knowledge(PLAYER);
        Playing {
            game,
            pace: Pace::default(),
            before: now.clone(),
            now,
        }
    }

    pub fn advance(&mut self, action: Action) {
        self.game.advance(action);
        let next = self.game.knowledge(PLAYER);
        self.before = std::mem::replace(&mut self.now, next);
    }

    /// Where to draw the player's own creature.
    pub fn own_place(&self) -> Vec3 {
        self.between(Some(self.before.own.position), self.now.own.position)
    }

    /// Where to draw a creature, if the player can see it.
    pub fn place(&self, creature: usize) -> Option<Vec3> {
        if creature == PLAYER {
            return self.now.own.in_play().then(|| self.own_place());
        }
        let find = |known: &Knowledge| {
            let seen = known.seen.iter().find(|seen| seen.index == creature)?;
            Some(seen.position)
        };
        Some(self.between(find(&self.before), find(&self.now)?))
    }

    /// Between the last two steps, so movement looks smooth at any frame rate. A creature that has
    /// just appeared is drawn where it is. It does not slide across the tank.
    fn between(&self, before: Option<Point>, now: Point) -> Vec3 {
        let now = on_floor(now);
        let before = before.map_or(now, on_floor);
        if before.distance(now) > 1.0 {
            return now;
        }
        before.lerp(now, self.pace.between_steps())
    }
}

/// A place on the tank floor, in body lengths.
pub fn on_floor(at: Point) -> Vec3 {
    let scale = 1.0 / BODY as f32;
    Vec3::new(at.x as f32 * scale, 0.0, at.y as f32 * scale)
}

pub struct PlayPlugin;

impl Plugin for PlayPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Thumbs>()
            .insert_resource(Playing::new(Species::Shark, 0))
            .add_systems(OnEnter(Screen::Round), (start.in_set(Start), forget_thumbs))
            .add_systems(
                Update,
                (read_thumbs, step)
                    .chain()
                    .in_set(Step)
                    .run_if(in_state(Screen::Round)),
            );
    }
}

/// Sets up a new round. Anything built for that round comes after this.
#[derive(SystemSet, Clone, Debug, PartialEq, Eq, Hash)]
pub struct Start;

/// Everything that is drawn comes after this.
#[derive(SystemSet, Clone, Debug, PartialEq, Eq, Hash)]
pub struct Step;

fn start(picked: Res<Picked>, mut playing: ResMut<Playing>) {
    let species = picked
        .0
        .expect("a round starts only after picking a creature");
    let seed = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .map_or(0, |time| time.as_nanos() as u64);
    *playing = Playing::new(species, seed);
}

fn step(
    time: Res<Time<Real>>,
    mut lifecycle: MessageReader<AppLifecycle>,
    mut playing: ResMut<Playing>,
    mut thumbs: ResMut<Thumbs>,
    mut autopilot: Option<ResMut<Autopilot>>,
    mut next: ResMut<NextState<Screen>>,
    mut away: Local<bool>,
) {
    // The frame that reports a return also counts all the time away, so it runs no steps.
    let changed = lifecycle.read().last();
    if let Some(state) = changed {
        *away = !state.is_active();
    }
    if changed.is_some() || *away {
        playing.pace = Pace::default();
        return;
    }
    for _ in 0..playing.pace.steps(time.delta().as_micros() as u64) {
        let action = match (thumbs.take(), &mut autopilot) {
            (idle, Some(autopilot)) if idle == Action::default() => {
                autopilot.0.decide(&playing.now, &playing.game.tank)
            }
            (action, _) => action,
        };
        playing.advance(action);
    }
    if playing.game.round.is_over() {
        next.set(Screen::Results);
    }
}
