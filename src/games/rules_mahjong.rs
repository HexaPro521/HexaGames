//! Mahjong solitaire: tiles in a pile are taken away in pairs.

use crate::rng::Rng;
use serde::{Deserialize, Serialize};

/// Dots, bamboo and numbers from 0, 9 and 18, four winds, three dragons, four flowers and four seasons.
pub const FACES: u8 = 42;
/// Flowers go with any flower, seasons with any season.
pub fn class(f: u8) -> u8 {
    match f {
        34..=37 => 34,
        38.. => 35,
        f => f,
    }
}
pub fn name(f: u8) -> String {
    match f {
        0..=8 => format!("Dots {}", f + 1),
        9..=17 => format!("Bamboo {}", f - 8),
        18..=26 => format!("Number {}", f - 17),
        27..=33 => ["East", "South", "West", "North", "Red dragon", "Green dragon", "White dragon"][f as usize - 27].into(),
        34..=37 => format!("Flower {}", f - 33),
        _ => format!("Season {}", f.saturating_sub(37)),
    }
}

/// A place in halves of a tile, and its layer.
pub type Place = (i32, i32, i32);
pub const PILES: [&str; 3] = ["Turtle", "Tower", "Small"];

pub fn places(pile: usize) -> Vec<Place> {
    let mut out = vec![];
    let mut block = |x: i32, y: i32, w: i32, h: i32, z: i32| out.extend((0..h).flat_map(|j| (0..w).map(move |i| (x + i * 2, y + j * 2, z))));
    match pile {
        0 => {
            for (y, (x, w)) in [(1, 12), (3, 8), (2, 10), (1, 12), (1, 12), (2, 10), (3, 8), (1, 12)].into_iter().enumerate() {
                block(x * 2, y as i32 * 2, w, 1, 0);
            }
            block(0, 7, 1, 1, 0);
            block(26, 7, 2, 1, 0);
            block(8, 2, 6, 6, 1);
            block(10, 4, 4, 4, 2);
            block(12, 6, 2, 2, 3);
            block(13, 7, 1, 1, 4);
        }
        1 => {
            block(0, 0, 8, 10, 0);
            block(2, 2, 6, 8, 1);
            block(4, 6, 4, 4, 2);
        }
        _ => {
            block(0, 0, 6, 8, 0);
            block(2, 3, 4, 5, 1);
            block(4, 6, 2, 2, 2);
        }
    }
    out
}
/// Whether a tile can be taken: nothing on it, and its left or right side open.
pub fn free(at: &[Place], there: &[bool], i: usize) -> bool {
    let (x, y, z) = at[i];
    let any = |f: &dyn Fn(&Place) -> bool| at.iter().zip(there).any(|(p, t)| *t && f(p));
    let beside = |dx: i32| any(&|p| p.2 == z && p.0 == x + dx && (p.1 - y).abs() < 2);
    there[i] && !any(&|p| p.2 == z + 1 && (p.0 - x).abs() < 2 && (p.1 - y).abs() < 2) && !(beside(-2) && beside(2))
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Table {
    pub pile: usize,
    /// The face of each place, also after it was taken.
    pub faces: Vec<u8>,
    pub there: Vec<bool>,
    pub taken: Vec<(usize, usize)>,
}

/// Lays pairs onto places so that they can be taken away again. None if it did not work out.
fn lay(at: &[Place], there: &[bool], pairs: &[(u8, u8)], rng: &mut Rng) -> Option<Vec<(usize, u8)>> {
    let mut there = there.to_vec();
    let mut out = vec![];
    for (a, b) in pairs {
        // As if they were taken now.
        let mut open: Vec<usize> = (0..at.len()).filter(|i| free(at, &there, *i)).collect();
        if open.len() < 2 {
            return None;
        }
        rng.shuffle(&mut open);
        out.extend([(open[0], *a), (open[1], *b)]);
        (there[open[0]], there[open[1]]) = (false, false);
    }
    Some(out)
}

impl Table {
    pub fn new(pile: usize, rng: &mut Rng) -> Table {
        let at = places(pile);
        let mut pairs: Vec<(u8, u8)> = (0..34).flat_map(|f| [(f, f); 2]).chain([(34, 35), (36, 37), (38, 39), (40, 41)]).collect();
        let there = vec![true; at.len()];
        loop {
            rng.shuffle(&mut pairs);
            if let Some(all) = lay(&at, &there, &pairs[..at.len() / 2], rng) {
                let mut faces = vec![0; at.len()];
                all.into_iter().for_each(|(i, f)| faces[i] = f);
                return Table { pile, faces, there, taken: vec![] };
            }
        }
    }
    pub fn whole(&self) -> bool {
        let n = if self.pile < PILES.len() { places(self.pile).len() } else { return false };
        let mut left = self.there.clone();
        self.faces.len() == n
            && left.len() == n
            && self.faces.iter().all(|f| *f < FACES)
            && self.taken.iter().all(|(a, b)| *a < n && *b < n && a != b && !std::mem::replace(&mut left[*a], true) && !std::mem::replace(&mut left[*b], true))
            && left.iter().all(|t| *t)
    }
    pub fn left(&self) -> usize {
        self.there.iter().filter(|t| **t).count()
    }
    pub fn won(&self) -> bool {
        self.left() == 0
    }
    pub fn open(&self) -> Vec<usize> {
        let at = places(self.pile);
        (0..at.len()).filter(|i| free(&at, &self.there, *i)).collect()
    }
    /// Two tiles that go together now.
    pub fn pairs(&self) -> Vec<(usize, usize)> {
        let o = self.open();
        let same = |a: usize, b: usize| class(self.faces[a]) == class(self.faces[b]);
        o.iter().enumerate().flat_map(|(k, a)| o[k + 1..].iter().filter(move |b| same(*a, **b)).map(|b| (*a, *b))).collect()
    }
    pub fn take(&mut self, a: usize, b: usize) -> bool {
        let ok = self.pairs().iter().any(|p| *p == (a, b) || *p == (b, a));
        if ok {
            (self.there[a], self.there[b]) = (false, false);
            self.taken.push((a, b));
        }
        ok
    }
    pub fn undo(&mut self) -> bool {
        let Some((a, b)) = self.taken.pop() else { return false };
        (self.there[a], self.there[b]) = (true, true);
        true
    }
    /// Lays the tiles that are left in another way that can be solved.
    /// False if there is none, such as with two tiles on top of each other.
    pub fn shuffle(&mut self, rng: &mut Rng) -> bool {
        let at = places(self.pile);
        let mut f: Vec<u8> = (0..at.len()).filter(|i| self.there[*i]).map(|i| self.faces[i]).collect();
        f.sort_by_key(|f| (class(*f), *f));
        let mut pairs: Vec<(u8, u8)> = f.chunks_exact(2).map(|c| (c[0], c[1])).collect();
        for _ in 0..200 {
            rng.shuffle(&mut pairs);
            if let Some(all) = lay(&at, &self.there, &pairs, rng) {
                all.into_iter().for_each(|(i, f)| self.faces[i] = f);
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
    fn piles_are_piles() {
        for (k, n) in [144, 144, 72].into_iter().enumerate() {
            let p = places(k);
            assert_eq!(p.len(), n);
            for (i, a) in p.iter().enumerate() {
                assert!(p[..i].iter().all(|b| a.2 != b.2 || (a.0 - b.0).abs() >= 2 || (a.1 - b.1).abs() >= 2), "{k} {a:?}");
                // Every quarter of a tile lies on something.
                let held = |x: i32, y: i32| p.iter().any(|b| b.2 == a.2 - 1 && (b.0..b.0 + 2).contains(&x) && (b.1..b.1 + 2).contains(&y));
                assert!(a.2 == 0 || [(0, 0), (1, 0), (0, 1), (1, 1)].iter().all(|d| held(a.0 + d.0, a.1 + d.1)), "{k} {a:?}");
            }
        }
    }
    #[test]
    fn only_open_tiles_can_be_taken() {
        let at = places(0);
        let all = vec![true; 144];
        let open: Vec<Place> = (0..144).filter(|i| free(&at, &all, *i)).map(|i| at[i]).collect();
        // The top, the wing on the left, the outer one on the right, and the ends of rows.
        assert!(open.contains(&(13, 7, 4)) && open.contains(&(0, 7, 0)) && open.contains(&(28, 7, 0)) && open.contains(&(2, 0, 0)));
        assert!(!open.contains(&(26, 7, 0)) && !open.contains(&(2, 6, 0)) && !open.contains(&(12, 6, 3)));
    }
    #[test]
    fn every_game_can_be_won() {
        let mut r = Rng::new(5);
        for pile in 0..3 {
            for _ in 0..10 {
                let at = places(pile);
                let there = vec![true; at.len()];
                let t = Table::new(pile, &mut r);
                assert!(t.whole());
                let count = |c: u8| t.faces.iter().filter(|f| class(**f) == c).count();
                assert!((0..36).all(|c| count(c) % 2 == 0 && (pile == 2 || count(c) == 4)));
                // The way it was laid is a way to take it all.
                let mut seed = Rng::new(9);
                let pairs = vec![(0, 0); at.len() / 2];
                let way = std::iter::repeat_with(|| lay(&at, &there, &pairs, &mut seed)).flatten().next().unwrap();
                let mut same = Table { faces: vec![0; at.len()], ..t.clone() };
                assert!(way.chunks(2).all(|c| same.take(c[0].0, c[1].0)) && same.won() && same.whole());
            }
        }
    }
    #[test]
    fn stuck_games_go_on_after_shuffling() {
        let mut r = Rng::new(11);
        let (mut stuck, mut won) = (0, 0);
        for _ in 0..12 {
            let mut t = Table::new(1, &mut r);
            while !t.won() {
                let p = t.pairs();
                if p.is_empty() {
                    stuck += 1;
                    let before = t.left();
                    if !t.shuffle(&mut r) {
                        break;
                    }
                    assert!(t.left() == before && !t.pairs().is_empty() && t.whole());
                    continue;
                }
                let (a, b) = p[r.below(p.len())];
                assert!(t.take(a, b));
            }
            won += t.won() as usize;
            let n = t.taken.len();
            assert!(n > 0 && t.undo() && t.whole() && t.taken.len() == n - 1);
        }
        assert!(stuck > 0 && won > 0, "{stuck} {won}");
        // Two tiles on top of each other can never be taken.
        let mut t = Table::new(0, &mut r);
        let at = places(0);
        t.there = at.iter().map(|p| *p == (13, 7, 4) || *p == (12, 6, 3)).collect();
        assert!(!t.shuffle(&mut r) && t.pairs().is_empty());
    }
}
