//! The state of a round, and the one function that moves it forward by a step.

use crate::geometry::{Circle, Direction, Point, ray_crosses};
use crate::tank::{Blocker, Opening, Tank};
use crate::tuning::*;

pub const CREATURES: usize = 6;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Species {
    Octopus,
    Shark,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Condition {
    Healthy,
    Hurt,
    Weakened,
}

/// A witness's memory of an octopus entering the small gap.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GapEntry {
    pub octopus: usize,
    pub opening: Opening,
    pub at: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Charge {
    pub direction: Direction,
    pub steps_left: u32,
}

/// One creature. Every time is the step at which something happens or ends.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Creature {
    pub species: Species,
    pub position: Point,
    pub facing: Direction,
    pub condition: Condition,
    pub hidden: bool,
    pub charge: Option<Charge>,
    pub recovers_at: Option<u32>,
    pub bite_ready_at: u32,
    pub special_ready_at: u32,
    pub protected_until: u32,
    pub stunned_until: u32,
    /// Set while the creature is eaten and waiting to return.
    pub returns_at: Option<u32>,
    pub score: u32,
    pub score_reached_at: u32,
    pub times_eaten: u32,
    pub saw_entry: Option<GapEntry>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Round {
    pub step: u32,
    /// In line-up order.
    pub creatures: [Creature; CREATURES],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Bite {
    /// Bite the creature the marker is on.
    Tap,
    /// Bite along a line.
    Aim(Direction),
}

/// What one creature does in one step.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Action {
    pub swim: Direction,
    pub bite: Option<Bite>,
    pub special: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
    Bit { biter: usize },
    Hit { target: usize },
    Eaten { target: usize, by: usize },
    Returned { creature: usize },
    Hid { octopus: usize },
    Revealed { octopus: usize },
    Charged { shark: usize },
    Stunned { shark: usize },
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum HitKind {
    Bite,
    Ambush,
    Charge,
}

#[derive(Clone, Copy)]
struct Hit {
    attacker: usize,
    target: usize,
    kind: HitKind,
}

impl Species {
    pub fn speed(self) -> i32 {
        match self {
            Species::Octopus => OCTOPUS_SPEED,
            Species::Shark => SHARK_SPEED,
        }
    }
}

impl Condition {
    fn worse_by(self, steps: usize) -> Condition {
        match (self, steps) {
            (condition, 0) => condition,
            (Condition::Healthy, 1) => Condition::Hurt,
            _ => Condition::Weakened,
        }
    }

    fn recovered(self) -> Condition {
        match self {
            Condition::Weakened => Condition::Hurt,
            _ => Condition::Healthy,
        }
    }
}

impl Creature {
    pub fn new(species: Species, position: Point, facing: Direction) -> Creature {
        Creature {
            species,
            position,
            facing,
            condition: Condition::Healthy,
            hidden: false,
            charge: None,
            recovers_at: None,
            bite_ready_at: 0,
            special_ready_at: 0,
            protected_until: 0,
            stunned_until: 0,
            returns_at: None,
            score: 0,
            score_reached_at: 0,
            times_eaten: 0,
            saw_entry: None,
        }
    }

    pub fn in_play(&self) -> bool {
        self.returns_at.is_none()
    }

    pub fn is_protected(&self, step: u32) -> bool {
        step < self.protected_until
    }

    pub fn is_stunned(&self, step: u32) -> bool {
        step < self.stunned_until
    }

    fn recovering(self, step: u32) -> Creature {
        if self.recovers_at != Some(step) {
            return self;
        }
        let condition = self.condition.recovered();
        let more = condition != Condition::Healthy;
        Creature {
            condition,
            recovers_at: more.then_some(step + RECOVERY),
            ..self
        }
    }

    fn returned(self, position: Point, facing: Direction, step: u32) -> Creature {
        Creature {
            score: self.score,
            score_reached_at: self.score_reached_at,
            times_eaten: self.times_eaten,
            protected_until: step + PROTECTION,
            ..Creature::new(self.species, position, facing)
        }
    }
}

impl Round {
    pub fn is_over(&self) -> bool {
        self.step >= ROUND_LENGTH
    }

    /// The creature a tapped bite would choose: Weakened first, then nearest, then line-up order.
    pub fn tap_target(&self, tank: &Tank, biter: usize) -> Option<usize> {
        let from = self.creatures[biter].position;
        self.in_reach(tank, biter)
            .filter(|target| {
                let creature = &self.creatures[*target];
                !creature.hidden && !creature.is_protected(self.step)
            })
            .min_by_key(|target| {
                let creature = &self.creatures[*target];
                let weakened = creature.condition == Condition::Weakened;
                (!weakened, edge_order(from, creature.position), *target)
            })
    }

    fn aim_target(&self, tank: &Tank, biter: usize, direction: Direction) -> Option<usize> {
        let from = self.creatures[biter].position;
        self.in_reach(tank, biter)
            .filter(|target| {
                let body = Circle {
                    center: self.creatures[*target].position,
                    radius: RADIUS,
                };
                ray_crosses(from, direction, body)
            })
            .min_by_key(|target| (edge_order(from, self.creatures[*target].position), *target))
    }

    fn in_reach<'a>(&'a self, tank: &'a Tank, biter: usize) -> impl Iterator<Item = usize> + 'a {
        let from = self.creatures[biter].position;
        self.creatures
            .iter()
            .enumerate()
            .filter(move |(index, target)| {
                *index != biter
                    && target.in_play()
                    && within(from, target.position, BITE_REACH)
                    && !tank.inside_gap(target.position)
                    && !tank.blocks_attack(from, target.position)
            })
            .map(|(index, _)| index)
    }
}

/// Whether two creatures' edges are this far apart or less.
pub fn within(from: Point, to: Point, distance: i32) -> bool {
    let centers = i64::from(distance + BODY);
    from.distance_squared(to) <= centers * centers
}

/// Orders creatures by the space between their edges. Overlapping ones are all 0 apart.
fn edge_order(from: Point, to: Point) -> i64 {
    from.distance_squared(to)
        .max(i64::from(BODY) * i64::from(BODY))
}

/// Moves a round forward by one step.
///
/// Attacks are judged by conditions and hiding from the start of the step, so the order in
/// which creatures are handled never decides a fight.
pub fn advance(round: &Round, tank: &Tank, actions: &[Action; CREATURES]) -> (Round, Vec<Event>) {
    if round.is_over() {
        return (*round, Vec::new());
    }
    let mut events = Vec::new();
    let start = pass_time(round, tank, &mut events);
    let (moved, charge_hits) = move_creatures(&start, tank, actions, &mut events);
    let bites = find_bites(&moved, tank, actions, &mut events);
    let hits: Vec<Hit> = charge_hits.into_iter().chain(bites).collect();
    let fought = apply_hits(&moved, &hits, &mut events);
    let hidden = change_hiding(&fought, tank, actions, &hits, &mut events);
    let watched = remember_gap_entries(&start, hidden, tank);
    let next = Round {
        step: round.step + 1,
        ..watched
    };
    (next, events)
}

/// Recovery, and eaten creatures coming back.
fn pass_time(round: &Round, tank: &Tank, events: &mut Vec<Event>) -> Round {
    let step = round.step;
    let mut next = Round {
        creatures: round.creatures.map(|creature| creature.recovering(step)),
        ..*round
    };
    for index in 0..CREATURES {
        let creature = next.creatures[index];
        if creature.returns_at != Some(step) {
            continue;
        }
        let place = emptiest_spawn_point(&next, tank);
        let facing = Direction::toward(place, tank.layout.wreck.nearest(place));
        next.creatures[index] = creature.returned(place, facing, step);
        events.push(Event::Returned { creature: index });
    }
    next
}

/// The spawn point whose nearest creature is farthest away. The lowest number wins a tie.
fn emptiest_spawn_point(round: &Round, tank: &Tank) -> Point {
    let room = |place: &Point| {
        round
            .creatures
            .iter()
            .filter(|creature| creature.in_play())
            .map(|creature| creature.position.distance_squared(*place))
            .min()
            .unwrap_or(i64::MAX)
    };
    tank.layout
        .spawn_points
        .iter()
        .rev()
        .copied()
        // The last of several equal maximums is returned, so the reversed order picks the first.
        .max_by_key(room)
        .expect("a tank has spawn points")
}

fn move_creatures(
    start: &Round,
    tank: &Tank,
    actions: &[Action; CREATURES],
    events: &mut Vec<Event>,
) -> (Round, Vec<Hit>) {
    let mut moved = *start;
    for (index, action) in actions.iter().enumerate() {
        let creature = &mut moved.creatures[index];
        if !creature.in_play() || creature.is_stunned(start.step) {
            continue;
        }
        let starts_charge = creature.species == Species::Shark
            && action.special
            && creature.charge.is_none()
            && creature.special_ready_at <= start.step;
        if starts_charge {
            creature.charge = Some(Charge {
                direction: creature.facing,
                steps_left: CHARGE_STEPS,
            });
            creature.special_ready_at = start.step + CHARGE_WAIT;
            creature.protected_until = start.step;
            events.push(Event::Charged { shark: index });
        }
        match creature.charge {
            Some(charge) => continue_charge(creature, charge, index, start.step, tank, events),
            None => swim(creature, action.swim.limited(), tank),
        }
    }
    let hits = find_charge_hits(&moved, start, tank);
    for hit in &hits {
        moved.creatures[hit.attacker].charge = None;
    }
    for creature in &mut moved.creatures {
        if creature.charge.is_some_and(|charge| charge.steps_left == 0) {
            creature.charge = None;
        }
    }
    (moved, hits)
}

fn swim(creature: &mut Creature, direction: Direction, tank: &Tank) {
    if direction.is_none() {
        return;
    }
    creature.facing = direction.full();
    creature.position = tank.swim(
        creature.species,
        creature.position,
        direction,
        creature.species.speed(),
    );
}

fn continue_charge(
    shark: &mut Creature,
    charge: Charge,
    index: usize,
    step: u32,
    tank: &Tank,
    events: &mut Vec<Event>,
) {
    let to = shark.position.moved(charge.direction, CHARGE_SPEED);
    match tank.blocker(shark.species, to) {
        None => {
            shark.position = to;
            shark.charge = Some(Charge {
                steps_left: charge.steps_left - 1,
                ..charge
            });
        }
        Some(blocker) => {
            shark.position = closest_free_place(tank, shark, charge.direction);
            // Kept for this step, so a creature right at the obstacle can still be hit.
            shark.charge = Some(Charge {
                steps_left: 0,
                ..charge
            });
            if blocker == Blocker::Wreck {
                shark.stunned_until = step + STUN;
                events.push(Event::Stunned { shark: index });
            }
        }
    }
}

/// Moves up to an obstacle in small parts of a step, so a charge ends against it.
fn closest_free_place(tank: &Tank, shark: &Creature, direction: Direction) -> Point {
    const PARTS: i32 = 20;
    (1..=PARTS)
        .map(|part| shark.position.moved(direction, CHARGE_SPEED * part / PARTS))
        .take_while(|place| tank.blocker(shark.species, *place).is_none())
        .last()
        .unwrap_or(shark.position)
}

fn find_charge_hits(moved: &Round, start: &Round, tank: &Tank) -> Vec<Hit> {
    let hit_by = |index: usize| {
        let shark = &moved.creatures[index];
        shark.charge?;
        let target = moved
            .creatures
            .iter()
            .enumerate()
            .filter(|(other, target)| {
                *other != index
                    && target.in_play()
                    && within(shark.position, target.position, 0)
                    && !tank.inside_gap(target.position)
                    && !tank.blocks_attack(shark.position, target.position)
            })
            // From where the step began, so the first creature on the way is the one hit.
            .min_by_key(|(other, target)| {
                let from = start.creatures[index].position;
                (from.distance_squared(target.position), *other)
            })
            .map(|(other, _)| other)?;
        Some(Hit {
            attacker: index,
            target,
            kind: HitKind::Charge,
        })
    };
    (0..CREATURES).filter_map(hit_by).collect()
}

fn find_bites(
    round: &Round,
    tank: &Tank,
    actions: &[Action; CREATURES],
    events: &mut Vec<Event>,
) -> Vec<Hit> {
    let step = round.step;
    let mut hits = Vec::new();
    for (index, action) in actions.iter().enumerate() {
        let biter = &round.creatures[index];
        let able = biter.in_play()
            && !biter.is_stunned(step)
            && biter.bite_ready_at <= step
            && !tank.inside_gap(biter.position);
        let Some(bite) = action.bite.filter(|_| able) else {
            continue;
        };
        events.push(Event::Bit { biter: index });
        let target = match bite {
            Bite::Tap => round.tap_target(tank, index),
            Bite::Aim(direction) => round.aim_target(tank, index, direction),
        };
        let kind = if biter.hidden {
            HitKind::Ambush
        } else {
            HitKind::Bite
        };
        hits.extend(target.map(|target| Hit {
            attacker: index,
            target,
            kind,
        }));
    }
    hits
}

fn apply_hits(round: &Round, hits: &[Hit], events: &mut Vec<Event>) -> Round {
    let step = round.step;
    let mut next = *round;
    for event in events.iter() {
        if let Event::Bit { biter } = event {
            next.creatures[*biter].bite_ready_at = step + BITE_PAUSE;
            next.creatures[*biter].protected_until = step;
        }
    }
    for (index, before) in round.creatures.iter().enumerate() {
        let received: Vec<&Hit> = hits
            .iter()
            .filter(|hit| hit.target == index && !before.is_protected(step))
            .collect();
        if received.is_empty() {
            continue;
        }
        if let Some(eater) = credited_eater(round, before, &received) {
            let target = &mut next.creatures[index];
            target.returns_at = Some(step + RESPAWN_WAIT);
            target.times_eaten += 1;
            target.hidden = false;
            target.charge = None;
            let eater_creature = &mut next.creatures[eater];
            eater_creature.score += 1;
            eater_creature.score_reached_at = step;
            events.push(Event::Eaten {
                target: index,
                by: eater,
            });
            continue;
        }
        let ambushed = received.iter().any(|hit| hit.kind == HitKind::Ambush);
        let steps = if ambushed { 2 } else { received.len() };
        let target = &mut next.creatures[index];
        target.condition = before.condition.worse_by(steps);
        target.recovers_at = Some(step + RECOVERY);
        events.push(Event::Hit { target: index });
    }
    next
}

/// Who eats this creature, if anyone: the closest biter, then line-up order.
fn credited_eater(round: &Round, target: &Creature, received: &[&Hit]) -> Option<usize> {
    if target.condition != Condition::Weakened {
        return None;
    }
    received
        .iter()
        .filter(|hit| hit.kind != HitKind::Charge)
        .map(|hit| hit.attacker)
        .min_by_key(|attacker| {
            let from = round.creatures[*attacker].position;
            (edge_order(from, target.position), *attacker)
        })
}

fn change_hiding(
    round: &Round,
    tank: &Tank,
    actions: &[Action; CREATURES],
    hits: &[Hit],
    events: &mut Vec<Event>,
) -> Round {
    let step = round.step;
    let mut next = *round;
    for (index, action) in actions.iter().enumerate() {
        let creature = &mut next.creatures[index];
        if creature.species != Species::Octopus || !creature.in_play() {
            continue;
        }
        let bit = events.contains(&Event::Bit { biter: index });
        let was_hit = hits
            .iter()
            .any(|hit| hit.target == index && !creature.is_protected(step));
        let disturbed = bit || was_hit || !action.swim.is_none();
        if creature.hidden && disturbed {
            creature.hidden = false;
            creature.special_ready_at = step + HIDE_WAIT;
            events.push(Event::Revealed { octopus: index });
            continue;
        }
        let hides = action.special
            && !creature.hidden
            && !disturbed
            && creature.special_ready_at <= step
            && tank.beside_cover(creature.position);
        if hides {
            creature.hidden = true;
            events.push(Event::Hid { octopus: index });
        }
    }
    next
}

/// Lets creatures that saw an octopus enter the small gap remember where.
fn remember_gap_entries(before: &Round, mut after: Round, tank: &Tank) -> Round {
    let inside = |round: &Round, octopus: usize| {
        let creature = &round.creatures[octopus];
        creature.in_play() && tank.inside_gap(creature.position)
    };
    for octopus in 0..CREATURES {
        let entered = !inside(before, octopus) && inside(&after, octopus);
        let position = after.creatures[octopus].position;
        for witness in 0..CREATURES {
            let watcher = after.creatures[witness];
            if witness == octopus {
                continue;
            }
            if !watcher.in_play() {
                after.creatures[witness].saw_entry = None;
                continue;
            }
            let sees = crate::knowledge::in_sight(watcher.position, position);
            let outside = after.creatures[octopus].in_play() && !inside(&after, octopus);
            let remembered = watcher.saw_entry.filter(|entry| entry.octopus == octopus);
            if entered && sees {
                after.creatures[witness].saw_entry = Some(GapEntry {
                    octopus,
                    opening: tank.nearest_opening(position),
                    at: before.step,
                });
            } else if remembered.is_some() && sees && outside {
                after.creatures[witness].saw_entry = None;
            }
        }
    }
    after
}
