//! The rules of three small puzzles: lamps, sliding tiles and coloured water in tubes.

use crate::rng::Rng;
use serde::{Deserialize, Serialize};
use std::collections::HashSet;

/// A press switches a lamp and its neighbours. All have to go out.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Lamps {
    pub n: usize,
    pub on: Vec<bool>,
    /// Pressing these, in any order, solves it.
    pub todo: Vec<bool>,
    pub moves: u32,
}
impl Lamps {
    pub fn new(rng: &mut Rng, n: usize) -> Lamps {
        let mut l = Lamps { n, on: vec![false; n * n], todo: vec![false; n * n], moves: 0 };
        while l.on.iter().filter(|o| **o).count() < n {
            let mut all: Vec<usize> = (0..n * n).collect();
            rng.shuffle(&mut all);
            all.into_iter().take(n + rng.below(n)).for_each(|i| l.press(i));
        }
        l.moves = 0;
        l
    }
    pub fn press(&mut self, i: usize) {
        let (n, x, y) = (self.n, i % self.n, i / self.n);
        let mut flip = |i: usize| self.on[i] = !self.on[i];
        flip(i);
        if x > 0 { flip(i - 1) }
        if x + 1 < n { flip(i + 1) }
        if y > 0 { flip(i - n) }
        if y + 1 < n { flip(i + n) }
        self.todo[i] = !self.todo[i];
        self.moves += 1;
    }
    pub fn done(&self) -> bool {
        self.on.iter().all(|o| !o)
    }
    pub fn hint(&self) -> Option<usize> {
        self.todo.iter().position(|t| *t)
    }
    pub fn whole(&self) -> bool {
        (3..=9).contains(&self.n) && self.on.len() == self.n * self.n && self.todo.len() == self.on.len()
    }
}

/// Numbered tiles around one hole, which is 0.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Sliding {
    pub n: usize,
    pub cells: Vec<u8>,
    pub moves: u32,
}
impl Sliding {
    pub fn new(rng: &mut Rng, n: usize) -> Sliding {
        let mut s = Sliding { n, cells: (1..(n * n) as u8).chain([0]).collect(), moves: 0 };
        // Only moves that are allowed, so that there is always a way back.
        let mut last = usize::MAX;
        for _ in 0..n * n * 40 {
            let h = s.hole();
            let ways: Vec<usize> = (0..n * n).filter(|&i| i != last && s.near(i, h)).collect();
            last = h;
            s.cells.swap(h, ways[rng.below(ways.len())]);
        }
        if s.done() { Sliding::new(rng, n) } else { s }
    }
    pub fn hole(&self) -> usize {
        self.cells.iter().position(|c| *c == 0).unwrap_or(0)
    }
    fn near(&self, a: usize, b: usize) -> bool {
        (a % self.n).abs_diff(b % self.n) + (a / self.n).abs_diff(b / self.n) == 1
    }
    /// Pushes the tile, and all between it and the hole. Empty if it is not in line with the hole.
    pub fn push(&mut self, i: usize) -> bool {
        let (n, h) = (self.n, self.hole());
        if i == h || i >= n * n || i % n != h % n && i / n != h / n {
            return false;
        }
        let step = if i / n == h / n { 1 } else { n };
        let mut at = h;
        while at != i {
            let next = if i > at { at + step } else { at - step };
            self.cells.swap(at, next);
            at = next;
        }
        self.moves += 1;
        true
    }
    pub fn done(&self) -> bool {
        self.cells.iter().enumerate().all(|(i, c)| *c as usize == (i + 1) % (self.n * self.n))
    }
    pub fn whole(&self) -> bool {
        let mut c = self.cells.clone();
        c.sort_unstable();
        (3..=5).contains(&self.n) && c == (0..(self.n * self.n) as u8).collect::<Vec<_>>()
    }
}

/// How much a tube holds.
pub const FULL: usize = 4;
/// Water can be poured onto its own colour or into an empty tube.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Tubes {
    /// From the bottom up.
    pub tubes: Vec<Vec<u8>>,
    pub moves: u32,
}
impl Tubes {
    pub fn new(rng: &mut Rng, colours: usize) -> Tubes {
        loop {
            let mut all: Vec<u8> = (0..colours as u8).flat_map(|c| [c; FULL]).collect();
            rng.shuffle(&mut all);
            let t = Tubes { tubes: all.chunks(FULL).map(<[u8]>::to_vec).chain([vec![], vec![]]).collect(), moves: 0 };
            // Almost all can be solved; the others are dealt again.
            if !t.done() && t.way(20_000).is_some() {
                return t;
            }
        }
    }
    /// How much would go from one to the other.
    pub fn flows(&self, a: usize, b: usize) -> usize {
        let (Some(from), Some(to)) = (self.tubes.get(a), self.tubes.get(b)) else { return 0 };
        let Some(c) = from.last() else { return 0 };
        if a == b || to.last().is_some_and(|t| t != c) {
            return 0;
        }
        from.iter().rev().take_while(|x| *x == c).count().min(FULL - to.len())
    }
    pub fn pour(&mut self, a: usize, b: usize) -> bool {
        let n = self.flows(a, b);
        for _ in 0..n {
            let c = self.tubes[a].pop().unwrap_or(0);
            self.tubes[b].push(c);
        }
        self.moves += (n > 0) as u32;
        n > 0
    }
    pub fn ready(t: &[u8]) -> bool {
        t.len() == FULL && t.iter().all(|c| *c == t[0])
    }
    pub fn done(&self) -> bool {
        self.tubes.iter().all(|t| t.is_empty() || Self::ready(t))
    }
    fn ways(&self) -> Vec<(usize, usize)> {
        let n = self.tubes.len();
        let empty = self.tubes.iter().position(Vec::is_empty);
        let mut v: Vec<(usize, usize)> = (0..n).filter(|a| !Self::ready(&self.tubes[*a])).flat_map(|a| (0..n).map(move |b| (a, b))).filter(|&(a, b)| {
            // Into one empty tube only, and never a tube of a single colour, which would change nothing.
            self.flows(a, b) > 0 && (!self.tubes[b].is_empty() || Some(b) == empty && self.tubes[a].iter().any(|c| *c != self.tubes[a][0]))
        }).collect();
        v.sort_by_key(|&(_, b)| self.tubes[b].is_empty());
        v
    }
    pub fn stuck(&self) -> bool {
        !self.done() && self.ways().is_empty()
    }
    /// The pours that solve it. None: there is no way, or it was not found within so many positions.
    pub fn way(&self, most: usize) -> Option<Vec<(usize, usize)>> {
        let mut seen = HashSet::new();
        // Each position with the pours that are still to be tried.
        let mut path: Vec<(Tubes, Vec<(usize, usize)>, (usize, usize))> = vec![(self.clone(), self.ways(), (0, 0))];
        while let Some((now, ways, _)) = path.last_mut() {
            if now.done() {
                return Some(path.iter().skip(1).map(|p| p.2).collect());
            }
            if ways.is_empty() {
                path.pop();
                continue;
            }
            let (a, b) = ways.remove(0);
            let mut next = now.clone();
            next.pour(a, b);
            // The order of the tubes does not matter.
            let mut k = next.tubes.clone();
            k.sort_unstable();
            if seen.insert(k) {
                if seen.len() > most {
                    return None;
                }
                let w = next.ways();
                path.push((next, w, (a, b)));
            }
        }
        None
    }
    pub fn whole(&self) -> bool {
        let n = self.tubes.len();
        let count = |c: u8| self.tubes.iter().flatten().filter(|x| **x == c).count();
        (5..=14).contains(&n) && self.tubes.iter().all(|t| t.len() <= FULL && t.iter().all(|c| (*c as usize) < n - 2)) && (0..n as u8 - 2).all(|c| count(c) == FULL)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lamps_go_out_with_the_hints() {
        for seed in 0..60 {
            let n = 4 + seed as usize % 4;
            let mut l = Lamps::new(&mut Rng::new(seed), n);
            assert!(!l.done() && l.whole() && l.moves == 0);
            l.press(seed as usize % (n * n));
            while let Some(i) = l.hint() {
                l.press(i);
            }
            assert!(l.done());
        }
        let mut l = Lamps { n: 3, on: vec![false; 9], todo: vec![false; 9], moves: 0 };
        l.press(0);
        assert_eq!(l.on, [true, true, false, true, false, false, false, false, false]);
    }
    #[test]
    fn tiles_slide_in_rows() {
        let mut s = Sliding { n: 3, cells: vec![1, 2, 3, 4, 5, 6, 7, 8, 0], moves: 0 };
        assert!(s.done() && !s.push(0) && !s.push(8) && s.push(6));
        assert_eq!(s.cells, [1, 2, 3, 4, 5, 6, 0, 7, 8]);
        assert!(s.push(0) && s.cells == [0, 2, 3, 1, 5, 6, 4, 7, 8] && s.moves == 2);
        assert!(s.push(6) && s.push(8) && s.done());
        for seed in 0..30 {
            let s = Sliding::new(&mut Rng::new(seed), 3 + seed as usize % 3);
            assert!(s.whole() && !s.done());
        }
        assert!(!Sliding { n: 3, cells: vec![1; 9], moves: 0 }.whole());
    }
    #[test]
    fn water_finds_its_way() {
        for seed in 0..40 {
            let mut t = Tubes::new(&mut Rng::new(seed), 4 + seed as usize % 9);
            assert!(t.whole());
            for (a, b) in t.way(20_000).unwrap() {
                assert!(t.pour(a, b));
            }
            assert!(t.done() && t.whole());
        }
        let mut t = Tubes { tubes: vec![vec![0, 1, 1], vec![1, 1, 1], vec![], vec![0, 0, 0], vec![2; 4]], moves: 0 };
        assert!(!t.pour(0, 3) && t.flows(0, 1) == 1 && t.pour(0, 1) && t.tubes[0] == [0, 1] && !t.pour(2, 0));
        let stuck = Tubes { tubes: vec![vec![0, 1, 0, 1], vec![1, 0, 1, 0]], moves: 0 };
        assert!(stuck.stuck() && stuck.way(100).is_none());
    }
}
