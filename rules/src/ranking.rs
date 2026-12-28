//! Who is Apex Predator, and who is Chum.

use crate::round::Round;
use std::cmp::Reverse;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Title {
    ApexPredator,
    Chum,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Standing {
    /// The creature's place in the line-up.
    pub creature: usize,
    pub rank: usize,
    pub title: Option<Title>,
    pub score: u32,
    pub times_eaten: u32,
}

/// All creatures, best first. Equal creatures share a rank and stay in line-up order.
pub fn ranking(round: &Round) -> Vec<Standing> {
    let key = |index: usize| {
        let creature = &round.creatures[index];
        (
            Reverse(creature.score),
            creature.times_eaten,
            creature.score_reached_at,
        )
    };
    let mut order: Vec<usize> = (0..round.creatures.len()).collect();
    order.sort_by_key(|index| key(*index));
    let rank_of = |index: usize| {
        1 + order
            .iter()
            .filter(|other| key(**other) < key(index))
            .count()
    };
    let last = order.iter().map(|index| rank_of(*index)).max().unwrap_or(1);
    order
        .iter()
        .map(|index| {
            let rank = rank_of(*index);
            Standing {
                creature: *index,
                rank,
                title: title(rank, last),
                score: round.creatures[*index].score,
                times_eaten: round.creatures[*index].times_eaten,
            }
        })
        .collect()
}

fn title(rank: usize, last: usize) -> Option<Title> {
    match rank {
        1 => Some(Title::ApexPredator),
        _ if rank == last => Some(Title::Chum),
        _ => None,
    }
}
