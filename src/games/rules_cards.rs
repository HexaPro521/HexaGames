//! The rules of solitaire (Klondike).

use crate::rng::Rng;
use serde::{Deserialize, Serialize};

/// 0 to 51: thirteen of spades, hearts, diamonds and clubs each, from the ace to the king.
pub type Card = u8;
pub fn suit(c: Card) -> usize {
    (c / 13) as usize
}
/// 0 for the ace, 12 for the king.
pub fn rank(c: Card) -> u8 {
    c % 13
}
pub fn red(c: Card) -> bool {
    suit(c) == 1 || suit(c) == 2
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pile {
    Waste,
    Home(usize),
    Column(usize),
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Table {
    pub stock: Vec<Card>,
    pub waste: Vec<Card>,
    pub home: [Vec<Card>; 4],
    /// Each column, and how many of its cards lie face down.
    pub columns: [Vec<Card>; 7],
    pub hidden: [usize; 7],
    /// How many cards are turned over at once.
    pub draw: usize,
    pub moves: u32,
}

impl Table {
    pub fn deal(rng: &mut Rng, draw: usize) -> Table {
        let mut cards: Vec<Card> = (0..52).collect();
        rng.shuffle(&mut cards);
        let mut t = Table { draw, ..Default::default() };
        for i in 0..7 {
            t.columns[i] = cards.split_off(cards.len() - i - 1);
            t.hidden[i] = i;
        }
        t.stock = cards;
        t
    }
    pub fn won(&self) -> bool {
        self.home.iter().map(Vec::len).sum::<usize>() == 52
    }
    /// Whether saved cards are complete.
    pub fn whole(&self) -> bool {
        let mut all: Vec<Card> = self.stock.iter().chain(&self.waste).chain(self.home.iter().flatten()).chain(self.columns.iter().flatten()).copied().collect();
        all.sort_unstable();
        all.into_iter().eq(0..52) && (0..7).all(|i| self.hidden[i] <= self.columns[i].len().saturating_sub(1)) && (1..=3).contains(&self.draw)
    }
    pub fn turn(&mut self) -> bool {
        if self.stock.is_empty() {
            if self.waste.is_empty() {
                return false;
            }
            self.stock = self.waste.drain(..).rev().collect();
        } else {
            let n = self.stock.len().saturating_sub(self.draw);
            self.waste.extend(self.stock.drain(n..).rev());
        }
        self.moves += 1;
        true
    }
    pub fn pile(&self, p: Pile) -> &Vec<Card> {
        match p {
            Pile::Waste => &self.waste,
            Pile::Home(i) => &self.home[i],
            Pile::Column(i) => &self.columns[i],
        }
    }
    fn pile_mut(&mut self, p: Pile) -> &mut Vec<Card> {
        match p {
            Pile::Waste => &mut self.waste,
            Pile::Home(i) => &mut self.home[i],
            Pile::Column(i) => &mut self.columns[i],
        }
    }
    /// Whether the cards from `at` on can be picked up together.
    pub fn can_take(&self, p: Pile, at: usize) -> bool {
        let n = self.pile(p).len();
        match p {
            Pile::Column(i) => at < n && at >= self.hidden[i],
            _ => at + 1 == n,
        }
    }
    pub fn can_put(&self, from: Pile, at: usize, to: Pile) -> bool {
        if from == to || !self.can_take(from, at) {
            return false;
        }
        let (card, many) = (self.pile(from)[at], self.pile(from).len() - at > 1);
        let top = self.pile(to).last().copied();
        match to {
            Pile::Waste => false,
            Pile::Home(i) => !many && suit(card) == i && rank(card) as usize == self.home[i].len(),
            Pile::Column(_) => match top {
                None => rank(card) == 12,
                Some(t) => red(t) != red(card) && rank(t) == rank(card) + 1,
            },
        }
    }
    pub fn put(&mut self, from: Pile, at: usize, to: Pile) -> bool {
        if !self.can_put(from, at, to) {
            return false;
        }
        let cards = self.pile_mut(from).split_off(at);
        self.pile_mut(to).extend(cards);
        if let Pile::Column(i) = from {
            self.hidden[i] = self.hidden[i].min(self.columns[i].len().saturating_sub(1));
        }
        self.moves += 1;
        true
    }
    /// The best place for a card that was clicked.
    pub fn best(&self, from: Pile, at: usize) -> Option<Pile> {
        let homes = (0..4).map(Pile::Home).filter(|_| !matches!(from, Pile::Home(_)));
        let mut columns: Vec<Pile> = (0..7).map(Pile::Column).collect();
        // Empty columns last, and a king that lies at the bottom already stays there.
        columns.sort_by_key(|p| self.pile(*p).is_empty());
        let idle = matches!(from, Pile::Column(_)) && at == 0;
        homes.chain(columns).find(|to| self.can_put(from, at, *to) && !(idle && self.pile(*to).is_empty()))
    }
    /// Everything is face up, so the rest is only work.
    pub fn easy(&self) -> bool {
        self.stock.is_empty() && self.waste.is_empty() && self.hidden.iter().all(|h| *h == 0) && !self.won()
    }
    /// Moves one card home.
    pub fn finish_step(&mut self) -> bool {
        let all = (0..7).map(Pile::Column).chain([Pile::Waste]);
        for p in all {
            let n = self.pile(p).len();
            if n > 0 && (0..4).any(|i| self.put(p, n - 1, Pile::Home(i))) {
                return true;
            }
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cards_never_get_lost() {
        let mut won = 0;
        for seed in 0..300 {
            let mut r = Rng::new(seed);
            let mut t = Table::deal(&mut r, 1 + 2 * (seed as usize % 2));
            assert!(t.whole() && t.columns.iter().map(Vec::len).eq(1..8) && t.stock.len() == 24);
            for _ in 0..600 {
                let mut all = vec![];
                for from in (0..7).map(Pile::Column).chain([Pile::Waste]) {
                    for at in 0..t.pile(from).len() {
                        all.extend(t.best(from, at).map(|to| (from, at, to)));
                    }
                }
                if all.is_empty() || r.below(4) == 0 {
                    t.turn();
                } else {
                    let (from, at, to) = all[r.below(all.len())];
                    assert!(t.put(from, at, to));
                }
                assert!(t.whole());
            }
            if t.easy() {
                while t.finish_step() {}
                assert!(t.won());
            }
            won += t.won() as u32;
        }
        assert!(won > 10, "{won} games were won by chance");
    }

    #[test]
    fn only_fitting_cards_go_together() {
        let mut t = Table { draw: 1, ..Default::default() };
        // Six of hearts, seven of clubs, and the ace and two of spades.
        t.columns = [vec![13 + 5], vec![39 + 6], vec![0], vec![1], vec![], vec![12], vec![]];
        assert!(t.can_put(Pile::Column(0), 0, Pile::Column(1)));
        assert!(!t.can_put(Pile::Column(1), 0, Pile::Column(0)));
        assert!(!t.can_put(Pile::Column(0), 0, Pile::Column(4)) && t.can_put(Pile::Column(5), 0, Pile::Column(4)));
        assert!(!t.can_put(Pile::Column(3), 0, Pile::Home(0)) && !t.can_put(Pile::Column(2), 0, Pile::Home(1)));
        assert!(t.put(Pile::Column(2), 0, Pile::Home(0)) && t.put(Pile::Column(3), 0, Pile::Home(0)));
        assert_eq!(t.best(Pile::Column(5), 0), None);
        assert!(!t.whole());
    }
}
