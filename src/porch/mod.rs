//! The porch and everything that happens on it. Nothing here draws.
//!
//! The picture is `HEIGHT` units high and as wide as the screen's shape asks. Things on the ground
//! are placed by where their feet are, so that a larger `y` is nearer.

mod actors;
mod kitten;
mod paint;
mod visitors;

pub use kitten::{Act, Goal, Kitten, PERCH};
pub use paint::Painter;
pub use visitors::{Person, Who};

pub const HEIGHT: f32 = 1000.0;
/// Where the porch floor begins, and where the sidewalk's walkers put their feet.
pub const FLOOR: f32 = 720.0;
pub const SIDEWALK: f32 = 592.0;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Point {
    pub x: f32,
    pub y: f32,
}

pub fn point(x: f32, y: f32) -> Point {
    Point { x, y }
}

impl Point {
    pub fn distance(self, to: Point) -> f32 {
        (to.x - self.x).hypot(to.y - self.y)
    }

    /// Moves toward `to` by at most `step`. True once there.
    pub fn approach(&mut self, to: Point, step: f32) -> bool {
        let far = self.distance(to);
        if far <= step {
            *self = to;
            return true;
        }
        self.x += (to.x - self.x) / far * step;
        self.y += (to.y - self.y) / far * step;
        false
    }
}

/// A small random number generator (xorshift).
pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Self {
        Self(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1)
    }

    /// From 0 up to 1.
    pub fn unit(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 40) as f32 / (1u64 << 24) as f32
    }

    pub fn range(&mut self, low: f32, high: f32) -> f32 {
        low + (high - low) * self.unit()
    }

    pub fn chance(&mut self, odds: f32) -> bool {
        self.unit() < odds
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Coat {
    Orange,
    Gray,
    Black,
    Calico,
}

pub const COATS: [Coat; 4] = [Coat::Orange, Coat::Gray, Coat::Black, Coat::Calico];

/// What the settings ask of the porch.
#[derive(Debug, Clone, Copy)]
pub struct Rules {
    /// How busy the kitten is: 1 is usual.
    pub playfulness: f32,
    /// How often people come by: 0 is never, 1 is usual.
    pub visitors: f32,
    /// None picks one at random.
    pub coat: Option<Coat>,
    /// The hour to hold the sky at. None follows the clock.
    pub hour: Option<f32>,
}

/// The time of year and of day.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Clock {
    /// 1 to 12.
    pub month: u16,
    /// 0 up to 24.
    pub hour: f32,
}

impl Clock {
    /// 0 in full daylight, 1 at night, between them at dawn and dusk.
    pub fn night(self) -> f32 {
        let morning = ((7.0 - self.hour) / 1.5).clamp(0.0, 1.0);
        let evening = ((self.hour - 18.0) / 2.0).clamp(0.0, 1.0);
        morning.max(evening)
    }

    pub fn winter(self) -> bool {
        matches!(self.month, 12 | 1 | 2)
    }

    pub fn autumn(self) -> bool {
        matches!(self.month, 9..=11)
    }

    pub fn summer(self) -> bool {
        matches!(self.month, 6..=8)
    }
}

/// Where the fixed things are, worked out from the picture's width.
#[derive(Debug, Clone, Copy)]
pub struct Layout {
    pub width: f32,
    /// The right hand edge of the house wall.
    pub wall: f32,
    pub door: f32,
    /// The middle of the steps.
    pub steps: f32,
    pub bench: Point,
    pub basket: Point,
    pub pot: Point,
    pub carton: Point,
    /// Where the paper bag is left.
    pub bag: Point,
    pub mat: Point,
    /// Where the wind chime hangs from.
    pub chime: f32,
}

impl Layout {
    pub fn new(width: f32) -> Self {
        let wall = width * 0.22;
        Self {
            width,
            wall,
            door: wall * 0.55,
            steps: width * 0.66,
            bench: point(width * 0.37, 775.0),
            basket: point(width * 0.29, 850.0),
            pot: point(width * 0.83, 790.0),
            carton: point(width * 0.55, 900.0),
            bag: point(width * 0.74, 925.0),
            mat: point(wall * 0.62, 790.0),
            chime: width * 0.49,
        }
    }

    /// Keeps a point on the part of the porch floor that the kitten can walk on.
    pub fn on_floor(&self, p: Point) -> Point {
        point(
            p.x.clamp(self.wall + 60.0, self.width - 90.0),
            p.y.clamp(770.0, 955.0),
        )
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Yarn {
    pub at: Point,
    pub speed: (f32, f32),
    pub spin: f32,
}

#[derive(Debug, Clone, Copy)]
pub struct Print {
    pub at: Point,
    pub age: f32,
}

#[derive(Debug, Clone, Copy)]
pub struct Moth {
    pub at: Point,
    /// How high it flies above `at`.
    pub lift: f32,
    pub aim: Point,
    /// Seconds left before it goes.
    pub stays: f32,
}

#[derive(Debug, Clone, Copy)]
pub struct Frog {
    pub at: Point,
    /// How far through a hop, 0 while sitting.
    pub hop: f32,
    pub wait: f32,
    /// -1 or 1: which way it is crossing.
    pub way: f32,
}

/// The top of the railing, where the bird sits.
pub const RAIL: f32 = 624.0;

#[derive(Debug, Clone, Copy)]
pub struct Bird {
    pub x: f32,
    /// Height above the rail: on its way in or out.
    pub up: f32,
    /// Seconds left before it flies away.
    pub stays: f32,
    /// Where it is stepping to.
    aside: f32,
    dodged: bool,
}

impl Bird {
    pub fn settled(&self) -> bool {
        self.up == 0.0 && self.stays > 0.0
    }

    /// Hops a little way along the rail, once.
    fn dodge(&mut self) {
        if !self.dodged {
            self.dodged = true;
            self.aside = self.x + 95.0;
            self.stays = self.stays.min(8.0);
        }
    }
}

/// Something drifting down: a leaf or a snowflake.
#[derive(Debug, Clone, Copy)]
pub struct Flake {
    pub at: Point,
    /// Where it lands.
    pub ground: f32,
    pub phase: f32,
}

pub struct Porch {
    pub rules: Rules,
    pub layout: Layout,
    pub clock: Clock,
    pub coat: Coat,
    pub rng: Rng,
    /// Seconds since the porch was first shown.
    pub time: f32,
    pub kitten: Kitten,
    pub yarn: Yarn,
    /// The thread the ball has left behind.
    pub thread: Vec<Point>,
    pub pot_tipped: bool,
    pub prints: Vec<Print>,
    pub moth: Option<Moth>,
    pub frog: Option<Frog>,
    pub bird: Option<Bird>,
    next_bird: f32,
    /// The paper bag.
    pub bag: Point,
    pub flakes: Vec<Flake>,
    /// From 0, dry, to 1.
    pub rain: f32,
    rain_left: f32,
    pub people: Vec<Person>,
    /// Seconds before each of these happens again.
    next_person: f32,
    next_moth: f32,
    next_frog: f32,
    next_rain: f32,
    /// How long there has been a mess to tidy.
    pub mess: f32,
    /// How hard the wind chime has been struck.
    pub ring: f32,
}

impl Porch {
    /// `aspect` is the screen's width over its height.
    pub fn new(rules: Rules, aspect: f32, seed: u64, clock: Clock) -> Self {
        let mut rng = Rng::new(seed);
        let layout = Layout::new(HEIGHT * aspect.clamp(1.25, 3.6));
        let coat = rules
            .coat
            .unwrap_or_else(|| COATS[(rng.unit() * 4.0) as usize % 4]);
        let kitten = Kitten::new(point(layout.width * 0.45, 860.0));
        let yarn = Yarn {
            at: point(layout.basket.x + 110.0, layout.basket.y + 20.0),
            speed: (0.0, 0.0),
            spin: 0.0,
        };
        let next_person = rng.range(12.0, 30.0);
        let next_moth = rng.range(20.0, 50.0);
        let next_frog = rng.range(90.0, 240.0);
        let next_rain = rng.range(400.0, 1200.0);
        let next_bird = rng.range(30.0, 90.0);
        Self {
            rules,
            layout,
            clock,
            coat,
            rng,
            time: 0.0,
            kitten,
            yarn,
            thread: vec![point(layout.basket.x, layout.basket.y - 20.0), yarn.at],
            pot_tipped: false,
            prints: Vec::new(),
            moth: None,
            frog: None,
            bird: None,
            next_bird,
            bag: layout.bag,
            flakes: Vec::new(),
            rain: 0.0,
            rain_left: 0.0,
            people: Vec::new(),
            next_person,
            next_moth,
            next_frog,
            next_rain,
            mess: 0.0,
            ring: 0.0,
        }
    }

    pub fn step(&mut self, dt: f32) {
        self.time += dt;
        self.weather(dt);
        self.critters(dt);
        self.perching(dt);
        self.roll_yarn(dt);
        self.step_kitten(dt);
        self.step_people(dt);
        for print in &mut self.prints {
            print.age += dt;
        }
        self.prints.retain(|p| p.age < 600.0);
        self.ring = (self.ring - dt * 0.25).max(0.0);
        let messy = self.pot_tipped || self.thread_length() > 700.0;
        self.mess = if messy { self.mess + dt } else { 0.0 };
    }

    pub fn thread_length(&self) -> f32 {
        self.thread.windows(2).map(|w| w[0].distance(w[1])).sum()
    }

    /// Puts the porch back in order.
    pub fn tidy(&mut self) {
        self.pot_tipped = false;
        self.prints.clear();
        self.bag = self.layout.bag;
        self.yarn.at = point(self.layout.basket.x + 110.0, self.layout.basket.y + 20.0);
        self.yarn.speed = (0.0, 0.0);
        self.thread = vec![
            point(self.layout.basket.x, self.layout.basket.y - 20.0),
            self.yarn.at,
        ];
        self.mess = 0.0;
    }

    /// The bird comes to the rail, waits, and goes.
    fn perching(&mut self, dt: f32) {
        let layout = self.layout;
        let Some(bird) = &mut self.bird else {
            self.next_bird -= dt;
            if self.next_bird <= 0.0 && self.rain == 0.0 && self.clock.night() < 0.5 {
                self.next_bird = self.rng.range(100.0, 240.0);
                // On the railing to one side of the steps.
                let mut x = if self.rng.chance(0.5) {
                    self.rng.range(layout.wall + 140.0, layout.steps - 260.0)
                } else {
                    self.rng.range(layout.steps + 170.0, layout.width - 240.0)
                };
                // Clear of the flowerpot, which would hide it.
                if (x - layout.pot.x).abs() < 170.0 {
                    x = layout.pot.x - 170.0;
                }
                self.bird = Some(Bird {
                    x,
                    up: 500.0,
                    stays: 50.0,
                    aside: x,
                    dodged: false,
                });
            }
            return;
        };
        bird.stays -= dt;
        if bird.stays > 0.0 {
            bird.up = (bird.up - 420.0 * dt).max(0.0);
        } else {
            bird.up += 330.0 * dt;
            bird.x += 160.0 * dt;
            bird.aside = bird.x;
        }
        bird.x += (bird.aside - bird.x).clamp(-300.0 * dt, 300.0 * dt);
        if bird.up > 700.0 && bird.stays <= 0.0 {
            self.bird = None;
        }
    }

    fn roll_yarn(&mut self, dt: f32) {
        let (mut vx, mut vy) = self.yarn.speed;
        if vx.hypot(vy) < 4.0 {
            self.yarn.speed = (0.0, 0.0);
            return;
        }
        let was = self.yarn.at;
        let next = point(was.x + vx * dt, was.y + vy * dt);
        let held = self.layout.on_floor(next);
        if held.x != next.x {
            vx = -vx;
        }
        if held.y != next.y {
            vy = -vy;
        }
        let slowing = (-1.3 * dt).exp();
        self.yarn.speed = (vx * slowing, vy * slowing);
        self.yarn.at = held;
        self.yarn.spin += (held.x - was.x) / 26.0;
        // The thread's last point follows the ball, and is left behind every so often.
        let count = self.thread.len();
        if self.thread[count - 2].distance(held) > 30.0 && count < 160 {
            self.thread.push(held);
        } else {
            self.thread[count - 1] = held;
        }
    }

    fn weather(&mut self, dt: f32) {
        if self.rain_left > 0.0 {
            self.rain_left -= dt;
            self.rain = (self.rain + dt / 6.0).min(1.0);
        } else {
            self.rain = (self.rain - dt / 10.0).max(0.0);
            self.next_rain -= dt;
            // It snows instead in winter.
            if self.next_rain <= 0.0 {
                self.next_rain = self.rng.range(600.0, 1800.0);
                if !self.clock.winter() {
                    self.rain_left = self.rng.range(60.0, 150.0);
                }
            }
        }
        let wanted = if self.clock.winter() {
            70
        } else if self.clock.autumn() {
            9
        } else {
            0
        };
        while self.flakes.len() < wanted {
            let ground = self.rng.range(600.0, 990.0);
            self.flakes.push(Flake {
                at: point(
                    self.rng.range(self.layout.wall, self.layout.width),
                    self.rng.range(-HEIGHT, ground),
                ),
                ground,
                phase: self.rng.range(0.0, 6.3),
            });
        }
        self.flakes.truncate(wanted);
        let fall = if self.clock.winter() { 45.0 } else { 60.0 };
        for flake in &mut self.flakes {
            flake.phase += dt;
            flake.at.x += (flake.phase * 1.3).sin() * 22.0 * dt;
            flake.at.y += fall * dt;
            if flake.at.y > flake.ground {
                flake.at.y = -self.rng.range(20.0, 500.0);
                flake.at.x = self.rng.range(self.layout.wall, self.layout.width);
            }
        }
    }

    fn critters(&mut self, dt: f32) {
        let layout = self.layout;
        match &mut self.moth {
            Some(moth) => {
                moth.stays -= dt;
                if moth.at.approach(moth.aim, 90.0 * dt) {
                    moth.aim = if moth.stays > 0.0 {
                        point(
                            self.rng.range(layout.wall + 80.0, layout.width - 100.0),
                            self.rng.range(780.0, 940.0),
                        )
                    } else {
                        point(layout.width + 200.0, 700.0)
                    };
                }
                moth.lift = 90.0 + (self.time * 3.1).sin() * 35.0 + (self.time * 7.7).sin() * 12.0;
                if moth.at.x > layout.width + 100.0 {
                    self.moth = None;
                }
            }
            None => {
                self.next_moth -= dt;
                if self.next_moth <= 0.0 && self.rain == 0.0 {
                    self.next_moth = self.rng.range(60.0, 150.0);
                    self.moth = Some(Moth {
                        at: point(layout.width, self.rng.range(780.0, 900.0)),
                        lift: 100.0,
                        aim: point(layout.width * 0.6, 850.0),
                        stays: self.rng.range(25.0, 45.0),
                    });
                }
            }
        }
        match &mut self.frog {
            Some(frog) => {
                if frog.hop > 0.0 {
                    frog.hop += dt / 0.6;
                    frog.at.x += frog.way * 140.0 * dt;
                    if frog.hop >= 1.0 {
                        frog.hop = 0.0;
                        frog.wait = self.rng.range(2.0, 6.0);
                    }
                } else {
                    frog.wait -= dt;
                    if frog.wait <= 0.0 {
                        frog.hop = 0.01;
                    }
                }
                if frog.at.x < layout.wall + 40.0 || frog.at.x > layout.width + 80.0 {
                    self.frog = None;
                }
            }
            None => {
                self.next_frog -= dt;
                if self.next_frog <= 0.0 && !self.clock.winter() {
                    self.next_frog = self.rng.range(150.0, 400.0);
                    self.frog = Some(Frog {
                        at: point(layout.width + 40.0, self.rng.range(830.0, 930.0)),
                        hop: 0.01,
                        wait: 0.0,
                        way: -1.0,
                    });
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn porch(seed: u64, month: u16) -> Porch {
        let rules = Rules {
            playfulness: 1.0,
            visitors: 1.0,
            coat: None,
            hour: None,
        };
        Porch::new(rules, 16.0 / 9.0, seed, Clock { month, hour: 12.0 })
    }

    #[test]
    fn a_long_day_has_mischief_and_visitors() {
        let mut seen = std::collections::HashSet::new();
        let (mut dodged, mut rescued) = (false, false);
        let (mut tipped, mut petted, mut unraveled, mut tidied) = (false, false, false, false);
        for seed in 0..6 {
            let mut porch = porch(seed, 5);
            for _ in 0..30 * 60 * 30 {
                let messy = porch.pot_tipped;
                porch.step(1.0 / 30.0);
                let at = porch.kitten.at;
                assert!(at.x > 0.0 && at.x < porch.layout.width, "{at:?}");
                assert!(at.y >= 760.0 && at.y <= 960.0, "{at:?}");
                seen.insert(std::mem::discriminant(&porch.kitten.act));
                dodged |= porch.bird.is_some_and(|b| b.dodged);
                rescued |= porch
                    .people
                    .iter()
                    .any(|p| p.doing == visitors::Doing::Lifting);
                tipped |= porch.pot_tipped;
                tidied |= messy && !porch.pot_tipped;
                unraveled |= porch.thread_length() > 700.0;
                petted |= porch.kitten.act == Act::Petted;
            }
        }
        assert!(tipped && tidied && unraveled && petted);
        assert!(dodged && rescued);
        for act in [
            Act::Zoom,
            Act::Bag,
            Act::Climb,
            Act::Stuck,
            Act::Rescued,
            Act::Spin,
            Act::Sneeze,
        ] {
            assert!(seen.contains(&std::mem::discriminant(&act)), "no {act:?}");
        }
    }

    #[test]
    fn the_clock_brings_night_and_seasons() {
        let at = |month, hour| Clock { month, hour };
        assert_eq!(at(6, 12.0).night(), 0.0);
        assert_eq!(at(6, 23.0).night(), 1.0);
        assert_eq!(at(6, 3.0).night(), 1.0);
        assert!(at(12, 12.0).winter() && at(10, 12.0).autumn() && at(7, 12.0).summer());
    }

    #[test]
    fn no_one_comes_when_visitors_are_off() {
        let mut porch = porch(1, 5);
        porch.rules.visitors = 0.0;
        for _ in 0..30 * 600 {
            porch.step(1.0 / 30.0);
            assert!(porch.people.iter().all(|p| p.who == Who::Owner));
            assert!(porch.people.len() <= 1);
        }
    }
}
