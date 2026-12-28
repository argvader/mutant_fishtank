//! One round with a player and five bots, and the recording that can repeat it.

use crate::bots::Bot;
use crate::geometry::Direction;
use crate::knowledge::{Knowledge, knowledge};
use crate::random::Random;
use crate::round::{Action, CREATURES, Creature, Event, Round, Species, advance};
use crate::tank::Tank;

/// The player is always first in the line-up.
pub const PLAYER: usize = 0;

#[derive(Clone, Debug)]
pub struct Game {
    pub tank: Tank,
    pub round: Round,
    /// Who controls each creature. The player's place is empty.
    pub bots: [Option<Bot>; CREATURES],
}

/// Everything needed to run a round again.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Recording {
    pub species: Species,
    pub seed: u64,
    /// The player's action in each step.
    pub actions: Vec<Action>,
}

impl Game {
    /// Starts a round with three octopuses and three sharks, including the player.
    pub fn start(species: Species, seed: u64) -> Game {
        let tank = Tank::default();
        let mut random = Random::new(seed);
        let mut places = tank.layout.spawn_points.clone();
        for last in (1..places.len()).rev() {
            places.swap(last, random.below(last + 1));
        }
        let other = match species {
            Species::Octopus => Species::Shark,
            Species::Shark => Species::Octopus,
        };
        let creatures = std::array::from_fn(|index| {
            let kind = if index % 2 == 0 { species } else { other };
            let place = places[index];
            let facing = Direction::toward(place, tank.layout.wreck.nearest(place));
            Creature::new(kind, place, facing)
        });
        let bots =
            std::array::from_fn(|index| (index != PLAYER).then(|| Bot::new(random.number())));
        Game {
            tank,
            round: Round { step: 0, creatures },
            bots,
        }
    }

    pub fn knowledge(&self, index: usize) -> Knowledge {
        knowledge(&self.round, &self.tank, index)
    }

    pub fn advance(&mut self, player: Action) -> Vec<Event> {
        let (round, tank, bots) = (&self.round, &self.tank, &mut self.bots);
        let actions = std::array::from_fn(|index| match &mut bots[index] {
            Some(bot) => bot.decide(&knowledge(round, tank, index), tank),
            None => player,
        });
        let (next, events) = advance(round, tank, &actions);
        self.round = next;
        events
    }
}

impl Recording {
    /// Runs the recorded round again and returns how it ended.
    pub fn replay(&self) -> Round {
        let mut game = Game::start(self.species, self.seed);
        for action in &self.actions {
            game.advance(*action);
        }
        game.round
    }
}
