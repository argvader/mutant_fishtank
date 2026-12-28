//! Computer-controlled creatures. A bot gets what its creature knows and returns an action,
//! just like a player.

use crate::geometry::{Direction, Point, point};
use crate::knowledge::{Knowledge, Seen};
use crate::random::Random;
use crate::round::{Action, Bite, Condition, Species, within};
use crate::tank::{Opening, Tank};
use crate::tuning::*;

/// What a bot remembers between steps.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Bot {
    random: Random,
    /// When it will bite the creature now in reach.
    bites_at: Option<u32>,
    /// Where it is going when it has nothing better to do.
    goal: Option<Point>,
    /// A hidden octopus moves on after this step.
    hides_until: u32,
    /// The end of the small gap it guessed, for the entry it saw at a given step.
    guard: Option<(u32, Opening)>,
}

const ARRIVED: i32 = 150;
const OPENINGS: [Opening; 2] = [Opening::First, Opening::Second];

impl Bot {
    pub fn new(seed: u64) -> Bot {
        Bot {
            random: Random::new(seed),
            bites_at: None,
            goal: None,
            hides_until: 0,
            guard: None,
        }
    }

    pub fn decide(&mut self, known: &Knowledge, tank: &Tank) -> Action {
        if !known.own.in_play() {
            *self = Bot {
                random: self.random,
                ..Bot::new(0)
            };
            return Action::default();
        }
        let bite = self.bite(known);
        let action = match known.own.species {
            Species::Octopus => self.octopus(known, tank),
            Species::Shark => self.shark(known, tank),
        };
        Action { bite, ..action }
    }

    /// Bites a creature in reach after a short, random reaction time.
    fn bite(&mut self, known: &Knowledge) -> Option<Bite> {
        let from = known.own.position;
        let shimmer = known
            .shimmers
            .iter()
            .find(|place| within(from, **place, BITE_REACH))
            .map(|place| Bite::Aim(Direction::toward(from, *place)));
        let Some(bite) = known.tap_target.map(|_| Bite::Tap).or(shimmer) else {
            self.bites_at = None;
            return None;
        };
        let random = &mut self.random;
        let bites_at = *self.bites_at.get_or_insert_with(|| {
            let able_at = known.step.max(known.own.bite_ready_at);
            able_at + random.between(BOT_REACTION)
        });
        if known.step < bites_at {
            return None;
        }
        self.bites_at = None;
        Some(bite)
    }

    fn octopus(&mut self, known: &Knowledge, tank: &Tank) -> Action {
        if known.inside_gap {
            return self.wait_in_gap(known, tank);
        }
        if known.own.condition == Condition::Weakened && !known.own.hidden {
            return self.escape_to_gap(known, tank);
        }
        if let Some(prey) = nearest(known, |seen| {
            seen.condition == Condition::Weakened
                && within(known.own.position, seen.position, BOT_FINISH_RANGE)
        }) {
            return swim(tank.heading(known.own.position, prey.position));
        }
        if known.own.hidden && known.step < self.hides_until {
            return Action::default();
        }
        self.go_and_hide(known, tank)
    }

    /// Stays until it has recovered, then leaves from an end picked at random.
    fn wait_in_gap(&mut self, known: &Knowledge, tank: &Tank) -> Action {
        if known.own.condition != Condition::Healthy {
            self.goal = None;
            return Action::default();
        }
        let random = &mut self.random;
        let exit = *self
            .goal
            .get_or_insert_with(|| tank.outside(OPENINGS[random.below(2)]));
        swim(Direction::toward(known.own.position, exit))
    }

    fn escape_to_gap(&mut self, known: &Knowledge, tank: &Tank) -> Action {
        self.goal = None;
        let own = known.own.position;
        let opening = tank.nearest_opening(own);
        let outside = tank.outside(opening);
        let lined_up =
            (own.y - outside.y).abs() <= ARRIVED && (own.x - outside.x).abs() <= BODY + ARRIVED;
        if lined_up {
            let middle = tank
                .layout
                .wreck
                .nearest(point(tank.layout.size.x / 2, own.y));
            return swim(Direction::toward(own, middle));
        }
        swim(tank.heading(own, outside))
    }

    fn go_and_hide(&mut self, known: &Knowledge, tank: &Tank) -> Action {
        let own = known.own.position;
        if known.own.hidden {
            self.goal = None;
        }
        let random = &mut self.random;
        let hurt = known.own.condition != Condition::Healthy;
        let goal = *self.goal.get_or_insert_with(|| {
            let mut covers: Vec<Point> = tank.layout.plants.iter().map(|p| p.center).collect();
            covers.sort_by_key(|cover| own.rough_distance(*cover));
            // The nearest cover when hurt, otherwise any but the farthest few.
            let choices = if hurt { 1 } else { 4.min(covers.len()) };
            covers[random.below(choices)]
        });
        if own.rough_distance(goal) > ARRIVED {
            return swim(tank.heading(own, goal));
        }
        if known.own.special_ready_at > known.step {
            return Action::default();
        }
        self.goal = None;
        self.hides_until = known.step + self.random.between(BOT_HIDE);
        Action {
            special: true,
            ..Action::default()
        }
    }

    fn shark(&mut self, known: &Knowledge, tank: &Tank) -> Action {
        let own = known.own.position;
        let prey = nearest(known, |seen| {
            seen.condition == Condition::Weakened && within(own, seen.position, BOT_FINISH_RANGE)
        })
        .or_else(|| nearest(known, |seen| within(own, seen.position, BOT_CHASE_RANGE)));
        if known.own.condition == Condition::Weakened
            && let Some(threat) = nearest(known, |_| true)
        {
            return swim(flee(own, threat.position, tank));
        }
        if let Some(prey) = prey {
            return self.chase(known, prey, tank);
        }
        if let Some(entry) = known
            .saw_entry
            .filter(|entry| known.step < entry.at + BOT_GUARD)
        {
            let place = tank.outside(self.guess(entry.at));
            return go_to(own, place, tank);
        }
        self.patrol(own, tank)
    }

    fn chase(&mut self, known: &Knowledge, prey: Seen, tank: &Tank) -> Action {
        let own = known.own.position;
        let heading = tank.heading(own, prey.position);
        let ready = known.own.special_ready_at <= known.step;
        let far_enough = !within(own, prey.position, BITE_REACH);
        let in_range = within(own, prey.position, CHARGE_DISTANCE);
        let lined_up = aligned(known.own.facing, Direction::toward(own, prey.position));
        let charges = ready
            && far_enough
            && in_range
            && lined_up
            && tank.clear_path(own, prey.position)
            // About twice a second, so it does not charge the moment it can.
            && self.random.below(30) == 0;
        Action {
            swim: heading,
            special: charges,
            bite: None,
        }
    }

    /// Picks an end once for each entry it sees, whichever end was used to enter.
    fn guess(&mut self, seen_at: u32) -> Opening {
        match self.guard {
            Some((at, opening)) if at == seen_at => opening,
            _ => {
                let opening = OPENINGS[self.random.below(2)];
                self.guard = Some((seen_at, opening));
                opening
            }
        }
    }

    fn patrol(&mut self, own: Point, tank: &Tank) -> Action {
        self.goal = self.goal.filter(|goal| own.rough_distance(*goal) > ARRIVED);
        let random = &mut self.random;
        let goal = *self.goal.get_or_insert_with(|| {
            let places = &tank.layout.spawn_points;
            places[random.below(places.len())]
        });
        go_to(own, goal, tank)
    }
}

fn swim(direction: Direction) -> Action {
    Action {
        swim: direction,
        ..Action::default()
    }
}

fn go_to(own: Point, place: Point, tank: &Tank) -> Action {
    if own.rough_distance(place) <= ARRIVED {
        return Action::default();
    }
    swim(tank.heading(own, place))
}

fn nearest(known: &Knowledge, wanted: impl Fn(&Seen) -> bool) -> Option<Seen> {
    known
        .seen
        .iter()
        .filter(|seen| !seen.protected && wanted(seen))
        .min_by_key(|seen| {
            let distance = known.own.position.distance_squared(seen.position);
            (distance, seen.index)
        })
        .copied()
}

/// Swims to the spawn point that is best placed between keeping away and getting there.
fn flee(own: Point, threat: Point, tank: &Tank) -> Direction {
    let place = tank
        .layout
        .spawn_points
        .iter()
        .max_by_key(|place| threat.rough_distance(**place) - own.rough_distance(**place) / 2)
        .copied()
        .unwrap_or(own);
    if own.rough_distance(place) <= ARRIVED {
        return Direction::NONE;
    }
    tank.heading(own, place)
}

/// Whether two full-strength directions are within about 10 degrees of each other.
fn aligned(one: Direction, other: Direction) -> bool {
    one.x * other.x + one.y * other.y > 985_000
}
