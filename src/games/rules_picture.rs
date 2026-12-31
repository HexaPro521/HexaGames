//! Picture puzzles (nonograms): numbers beside each line say how long its runs of filled squares are.

use crate::rng::Rng;
use serde::{Deserialize, Serialize};

pub const FULL: u8 = 1;
pub const CROSS: u8 = 2;

/// The lengths of the runs in a line.
pub fn runs(line: impl Iterator<Item = bool>) -> Vec<usize> {
    let mut out = vec![];
    let mut n = 0;
    for on in line.chain([false]) {
        if on {
            n += 1;
        } else if n > 0 {
            out.push(n);
            n = 0;
        }
    }
    out
}

/// What is certain about a line whose squares are open (0), full or empty. None if nothing fits.
pub fn certain(line: &[u8], runs: &[usize]) -> Option<Vec<u8>> {
    let (n, m) = (line.len(), runs.len());
    let fits = |s: usize, l: usize| s + l <= n && line[s..s + l].iter().all(|c| *c != CROSS);
    // Whether the first `i` squares can hold the first `k` runs, and the rest the others.
    let mut pre = vec![vec![false; m + 1]; n + 1];
    let mut suf = vec![vec![false; m + 1]; n + 1];
    pre[0][0] = true;
    for i in 1..=n {
        for k in 0..=m {
            let empty = line[i - 1] != FULL && pre[i - 1][k];
            let run = k > 0 && i >= runs[k - 1] && {
                let s = i - runs[k - 1];
                fits(s, runs[k - 1]) && if s == 0 { k == 1 } else { line[s - 1] != FULL && pre[s - 1][k - 1] }
            };
            pre[i][k] = empty || run;
        }
    }
    suf[n][m] = true;
    for i in (0..n).rev() {
        for k in 0..=m {
            let empty = line[i] != FULL && suf[i + 1][k];
            let run = k < m && fits(i, runs[k]) && {
                let e = i + runs[k];
                if e == n { k + 1 == m } else { line[e] != FULL && suf[e + 1][k + 1] }
            };
            suf[i][k] = empty || run;
        }
    }
    if !pre[n][m] {
        return None;
    }
    let mut can = vec![(false, false); n];
    for (i, c) in can.iter_mut().enumerate() {
        c.0 = line[i] != FULL && (0..=m).any(|k| pre[i][k] && suf[i + 1][k]);
    }
    for (k, &l) in runs.iter().enumerate() {
        for s in 0..=n.saturating_sub(l) {
            let before = if s == 0 { k == 0 } else { line[s - 1] != FULL && pre[s - 1][k] };
            let e = s + l;
            let after = if e == n { k + 1 == m } else { line.get(e).is_some_and(|c| *c != FULL) && suf[e + 1][k + 1] };
            if before && after && fits(s, l) {
                can[s..e].iter_mut().for_each(|c| c.1 = true);
            }
        }
    }
    can.iter().map(|c| match c { (true, true) => Some(0), (false, true) => Some(FULL), (true, false) => Some(CROSS), _ => None }).collect()
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Picture {
    pub n: usize,
    pub answer: Vec<bool>,
    pub marks: Vec<u8>,
}

impl Picture {
    pub fn row(&self, y: usize) -> impl Iterator<Item = usize> + use<> {
        let n = self.n;
        (0..n).map(move |x| y * n + x)
    }
    pub fn column(&self, x: usize) -> impl Iterator<Item = usize> + use<> {
        let n = self.n;
        (0..n).map(move |y| y * n + x)
    }
    /// All rows, then all columns.
    pub fn line(&self, i: usize) -> Vec<usize> {
        if i < self.n { self.row(i).collect() } else { self.column(i - self.n).collect() }
    }
    pub fn clues(&self, i: usize) -> Vec<usize> {
        runs(self.line(i).into_iter().map(|c| self.answer[c]))
    }
    /// Whether the numbers of a line are fulfilled.
    pub fn done(&self, i: usize) -> bool {
        runs(self.line(i).into_iter().map(|c| self.marks[c] == FULL)) == self.clues(i)
    }
    pub fn won(&self) -> bool {
        (0..self.n * 2).all(|i| self.done(i))
    }
    pub fn whole(&self) -> bool {
        matches!(self.n, 5 | 10 | 15) && self.answer.len() == self.n * self.n && self.marks.len() == self.answer.len()
    }
    /// As far as one gets by looking at one line at a time, which is how people solve them.
    pub fn solve(&self) -> Vec<u8> {
        let mut now = vec![0u8; self.answer.len()];
        let clues: Vec<_> = (0..self.n * 2).map(|i| (self.line(i), self.clues(i))).collect();
        loop {
            let mut new = false;
            for (cells, clue) in &clues {
                let line: Vec<u8> = cells.iter().map(|c| now[*c]).collect();
                let Some(sure) = certain(&line, clue) else { return now };
                for (c, s) in cells.iter().zip(sure) {
                    new |= now[*c] != s;
                    now[*c] = s;
                }
            }
            if !new {
                return now;
            }
        }
    }
    /// A new puzzle that can be solved without guessing, and so has one solution.
    pub fn new(n: usize, rng: &mut Rng) -> Picture {
        for _ in 0..4000 {
            let mut a = vec![false; n * n];
            // The same on both sides, so that it looks like something.
            for y in 0..n {
                for x in 0..n.div_ceil(2) {
                    let on = rng.below(100) < 56;
                    (a[y * n + x], a[y * n + n - 1 - x]) = (on, on);
                }
            }
            // Squares do as most of their neighbours do.
            let b = a.clone();
            for y in 0..n {
                for x in 0..n {
                    let near = |dx: isize, dy: isize| {
                        let (x, y) = (x as isize + dx, y as isize + dy);
                        x >= 0 && y >= 0 && x < n as isize && y < n as isize && b[y as usize * n + x as usize]
                    };
                    let k = [(-1, 0), (1, 0), (0, -1), (0, 1)].into_iter().filter(|d| near(d.0, d.1)).count();
                    a[y * n + x] = if k >= 3 { true } else if k == 0 { false } else { b[y * n + x] };
                }
            }
            let p = Picture { n, marks: vec![0; n * n], answer: a };
            let full = p.answer.iter().filter(|a| **a).count() * 100 / (n * n);
            let lines = (0..n * 2).all(|i| !p.clues(i).is_empty());
            if (35..80).contains(&full) && lines && p.solve().iter().all(|c| *c != 0) {
                return p;
            }
        }
        // A frame can always be solved.
        let answer = (0..n * n).map(|i| i % n == 0 || i % n == n - 1 || i / n == 0 || i / n == n - 1).collect();
        Picture { n, marks: vec![0; n * n], answer }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_line_tells_what_is_certain() {
        assert_eq!(runs([true, true, false, true].into_iter()), [2, 1]);
        assert_eq!(certain(&[0; 5], &[4]).unwrap(), [0, 1, 1, 1, 0]);
        assert_eq!(certain(&[0; 5], &[]).unwrap(), [2; 5]);
        assert_eq!(certain(&[0; 5], &[2, 2]).unwrap(), [1, 1, 2, 1, 1]);
        assert_eq!(certain(&[1, 0, 0, 0, 0], &[2]).unwrap(), [1, 1, 2, 2, 2]);
        assert_eq!(certain(&[2, 0, 2, 0, 0], &[2]).unwrap(), [2, 2, 2, 1, 1]);
        assert_eq!(certain(&[1, 0, 1], &[1]), None);
        assert_eq!(certain(&[0; 3], &[2, 2]), None);
    }
    /// Against trying every way to fill the line.
    #[test]
    fn certain_is_right_for_every_line() {
        for n in 1..=7usize {
            for code in 0..3usize.pow(n as u32) {
                let line: Vec<u8> = (0..n).map(|i| (code / 3usize.pow(i as u32) % 3) as u8).collect();
                let bits = |b: usize| (0..n).map(move |i| b >> i & 1 == 1);
                for want in [vec![], vec![1], vec![2], vec![1, 1], vec![2, 1], vec![1, 2, 1]] {
                    let all: Vec<usize> = (0..1 << n).filter(|b| runs(bits(*b)) == want && bits(*b).zip(&line).all(|(b, l)| *l == 0 || b == (*l == FULL))).collect();
                    let sure = (!all.is_empty()).then(|| {
                        (0..n).map(|i| match (all.iter().any(|b| b >> i & 1 == 1), all.iter().any(|b| b >> i & 1 == 0)) { (true, true) => 0, (true, _) => FULL, _ => CROSS }).collect::<Vec<u8>>()
                    });
                    assert_eq!(certain(&line, &want), sure, "{line:?} {want:?}");
                }
            }
        }
    }
    #[test]
    fn puzzles_can_be_solved() {
        let mut r = Rng::new(3);
        for n in [5, 10, 15] {
            for _ in 0..8 {
                let mut p = Picture::new(n, &mut r);
                assert!(p.whole() && !p.won());
                let s = p.solve();
                assert!(s.iter().zip(&p.answer).all(|(s, a)| (*s == FULL) == *a), "{n}");
                // Not the way out for the case that none was found.
                let frame = |i: usize| i % n == 0 || i % n == n - 1 || i / n == 0 || i / n == n - 1;
                assert!((0..n * n).any(|i| p.answer[i] != frame(i)), "{n}");
                p.marks = s;
                assert!(p.won());
            }
        }
    }
}
