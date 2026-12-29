//! What the kitten is doing, and what it decides to do next.

use super::{Point, Porch, point};

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Act {
    Sit,
    Walk,
    Groom,
    Nap,
    Stretch,
    /// Watching something go by.
    Watch,
    /// Swiping at the yarn.
    Bat,
    /// Wiggling before a leap.
    Crouch,
    Leap,
    /// Pushing at the flowerpot.
    Push,
    /// Sitting in the carton with only its head showing.
    Carton,
    /// Under the welcome mat with its tail sticking out.
    Mat,
    /// Up on its hind legs after the wind chime.
    Reach,
    Startle,
    Petted,
    /// Under the bench, out of the rain.
    Shelter,
    /// Tearing about for no reason.
    Zoom,
    /// Walking about with the paper bag over it.
    Bag,
    /// Going up the post.
    Climb,
    /// Up the post, and unable to get down.
    Stuck,
    /// Being lifted down.
    Rescued,
    /// Chasing its own tail.
    Spin,
    /// Sneezing, and not liking it.
    Sneeze,
}

/// What a walk is for.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Goal {
    Wander,
    Yarn,
    Moth,
    Pot,
    Carton,
    Mat,
    Chime,
    Frog,
    Nap,
    Greet,
    Shelter,
    Bird,
    Zoom,
    Bag,
    Post,
    /// Crouching at nothing, then pouncing on it.
    Ghost,
    Tail,
    Sneeze,
}

/// How high up the post it gets.
pub const PERCH: f32 = 430.0;

pub struct Kitten {
    pub at: Point,
    /// -1 facing left, 1 facing right.
    pub facing: f32,
    pub act: Act,
    pub goal: Goal,
    /// Where a walk or a leap ends, and where a leap began.
    pub to: Point,
    pub from: Point,
    /// Seconds in the present act, and how many it lasts.
    pub since: f32,
    pub lasts: f32,
    /// Distance walked, which moves the legs.
    pub stride: f32,
    /// Height off the floor, while leaping.
    pub lift: f32,
    /// How high the present leap goes.
    high: f32,
    /// From 0, worn out, to 1.
    pub energy: f32,
    /// Seconds more that it leaves paw prints.
    pub dirty: f32,
    last_print: f32,
    /// Dashes still to make.
    dashes: u8,
}

impl Kitten {
    pub fn new(at: Point) -> Self {
        Self {
            at,
            facing: 1.0,
            act: Act::Sit,
            goal: Goal::Wander,
            to: at,
            from: at,
            since: 0.0,
            lasts: 3.0,
            stride: 0.0,
            lift: 0.0,
            high: 110.0,
            energy: 0.9,
            dirty: 0.0,
            last_print: 0.0,
            dashes: 0,
        }
    }

    /// Whether it would rather not be disturbed, or cannot be.
    pub fn busy(&self) -> bool {
        matches!(
            self.act,
            Act::Nap
                | Act::Leap
                | Act::Startle
                | Act::Petted
                | Act::Shelter
                | Act::Push
                | Act::Zoom
                | Act::Bag
                | Act::Climb
                | Act::Stuck
                | Act::Rescued
                | Act::Spin
        )
    }

    pub fn begin(&mut self, act: Act, lasts: f32) {
        self.act = act;
        self.since = 0.0;
        self.lasts = lasts;
        self.lift = 0.0;
    }

    fn face(&mut self, x: f32) {
        if (x - self.at.x).abs() > 4.0 {
            self.facing = (x - self.at.x).signum();
        }
    }
}

impl Porch {
    /// Sets off toward `to`, for the sake of `goal`.
    pub(super) fn send_kitten(&mut self, to: Point, goal: Goal) {
        let to = self.layout.on_floor(to);
        self.kitten.face(to.x);
        self.kitten.to = to;
        self.kitten.goal = goal;
        self.kitten.begin(Act::Walk, 30.0);
    }

    fn leap(&mut self, to: Point) {
        let to = self.layout.on_floor(to);
        self.kitten.face(to.x);
        self.kitten.from = self.kitten.at;
        self.kitten.to = to;
        self.kitten.begin(Act::Leap, 0.6);
    }

    fn sit(&mut self, seconds: f32) {
        self.kitten.goal = Goal::Wander;
        self.kitten.begin(Act::Sit, seconds);
    }

    /// Where to stand to swipe at something at `target`.
    fn beside(&self, target: Point, reach: f32) -> Point {
        let side = if self.kitten.at.x < target.x {
            -1.0
        } else {
            1.0
        };
        point(target.x + side * reach, target.y + 6.0)
    }

    /// Picks what to do, weighing what there is to do against how tired the kitten is.
    fn choose(&mut self) {
        let layout = self.layout;
        if self.rain > 0.5 {
            self.send_kitten(point(layout.bench.x, layout.bench.y + 2.0), Goal::Shelter);
            return;
        }
        if self.kitten.energy < 0.25 {
            let mut spot = point(
                self.rng.range(layout.wall + 100.0, layout.width * 0.8),
                self.rng.range(830.0, 940.0),
            );
            // Not against the carton, which would hide it.
            if (spot.x - layout.carton.x).abs() < 190.0 {
                spot.x = layout.carton.x - 200.0;
            }
            self.send_kitten(spot, Goal::Nap);
            return;
        }
        if let Some(bird) = self.bird
            && bird.settled()
            && self.rng.chance(0.85)
        {
            self.send_kitten(point(bird.x - 90.0, 772.0), Goal::Bird);
            return;
        }
        if let Some(frog) = self.frog
            && frog.at.x < layout.width - 60.0
            && self.rng.chance(0.7)
        {
            self.send_kitten(self.beside(frog.at, 110.0), Goal::Frog);
            return;
        }
        if let Some(moth) = self.moth
            && moth.at.x < layout.width - 60.0
            && self.rng.chance(0.65)
        {
            self.send_kitten(self.beside(moth.at, 140.0), Goal::Moth);
            return;
        }
        // Someone going by is worth a look.
        if let Some(person) = self.people.iter().find(|p| p.at.y < super::FLOOR)
            && self.rng.chance(0.3)
        {
            self.kitten.face(person.at.x);
            let lasts = self.rng.range(3.0, 7.0);
            self.kitten.begin(Act::Watch, lasts);
            return;
        }
        let pot = if self.pot_tipped { 0.0 } else { 0.8 };
        let weights = [
            (Goal::Yarn, 2.5),
            (Goal::Pot, pot),
            (Goal::Carton, 1.2),
            (Goal::Mat, 0.8),
            (Goal::Chime, 0.8),
            (Goal::Wander, 1.4),
            (Goal::Zoom, 1.4),
            (Goal::Bag, 0.8),
            (Goal::Post, 0.5),
            (Goal::Ghost, 1.2),
            (Goal::Tail, 1.0),
            (Goal::Sneeze, 0.6),
        ];
        let total: f32 = weights.iter().map(|w| w.1).sum();
        let still = self.rng.unit();
        // Now and then it just stays where it is.
        if still < 0.08 {
            let lasts = self.rng.range(2.5, 5.0);
            self.kitten.begin(Act::Groom, lasts);
            return;
        }
        if still < 0.12 {
            self.kitten.begin(Act::Stretch, 2.0);
            return;
        }
        if still < 0.18 {
            let lasts = self.rng.range(1.5, 4.0);
            self.sit(lasts);
            return;
        }
        let mut pick = self.rng.unit() * total;
        let mut goal = Goal::Wander;
        for (choice, weight) in weights {
            if pick < weight {
                goal = choice;
                break;
            }
            pick -= weight;
        }
        let to = match goal {
            Goal::Yarn => self.beside(self.yarn.at, 75.0),
            Goal::Pot => point(layout.pot.x - 80.0, layout.pot.y + 8.0),
            Goal::Carton => point(layout.carton.x, layout.carton.y),
            Goal::Mat => layout.mat,
            Goal::Chime => point(layout.chime, 780.0),
            Goal::Bag => point(self.bag.x - 70.0, self.bag.y),
            Goal::Post => point(layout.width - 100.0, 770.0),
            Goal::Ghost | Goal::Tail | Goal::Sneeze => point(
                self.rng.range(layout.wall + 100.0, layout.width - 120.0),
                self.rng.range(800.0, 940.0),
            ),
            Goal::Zoom => {
                self.kitten.dashes = 3 + (self.rng.unit() * 4.0) as u8;
                self.dash_target()
            }
            _ => point(
                self.rng.range(layout.wall, layout.width),
                self.rng.range(780.0, 950.0),
            ),
        };
        self.send_kitten(to, goal);
        if goal == Goal::Zoom {
            self.kitten.begin(Act::Zoom, 6.0);
        }
    }

    /// The far end of the porch from the kitten, or near it.
    fn dash_target(&mut self) -> Point {
        let l = self.layout;
        let half = (l.width - l.wall) / 2.0;
        let start = if self.kitten.at.x < l.wall + half {
            l.wall + half
        } else {
            l.wall
        };
        l.on_floor(point(
            start + self.rng.range(0.0, half),
            self.rng.range(780.0, 950.0),
        ))
    }

    /// What happens on reaching the end of a walk.
    fn arrive(&mut self) {
        match self.kitten.goal {
            Goal::Wander => {
                let lasts = self.rng.range(1.0, 3.0);
                self.sit(lasts);
            }
            Goal::Yarn => {
                self.kitten.face(self.yarn.at.x);
                self.kitten.begin(Act::Bat, 1.1);
            }
            Goal::Moth => match self.moth {
                Some(moth) => {
                    self.kitten.face(moth.at.x);
                    self.kitten.begin(Act::Crouch, 1.6);
                }
                None => self.sit(3.0),
            },
            Goal::Frog => match self.frog {
                Some(frog) => {
                    self.kitten.face(frog.at.x);
                    self.kitten.begin(Act::Crouch, 1.2);
                }
                None => self.sit(3.0),
            },
            Goal::Pot => {
                self.kitten.face(self.layout.pot.x);
                self.kitten.begin(Act::Push, 4.0);
            }
            Goal::Carton => {
                let lasts = self.rng.range(5.0, 12.0);
                self.kitten.begin(Act::Carton, lasts);
            }
            Goal::Mat => {
                let lasts = self.rng.range(4.0, 8.0);
                self.kitten.begin(Act::Mat, lasts);
            }
            Goal::Chime => self.kitten.begin(Act::Reach, 4.0),
            Goal::Nap => {
                let lasts = self.rng.range(18.0, 45.0);
                self.kitten.begin(Act::Nap, lasts);
            }
            Goal::Greet => self.sit(8.0),
            Goal::Shelter => self.kitten.begin(Act::Shelter, 5.0),
            Goal::Bird => match self.bird {
                Some(bird) if bird.settled() => {
                    self.kitten.face(bird.x);
                    self.kitten.begin(Act::Crouch, 3.5);
                }
                _ => self.sit(3.0),
            },
            Goal::Bag => {
                // It walks only if the bag is still where it was.
                if self.bag.distance(self.kitten.at) < 110.0 {
                    self.kitten.at = self.bag;
                    self.kitten.to = self.bag;
                    self.kitten.begin(Act::Bag, 14.0);
                } else {
                    self.sit(3.0);
                }
            }
            Goal::Post => {
                self.kitten.facing = 1.0;
                self.kitten.begin(Act::Climb, 2.5);
            }
            Goal::Ghost => self.kitten.begin(Act::Crouch, 1.4),
            Goal::Tail => self.kitten.begin(Act::Spin, 3.5),
            Goal::Sneeze => self.kitten.begin(Act::Sneeze, 1.6),
            // Dashes end in `Act::Zoom`.
            Goal::Zoom => self.sit(4.0),
        }
    }

    pub(super) fn step_kitten(&mut self, dt: f32) {
        self.kitten.since += dt;
        let playfulness = self.rules.playfulness;
        let tiring = match self.kitten.act {
            Act::Nap => -0.014,
            Act::Sit | Act::Watch | Act::Groom | Act::Shelter | Act::Petted => 0.0,
            _ => 0.006 * playfulness,
        };
        self.kitten.energy = (self.kitten.energy - tiring * dt).clamp(0.0, 1.0);
        self.kitten.dirty = (self.kitten.dirty - dt).max(0.0);

        // A frog that hops close by is terrifying.
        if let Some(frog) = self.frog
            && frog.hop > 0.0
            && frog.at.distance(self.kitten.at) < 130.0
            && !self.kitten.busy()
        {
            self.kitten.face(frog.at.x);
            self.kitten.begin(Act::Startle, 2.2);
        }
        // Rain wakes it and sends it under cover.
        if self.rain > 0.5
            && self.kitten.goal != Goal::Shelter
            && !matches!(
                self.kitten.act,
                Act::Leap | Act::Petted | Act::Climb | Act::Stuck | Act::Rescued
            )
        {
            self.send_kitten(self.layout.bench, Goal::Shelter);
        }

        let done = self.kitten.since >= self.kitten.lasts;
        match self.kitten.act {
            Act::Walk => {
                let hurry = if matches!(self.kitten.goal, Goal::Shelter | Goal::Yarn) {
                    1.5
                } else {
                    1.0
                };
                let step = 185.0 * hurry * (0.8 + 0.2 * playfulness) * dt;
                let there = self.kitten.at.approach(self.kitten.to, step);
                self.kitten.stride += step;
                self.leave_prints();
                if there || done {
                    self.arrive();
                }
            }
            Act::Leap => {
                let along = (self.kitten.since / self.kitten.lasts).min(1.0);
                let (from, to) = (self.kitten.from, self.kitten.to);
                self.kitten.at = point(
                    from.x + (to.x - from.x) * along,
                    from.y + (to.y - from.y) * along,
                );
                self.kitten.lift = 4.0 * along * (1.0 - along) * self.kitten.high;
                // The bird steps aside at the last moment.
                if self.kitten.goal == Goal::Bird
                    && along > 0.35
                    && let Some(bird) = &mut self.bird
                {
                    bird.dodge();
                }
                if done {
                    // The moth always gets away.
                    self.kitten.high = 110.0;
                    if let Some(moth) = &mut self.moth {
                        moth.aim = point(
                            self.rng.range(self.layout.wall + 80.0, self.layout.width),
                            self.rng.range(780.0, 940.0),
                        );
                    }
                    let lasts = self.rng.range(1.5, 3.0);
                    self.sit(lasts);
                }
            }
            Act::Crouch if done => {
                if self.kitten.goal == Goal::Bird {
                    match self.bird {
                        Some(bird) => {
                            self.kitten.high = 175.0;
                            self.leap(point(bird.x, 772.0));
                        }
                        None => self.sit(2.0),
                    }
                    return;
                }
                if self.kitten.goal == Goal::Ghost {
                    // It pounces on nothing at all.
                    let way = self.kitten.facing;
                    self.leap(point(
                        self.kitten.at.x + way * 150.0,
                        self.kitten.at.y + 12.0,
                    ));
                    return;
                }
                let target = match self.kitten.goal {
                    Goal::Frog => self.frog.map(|f| f.at),
                    _ => self.moth.map(|m| m.at),
                };
                match target {
                    Some(target) => {
                        let short = self.beside(target, 30.0);
                        self.leap(short);
                    }
                    None => self.sit(2.0),
                }
            }
            Act::Bat => {
                // The swipe lands partway through.
                let since = self.kitten.since;
                if since >= 0.5 && since - dt < 0.5 && self.yarn.at.distance(self.kitten.at) < 150.0
                {
                    let way = self.kitten.facing;
                    self.yarn.speed = (
                        way * self.rng.range(220.0, 420.0),
                        self.rng.range(-140.0, 140.0),
                    );
                }
                if done {
                    if self.rng.chance(0.65 * playfulness.min(1.3)) && self.kitten.energy > 0.3 {
                        self.send_kitten(self.beside(self.yarn.at, 75.0), Goal::Yarn);
                    } else {
                        self.sit(3.0);
                    }
                }
            }
            Act::Push if done => {
                self.pot_tipped = true;
                self.kitten.dirty = 25.0;
                // The crash sends it flying.
                self.kitten.begin(Act::Startle, 1.2);
            }
            Act::Zoom => {
                let step = 620.0 * dt;
                let to = self.kitten.to;
                self.kitten.stride += step;
                self.leave_prints();
                if self.kitten.at.approach(to, step) {
                    if self.kitten.dashes == 0 {
                        // It stops dead, as if nothing had happened.
                        self.sit(5.0);
                    } else {
                        self.kitten.dashes -= 1;
                        self.kitten.to = self.dash_target();
                        self.kitten.face(self.kitten.to.x);
                        self.kitten.since = 0.0;
                    }
                }
            }
            Act::Bag => self.blunder(dt),
            Act::Climb => {
                let along = (self.kitten.since / self.kitten.lasts).min(1.0);
                self.kitten.lift = PERCH * along;
                if done {
                    self.kitten.begin(Act::Stuck, 45.0);
                    self.kitten.lift = PERCH;
                    self.call_rescuer();
                }
            }
            Act::Stuck => {
                // If no help comes, it finds its own way down.
                if done {
                    self.kitten.begin(Act::Rescued, 1.5);
                    self.kitten.lift = PERCH;
                }
            }
            Act::Rescued => {
                let along = (self.kitten.since / self.kitten.lasts).min(1.0);
                self.kitten.lift = PERCH * (1.0 - along);
                if done {
                    self.sit(5.0);
                }
            }
            Act::Spin if done => {
                self.kitten.dirty = 0.0;
                // Dizzy, it sits down hard.
                self.sit(2.5);
            }
            Act::Sneeze if done => {
                if self.rng.chance(0.4) {
                    self.kitten.begin(Act::Sneeze, 1.2);
                } else {
                    self.sit(2.0);
                }
            }
            Act::Reach => {
                if self.kitten.since % 1.3 < dt {
                    self.ring = 1.0;
                }
                if done {
                    self.sit(3.0);
                }
            }
            Act::Shelter => {
                if done && self.rain < 0.3 {
                    self.sit(3.0);
                }
            }
            Act::Nap if done => self.kitten.begin(Act::Stretch, 3.0),
            _ if done => self.choose(),
            _ => {}
        }
    }

    /// The bag goes this way and that, bumping into the ends of the porch.
    fn blunder(&mut self, dt: f32) {
        let step = 70.0 * dt;
        let to = self.kitten.to;
        self.kitten.stride += step;
        if self.kitten.at.approach(to, step) {
            let aim = point(
                self.kitten.at.x + self.rng.range(-260.0, 260.0),
                self.rng.range(800.0, 950.0),
            );
            self.kitten.to = self.layout.on_floor(aim);
            self.kitten.face(self.kitten.to.x);
        }
        self.bag = self.kitten.at;
        if self.kitten.since >= self.kitten.lasts {
            // Out it backs, leaving the bag behind.
            let out = point(self.bag.x - self.kitten.facing * 110.0, self.bag.y + 4.0);
            self.kitten.at = self.layout.on_floor(out);
            self.kitten.begin(Act::Startle, 1.2);
        }
    }

    fn leave_prints(&mut self) {
        let kitten = &mut self.kitten;
        if kitten.dirty > 0.0 && kitten.stride - kitten.last_print > 38.0 {
            kitten.last_print = kitten.stride;
            let side = if (kitten.stride / 38.0) as i32 % 2 == 0 {
                -6.0
            } else {
                6.0
            };
            self.prints.push(super::Print {
                at: point(kitten.at.x, kitten.at.y + side),
                age: 0.0,
            });
        }
    }
}
