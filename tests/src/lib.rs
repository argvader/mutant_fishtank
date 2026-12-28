//! Helpers for setting up the situations the specs describe.

use rules::geometry::{Circle, Direction, Point, Rectangle, point};
use rules::knowledge::{Knowledge, knowledge};
use rules::round::{Action, Bite, CREATURES, Condition, Creature, Event, Round, Species, advance};
use rules::tank::{Layout, Tank};
use rules::tuning::BODY;

pub use rules::round::Condition::{Healthy, Hurt, Weakened};
pub use rules::round::Species::{Octopus, Shark};
pub use rules::tuning::{seconds, tenths};

/// A round that a test controls completely. Creatures do nothing unless told to.
#[derive(Clone)]
pub struct Scene {
    pub tank: Tank,
    pub round: Round,
    pub events: Vec<Event>,
}

/// Open water, far from every obstacle.
pub const HERE: Point = point(50 * BODY, 20 * BODY);

pub fn tap() -> Action {
    Action {
        bite: Some(Bite::Tap),
        ..Action::default()
    }
}

pub fn aim(direction: Direction) -> Action {
    Action {
        bite: Some(Bite::Aim(direction)),
        ..Action::default()
    }
}

pub fn swim(direction: Direction) -> Action {
    Action {
        swim: direction,
        ..Action::default()
    }
}

pub fn special() -> Action {
    Action {
        special: true,
        ..Action::default()
    }
}

/// The center of a creature whose edge is this many tenths of a body length to the right.
pub fn right_of(place: Point, tenths: i32) -> Point {
    point(place.x + BODY + tenths * BODY / 10, place.y)
}

pub fn left_of(place: Point, tenths: i32) -> Point {
    point(place.x - BODY - tenths * BODY / 10, place.y)
}

impl Scene {
    /// A large tank with one distant wreck and plant. Six sharks wait far apart along the left wall.
    pub fn open_water() -> Scene {
        let body = |x: i32, y: i32| point(x * BODY, y * BODY);
        Scene::in_tank(Tank::new(Layout {
            size: body(100, 100),
            wreck: Rectangle {
                min: body(80, 80),
                max: body(90, 84),
            },
            rocks: Vec::new(),
            // Octopus bots need somewhere to hide.
            plants: vec![Circle {
                center: body(60, 90),
                radius: 700,
            }],
            spawn_points: (0..6).map(|index| body(95, 5 + index * 10)).collect(),
        }))
    }

    /// The tank players use. Six sharks wait out of the way in its corners.
    pub fn fishtank() -> Scene {
        Scene::in_tank(Tank::default())
    }

    fn in_tank(tank: Tank) -> Scene {
        let corner = tank.layout.size.x < 50 * BODY;
        let creatures = std::array::from_fn(|index| {
            let place = if corner {
                // Along the bottom wall.
                point((2 + 5 * index as i32) * BODY, 19 * BODY)
            } else {
                point(2 * BODY, (30 + 10 * index as i32) * BODY)
            };
            Creature::new(Shark, place, Direction::RIGHT)
        });
        Scene {
            tank,
            round: Round { step: 0, creatures },
            events: Vec::new(),
        }
    }

    pub fn put(&mut self, index: usize, species: Species, place: Point) -> &mut Creature {
        self.round.creatures[index] = Creature::new(species, place, Direction::RIGHT);
        &mut self.round.creatures[index]
    }

    /// Puts a creature with this condition, which it got at this moment.
    pub fn put_as(&mut self, index: usize, species: Species, place: Point, condition: Condition) {
        let recovers_at = self.round.step + seconds(5);
        let creature = self.put(index, species, place);
        creature.condition = condition;
        creature.recovers_at = (condition != Healthy).then_some(recovers_at);
    }

    pub fn put_hidden(&mut self, index: usize, place: Point) {
        self.put(index, Octopus, place).hidden = true;
    }

    pub fn now(&self) -> u32 {
        self.round.step
    }

    pub fn creature(&self, index: usize) -> &Creature {
        &self.round.creatures[index]
    }

    pub fn condition(&self, index: usize) -> Condition {
        assert!(self.creature(index).in_play(), "creature {index} was eaten");
        self.creature(index).condition
    }

    pub fn was_eaten(&self, index: usize) -> bool {
        !self.creature(index).in_play()
    }

    pub fn known_by(&self, index: usize) -> Knowledge {
        knowledge(&self.round, &self.tank, index)
    }

    pub fn marker(&self, index: usize) -> Option<usize> {
        self.known_by(index).tap_target
    }

    /// One step in which these creatures act and the others do nothing.
    pub fn act_together(&mut self, acting: &[(usize, Action)]) {
        let mut actions = [Action::default(); CREATURES];
        for (index, action) in acting {
            actions[*index] = *action;
        }
        let (round, events) = advance(&self.round, &self.tank, &actions);
        self.round = round;
        self.events = events;
    }

    pub fn act(&mut self, index: usize, action: Action) {
        self.act_together(&[(index, action)]);
    }

    /// Keeps doing the same thing for a number of steps.
    pub fn keep(&mut self, index: usize, action: Action, steps: u32) {
        for _ in 0..steps {
            self.act(index, action);
        }
    }

    pub fn wait(&mut self, steps: u32) {
        for _ in 0..steps {
            self.act_together(&[]);
        }
    }

    /// Does nothing until the round reaches this step.
    pub fn wait_until(&mut self, step: u32) {
        assert!(self.now() <= step, "step {step} has passed");
        self.wait(step - self.now());
    }
}
