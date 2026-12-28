//! What one creature is allowed to know. Bots, the marker and the screen use only this, so a
//! hidden octopus cannot be given away by accident.

use crate::geometry::{Direction, Point};
use crate::round::{Condition, Creature, GapEntry, Round, Species, within};
use crate::tank::Tank;
use crate::tuning::{ROUND_LENGTH, SHIMMER_RANGE, SIGHT_ACROSS, SIGHT_DEEP};

/// Another creature that can be seen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Seen {
    /// Its place in the line-up.
    pub index: usize,
    pub species: Species,
    pub position: Point,
    pub facing: Direction,
    pub condition: Condition,
    pub protected: bool,
    pub stunned: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Knowledge {
    pub step: u32,
    pub steps_left: u32,
    /// The creature itself, in full.
    pub own: Creature,
    /// Whether it is wholly inside the small gap. Only its own player sees an outline there.
    pub inside_gap: bool,
    pub seen: Vec<Seen>,
    /// Where hidden octopuses shimmer nearby. It does not say which octopus, or its condition.
    pub shimmers: Vec<Point>,
    /// The creature a tapped bite would choose. The marker is shown on it.
    pub tap_target: Option<usize>,
    /// The opening it saw an octopus use. Not where that octopus is now.
    pub saw_entry: Option<GapEntry>,
}

/// Whether a place is within the area the camera shows around a creature.
pub fn in_sight(from: Point, place: Point) -> bool {
    (from.x - place.x).abs() <= SIGHT_ACROSS && (from.y - place.y).abs() <= SIGHT_DEEP
}

pub fn knowledge(round: &Round, tank: &Tank, index: usize) -> Knowledge {
    let own = round.creatures[index];
    let others = || {
        round
            .creatures
            .iter()
            .enumerate()
            .filter(move |(other, creature)| {
                *other != index
                    && creature.in_play()
                    && in_sight(own.position, creature.position)
                    && !tank.inside_gap(creature.position)
            })
    };
    let seen = others()
        .filter(|(_, creature)| !creature.hidden)
        .map(|(index, creature)| Seen {
            index,
            species: creature.species,
            position: creature.position,
            facing: creature.facing,
            condition: creature.condition,
            protected: creature.is_protected(round.step),
            stunned: creature.is_stunned(round.step),
        })
        .collect();
    let shimmers = others()
        .filter(|(_, creature)| creature.hidden)
        .map(|(_, creature)| creature.position)
        .filter(|position| within(own.position, *position, SHIMMER_RANGE))
        .collect();
    let inside_gap = own.in_play() && tank.inside_gap(own.position);
    let can_target = own.in_play() && !inside_gap;
    Knowledge {
        step: round.step,
        steps_left: ROUND_LENGTH.saturating_sub(round.step),
        own,
        inside_gap,
        seen,
        shimmers,
        tap_target: can_target.then(|| round.tap_target(tank, index)).flatten(),
        saw_entry: own.saw_entry,
    }
}
