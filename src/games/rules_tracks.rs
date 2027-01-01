//! The tracks of the race: those that come with it, and those that the player makes.

use super::rules_race::{ROOM, Track};
use serde::{Deserialize, Serialize};
use std::borrow::Cow;

/// The names of the biomes. The first six are those of the rolling rock.
pub const BIOMES: [&str; 12] = ["Meadow", "Autumn forest", "Desert", "Snow", "Jungle", "Volcano", "Cherry blossom", "Savanna", "Night", "Red planet", "Swamp", "Beach"];
/// How well the tyres hold in each of them.
const GRIP: [f32; 12] = [1.0, 1.0, 0.92, 0.66, 1.0, 0.95, 1.0, 0.95, 1.0, 0.82, 0.85, 0.92];

#[derive(Clone, Debug)]
pub struct Level {
    pub name: Cow<'static, str>,
    pub biome: usize,
    /// Half of the width of the road.
    pub half: f32,
    /// How high its hills are, and how well the tyres hold.
    pub hills: f32,
    pub grip: f32,
    /// In tens of metres, round and round. The start is at the first one, towards the second.
    pub way: Cow<'static, [(f32, f32)]>,
    /// Where the ramps are, as parts of the whole way. Without this, they go where the road is straight.
    pub ramps: Option<Vec<f32>>,
    /// The same for the strips that give a boost.
    pub pads: Option<Vec<f32>>,
}
impl Level {
    /// The same track the other way round.
    pub fn back(&self) -> Level {
        let mut way = self.way.to_vec();
        way[1..].reverse();
        let turn = |v: &Option<Vec<f32>>| v.as_ref().map(|v| v.iter().rev().map(|r| (1.0 - r).rem_euclid(1.0)).collect());
        Level { way: way.into(), ramps: turn(&self.ramps), pads: turn(&self.pads), ..self.clone() }
    }
}
const fn level(name: &'static str, biome: usize, half: f32, hills: f32, grip: f32, way: &'static [(f32, f32)]) -> Level {
    Level { name: Cow::Borrowed(name), biome, half, hills, grip, way: Cow::Borrowed(way), ramps: None, pads: None }
}
/// Best times are kept under the number of a track, so new ones go to the end.
pub static LEVELS: [Level; 16] = [
    level("Green ring", 0, 7.5, 5.0, 1.0, &[(0.0, 0.0), (0.0, 12.0), (4.0, 20.0), (12.0, 22.0), (19.0, 17.0), (18.0, 9.0), (22.0, 2.0), (17.0, -6.0), (7.0, -9.0), (1.0, -7.0)]),
    level("Golden woods", 1, 7.0, 8.0, 1.0, &[(0.0, 0.0), (0.0, 10.0), (-5.0, 17.0), (-1.0, 25.0), (9.0, 24.0), (12.0, 16.0), (19.0, 14.0), (24.0, 6.0), (20.0, -4.0), (11.0, -5.0), (3.0, -8.0)]),
    level("Dune run", 2, 8.0, 11.0, 0.9, &[(0.0, 0.0), (0.0, 14.0), (7.0, 22.0), (18.0, 20.0), (21.0, 11.0), (30.0, 9.0), (36.0, 1.0), (31.0, -9.0), (20.0, -8.0), (12.0, -13.0), (3.0, -10.0)]),
    level("Frozen bay", 3, 8.0, 5.0, 0.62, &[(0.0, 0.0), (0.0, 11.0), (6.0, 17.0), (13.0, 13.0), (20.0, 17.0), (28.0, 13.0), (27.0, 3.0), (18.0, 1.0), (17.0, -8.0), (8.0, -12.0), (1.0, -8.0)]),
    level("Palm coast", 4, 7.0, 7.0, 1.0, &[(0.0, 0.0), (0.0, 9.0), (-6.0, 15.0), (-4.0, 24.0), (5.0, 26.0), (9.0, 18.0), (16.0, 18.0), (20.0, 26.0), (29.0, 24.0), (30.0, 14.0), (22.0, 9.0), (24.0, 0.0), (16.0, -7.0), (5.0, -8.0)]),
    level("Lava fields", 5, 7.0, 9.0, 0.95, &[(0.0, 0.0), (0.0, 13.0), (8.0, 15.0), (10.0, 24.0), (19.0, 27.0), (26.0, 20.0), (20.0, 12.0), (25.0, 4.0), (21.0, -6.0), (12.0, -2.0), (6.0, -9.0)]),
    level("Hairpin hill", 0, 7.0, 12.0, 1.0, &[(0.0, 0.0), (0.0, 16.0), (5.0, 22.0), (10.0, 16.0), (10.0, 5.0), (15.0, -1.0), (20.0, 5.0), (20.0, 16.0), (25.0, 22.0), (30.0, 16.0), (30.0, -2.0), (24.0, -11.0), (10.0, -11.0), (2.0, -8.0)]),
    level("Canyon", 2, 6.5, 14.0, 0.95, &[(0.0, 0.0), (0.0, 12.0), (-8.0, 16.0), (-10.0, 25.0), (-2.0, 30.0), (8.0, 27.0), (12.0, 19.0), (21.0, 22.0), (29.0, 17.0), (26.0, 8.0), (16.0, 7.0), (14.0, -2.0), (21.0, -9.0), (14.0, -16.0), (4.0, -11.0)]),
    level("Snow pass", 3, 7.0, 15.0, 0.68, &[(0.0, 0.0), (0.0, 15.0), (7.0, 21.0), (5.0, 31.0), (14.0, 35.0), (21.0, 28.0), (16.0, 19.0), (24.0, 13.0), (33.0, 17.0), (38.0, 8.0), (30.0, 1.0), (20.0, 3.0), (13.0, -4.0), (6.0, -10.0)]),
    level("Grand tour", 1, 7.0, 12.0, 1.0, &[(0.0, 0.0), (0.0, 18.0), (-8.0, 24.0), (-6.0, 34.0), (5.0, 36.0), (10.0, 28.0), (19.0, 29.0), (24.0, 37.0), (34.0, 35.0), (35.0, 25.0), (26.0, 19.0), (30.0, 10.0), (40.0, 7.0), (40.0, -4.0), (30.0, -9.0), (20.0, -4.0), (12.0, -12.0), (3.0, -11.0)]),
    level("Cherry lane", 6, 7.0, 8.0, 1.0, &[(0.0, 0.0), (0.0, 13.0), (6.0, 20.0), (15.0, 18.0), (17.0, 9.0), (25.0, 5.0), (25.0, -5.0), (14.0, -8.0), (4.0, -8.0)]),
    level("Savanna sprint", 7, 8.5, 6.0, 0.95, &[(0.0, 0.0), (0.0, 20.0), (6.0, 30.0), (17.0, 31.0), (24.0, 24.0), (22.0, 14.0), (28.0, 5.0), (26.0, -7.0), (14.0, -11.0), (3.0, -9.0)]),
    level("Moonlight", 8, 7.5, 7.0, 1.0, &[(0.0, 0.0), (0.0, 12.0), (-7.0, 17.0), (-7.0, 26.0), (2.0, 30.0), (10.0, 25.0), (12.0, 15.0), (21.0, 13.0), (25.0, 4.0), (19.0, -5.0), (9.0, -6.0), (2.0, -7.0)]),
    level("Red planet", 9, 8.0, 15.0, 0.82, &[(0.0, 0.0), (0.0, 15.0), (8.0, 21.0), (6.0, 31.0), (16.0, 36.0), (26.0, 31.0), (24.0, 20.0), (33.0, 14.0), (32.0, 2.0), (21.0, -3.0), (14.0, -11.0), (3.0, -9.0)]),
    level("Misty swamp", 10, 7.0, 4.0, 0.85, &[(0.0, 0.0), (0.0, 10.0), (7.0, 15.0), (15.0, 11.0), (22.0, 16.0), (30.0, 12.0), (29.0, 2.0), (21.0, -2.0), (22.0, -11.0), (12.0, -14.0), (3.0, -9.0)]),
    level("Sunset beach", 11, 8.0, 5.0, 0.92, &[(0.0, 0.0), (0.0, 22.0), (5.0, 30.0), (13.0, 27.0), (13.0, 15.0), (20.0, 9.0), (28.0, 13.0), (35.0, 7.0), (33.0, -5.0), (22.0, -9.0), (10.0, -8.0), (3.0, -7.0)]),
];

/// Four tracks in a row, for points.
pub const CUPS: [&str; 4] = ["Sunrise cup", "Thunder cup", "Summit cup", "Moon cup"];

/// A track that the player has made.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct OwnMap {
    /// Its times are kept under this number, which no other track gets.
    pub id: u32,
    pub name: String,
    pub biome: usize,
    pub half: f32,
    pub hills: f32,
    pub way: Vec<(f32, f32)>,
    pub ramps: Vec<f32>,
    pub boosts: Vec<f32>,
}
impl Default for OwnMap {
    fn default() -> OwnMap {
        let way = vec![(-10.0, -6.0), (-10.0, 6.0), (-3.0, 13.0), (7.0, 11.0), (11.0, 1.0), (5.0, -10.0), (-5.0, -13.0)];
        OwnMap { id: 0, name: "My track".into(), biome: 0, half: 7.0, hills: 6.0, way, ramps: vec![], boosts: vec![] }
    }
}
/// So far from the middle a point can be, in tens of metres.
pub const EDGE: f32 = 28.0;
pub const POINTS: std::ops::RangeInclusive<usize> = 4..=40;
impl OwnMap {
    /// Whether all in it makes sense, for maps from a file.
    pub fn whole(&self) -> bool {
        POINTS.contains(&self.way.len())
            && self.way.iter().all(|(x, z)| x.abs() <= EDGE && z.abs() <= EDGE)
            && self.biome < BIOMES.len()
            && (5.0..=10.0).contains(&self.half)
            && (0.0..=16.0).contains(&self.hills)
            && [&self.ramps, &self.boosts].iter().all(|v| v.len() <= 30 && v.iter().all(|r| (0.0..1.0).contains(r)))
            && self.name.chars().count() <= 40
    }
    pub fn level(&self) -> Level {
        Level { name: self.name.clone().into(), biome: self.biome, half: self.half, hills: self.hills, grip: GRIP[self.biome], way: self.way.clone().into(), ramps: Some(self.ramps.clone()), pads: Some(self.boosts.clone()) }
    }
    /// The points of the road that are too sharp or too close to another part, and what is wrong in words.
    pub fn trouble(&self, t: &Track) -> (Vec<usize>, Option<&'static str>) {
        let n = t.at.len();
        let sharp: Vec<usize> = (0..n).filter(|i| t.bend[*i].abs() * (self.half + ROOM - 0.5) > 1.0).collect();
        let room = ((self.half + ROOM) * 2.0 + 1.0).powi(2);
        let apart = (room.sqrt() * 1.7 / t.gap) as usize;
        let close: Vec<usize> = (0..n)
            .filter(|i| {
                (apart..n.saturating_sub(apart)).step_by(2).any(|k| {
                    let (a, b) = (t.at[*i], t.at[(i + k) % n]);
                    (a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) < room
                })
            })
            .collect();
        let said = if !close.is_empty() {
            Some("The road comes too close to itself. Move the red parts away from each other.")
        } else if !sharp.is_empty() {
            Some("A curve is too sharp. Make the red part wider.")
        } else if t.long() < 300.0 {
            Some("The track is too short. Move the points apart.")
        } else {
            None
        };
        ([close, sharp].concat(), said)
    }
}
