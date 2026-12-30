use std::collections::VecDeque;

pub const W: usize = 18;
pub const H: usize = 12;
pub const GOAL: i32 = 240;
pub const TOOLS: [Tile; 7] = [
    Tile::Road,
    Tile::Home,
    Tile::Shop,
    Tile::Works,
    Tile::Power,
    Tile::Park,
    Tile::Clear,
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tile {
    Clear,
    Road,
    Home,
    Shop,
    Works,
    Power,
    Park,
}

impl Tile {
    pub fn price(self) -> i32 {
        match self {
            Self::Clear => 0,
            Self::Road => 8,
            Self::Home => 20,
            Self::Shop => 32,
            Self::Works => 45,
            Self::Power => 90,
            Self::Park => 28,
        }
    }
}

pub fn river(x: usize, y: usize) -> bool {
    x == match y {
        0..=2 => 11,
        3..=7 => 10,
        _ => 9,
    } || matches!((x, y), (11, 3) | (9, 7))
}

pub fn neighbors(x: usize, y: usize) -> impl Iterator<Item = (usize, usize)> {
    [
        (x.wrapping_sub(1), y),
        (x + 1, y),
        (x, y.wrapping_sub(1)),
        (x, y + 1),
    ]
    .into_iter()
    .filter(|&(u, v)| u < W && v < H)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    Playing,
    Won,
    Lost,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct City {
    pub chartered: bool,
    pub tiles: [[Tile; W]; H],
    pub cash: i32,
    pub population: i32,
    pub date: u32,
    pub outcome: Outcome,
}

#[derive(Default, Debug, PartialEq, Eq)]
pub struct Stats {
    pub access: [[bool; W]; H],
    pub beds: i32,
    pub jobs: i32,
    pub retail: i32,
    pub leisure: i32,
    pub power: i32,
    pub demand: i32,
    pub capacity: i32,
    pub balance: i32,
}

impl City {
    pub fn new() -> Self {
        let mut tiles = [[Tile::Clear; W]; H];
        tiles[5][..=6].fill(Tile::Road);
        tiles[4][1..=2].fill(Tile::Home);
        tiles[6][1..=3].copy_from_slice(&[Tile::Power, Tile::Works, Tile::Shop]);
        Self {
            chartered: false,
            tiles,
            cash: 900,
            population: 32,
            date: 0,
            outcome: Outcome::Playing,
        }
    }

    pub fn quote(&self, x: usize, y: usize, t: Tile) -> Result<i32, &'static str> {
        if self.outcome != Outcome::Playing {
            return Err("RUN ENDED");
        }
        if x >= W || y >= H {
            return Err("OUTSIDE TOWN");
        }
        if (x, y) == (0, 5) {
            return Err("KEEP WEST GATE");
        }
        if t == Tile::Clear {
            return if self.tiles[y][x] == Tile::Clear {
                Err("EMPTY LAND")
            } else {
                Ok(0)
            };
        }
        if self.tiles[y][x] != Tile::Clear {
            return Err("CLEAR SITE FIRST");
        }
        let cost = if river(x, y) {
            if t != Tile::Road {
                return Err("BRIDGES ONLY");
            }
            40
        } else {
            t.price()
        };
        if cost > self.cash {
            return Err("NEED MORE CASH");
        }
        Ok(cost)
    }

    pub fn build(&mut self, x: usize, y: usize, t: Tile) -> Result<(), &'static str> {
        self.cash -= self.quote(x, y, t)?;
        self.tiles[y][x] = t;
        Ok(())
    }

    pub fn stats(&self) -> Stats {
        let mut s = Stats {
            leisure: 80,
            ..Stats::default()
        };
        let mut queue = VecDeque::from([(0, 5)]);
        s.access[5][0] = true;
        while let Some((x, y)) = queue.pop_front() {
            for (u, v) in neighbors(x, y) {
                if !s.access[v][u] {
                    s.access[v][u] = true;
                    if self.tiles[v][u] == Tile::Road {
                        queue.push_back((u, v));
                    }
                }
            }
        }
        let mut upkeep = 0;
        for (y, row) in self.tiles.iter().enumerate() {
            for (x, &t) in row.iter().enumerate() {
                upkeep += match t {
                    Tile::Road => 1,
                    Tile::Power => 8,
                    Tile::Park => 3,
                    _ => 0,
                };
                if !s.access[y][x] {
                    continue;
                }
                match t {
                    Tile::Home => s.beds += 24,
                    Tile::Shop => {
                        s.jobs += 20;
                        s.retail += 80;
                    }
                    Tile::Works => s.jobs += 40,
                    Tile::Park => s.leisure += 80,
                    Tile::Power => s.power += 12,
                    _ => {}
                }
                if matches!(t, Tile::Home | Tile::Shop | Tile::Works) {
                    s.demand += 1;
                }
            }
        }
        let limit = s.beds.min(s.jobs).min(s.retail).min(s.leisure);
        s.capacity = limit * s.power.min(s.demand) / s.demand.max(1);
        s.balance = self.population.min(s.capacity) / 2 - upkeep;
        s
    }

    pub fn month(&mut self) {
        if self.outcome != Outcome::Playing {
            return;
        }
        let s = self.stats();
        self.date += 1;
        self.cash = self.cash.saturating_add(s.balance);
        self.population += (s.capacity - self.population).clamp(-12, 12);
        if self.cash < 0 {
            self.outcome = Outcome::Lost;
        } else if !self.chartered && self.population >= GOAL && s.capacity >= GOAL && s.balance >= 0
        {
            self.chartered = true;
            self.outcome = Outcome::Won;
        }
    }

    pub fn demo(&mut self) -> Result<(), &'static str> {
        for x in 7..=15 {
            self.build(x, 5, Tile::Road)?;
        }
        for y in [2, 3, 4, 6, 7, 8, 9] {
            self.build(4, y, Tile::Road)?;
        }
        for x in [1, 2, 3, 5, 6, 7] {
            self.build(x, 2, Tile::Road)?;
        }
        for x in [1, 2, 3, 5, 6, 7] {
            self.build(x, 1, Tile::Home)?;
        }
        for x in [3, 5] {
            self.build(x, 4, Tile::Home)?;
        }
        for (x, y, t) in [
            (3, 3, Tile::Shop),
            (6, 4, Tile::Shop),
            (5, 3, Tile::Park),
            (3, 8, Tile::Park),
            (11, 6, Tile::Power),
            (12, 6, Tile::Works),
            (13, 6, Tile::Works),
            (14, 6, Tile::Works),
            (15, 6, Tile::Works),
        ] {
            self.build(x, y, t)?;
        }
        for _ in 0..18 {
            self.month();
        }
        Ok(())
    }
}
