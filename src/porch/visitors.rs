//! The people who pass the porch, those who stop, and the one who tidies up.

use super::kitten::{Act, Goal};
use super::{FLOOR, PERCH, Point, Porch, SIDEWALK, point};

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Who {
    Mail,
    Child,
    /// Never stops.
    Jogger,
    /// Nearly always stops.
    Neighbor,
    /// Comes out of the door with a broom.
    Owner,
}

impl Who {
    fn speed(self) -> f32 {
        match self {
            Who::Jogger => 260.0,
            Who::Child => 125.0,
            Who::Neighbor => 75.0,
            Who::Mail | Who::Owner => 110.0,
        }
    }

    fn stops(self) -> f32 {
        match self {
            Who::Jogger | Who::Owner => 0.0,
            Who::Neighbor => 0.85,
            Who::Child => 0.6,
            Who::Mail => 0.35,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Doing {
    /// Along the sidewalk.
    Passing,
    /// Up the steps toward the kitten, or toward the mess.
    Coming,
    Petting,
    Sweeping,
    /// Reaching up the post for the kitten.
    Lifting,
    /// Back to the steps, or to the door.
    Returning,
    /// Off along the sidewalk again.
    Leaving,
}

#[derive(Debug, Clone, Copy)]
pub struct Person {
    pub who: Who,
    pub at: Point,
    /// -1 or 1.
    pub facing: f32,
    pub doing: Doing,
    pub since: f32,
    pub stride: f32,
    /// Whether they mean to stop by.
    stopping: bool,
    /// Which way along the sidewalk they are going.
    way: f32,
    /// Coming to get the kitten down.
    pub rescuer: bool,
}

impl Person {
    /// How large they look: smaller out on the sidewalk, full size on the porch.
    pub fn size(&self) -> f32 {
        let near = ((self.at.y - SIDEWALK) / (830.0 - SIDEWALK)).clamp(0.0, 1.0);
        0.5 + 0.5 * near
    }

    pub fn moving(&self) -> bool {
        matches!(
            self.doing,
            Doing::Passing | Doing::Coming | Doing::Returning | Doing::Leaving
        )
    }

    /// Walks toward `to`. True once there.
    fn walk(&mut self, to: Point, dt: f32) -> bool {
        if (to.x - self.at.x).abs() > 4.0 {
            self.facing = (to.x - self.at.x).signum();
        }
        let step = self.who.speed() * self.size() * dt;
        self.stride += step / self.size();
        self.at.approach(to, step)
    }

    fn then(&mut self, doing: Doing) {
        self.doing = doing;
        self.since = 0.0;
    }
}

impl Porch {
    fn arrivals(&mut self, dt: f32) {
        let layout = self.layout;
        // The owner only comes out once the porch has been a mess for a while.
        if self.mess > 75.0
            && !self.people.iter().any(|p| p.who == Who::Owner)
            && !self.people.iter().any(|p| p.at.y > FLOOR)
        {
            self.people.push(Person {
                who: Who::Owner,
                at: point(layout.door, 765.0),
                facing: 1.0,
                doing: Doing::Coming,
                since: 0.0,
                stride: 0.0,
                stopping: false,
                way: 1.0,
                rescuer: false,
            });
        }
        if self.rules.visitors <= 0.0 {
            return;
        }
        self.next_person -= dt * self.rules.visitors;
        if self.next_person > 0.0 || self.people.len() >= 3 {
            return;
        }
        self.next_person = self.rng.range(20.0, 55.0);
        // Fewer people are about at night.
        if self.rng.unit() < self.clock.night() * 0.7 {
            return;
        }
        let who = match (self.rng.unit() * 4.0) as u32 {
            0 => Who::Mail,
            1 => Who::Child,
            2 => Who::Jogger,
            _ => Who::Neighbor,
        };
        let way = if self.rng.chance(0.5) { 1.0 } else { -1.0 };
        let start = if way > 0.0 {
            layout.wall - 40.0
        } else {
            layout.width + 80.0
        };
        let stopping = self.rain == 0.0 && self.rng.chance(who.stops());
        self.people.push(Person {
            who,
            at: point(start, SIDEWALK),
            facing: way,
            doing: Doing::Passing,
            since: 0.0,
            stride: 0.0,
            stopping,
            way,
            rescuer: false,
        });
    }

    /// Sends for someone to get the kitten down: a neighbor, or the owner if no one visits.
    pub(super) fn call_rescuer(&mut self) {
        let layout = self.layout;
        let (who, at, doing) = if self.rules.visitors > 0.0 {
            let at = point(layout.width + 80.0, SIDEWALK);
            (Who::Neighbor, at, Doing::Passing)
        } else {
            (Who::Owner, point(layout.door, 765.0), Doing::Coming)
        };
        // There is only one owner.
        self.people
            .retain(|p| who != Who::Owner || p.who != Who::Owner);
        self.people.push(Person {
            who,
            at,
            facing: -1.0,
            doing,
            since: 0.0,
            stride: 0.0,
            stopping: true,
            way: -1.0,
            rescuer: true,
        });
    }

    pub(super) fn step_people(&mut self, dt: f32) {
        self.arrivals(dt);
        let layout = self.layout;
        let mut people = std::mem::take(&mut self.people);
        let mut taken = people.iter().any(|p| p.at.y > SIDEWALK + 1.0);
        let mut tidy = false;
        for person in &mut people {
            person.since += dt;
            let gate = point(layout.steps, SIDEWALK);
            match person.doing {
                Doing::Passing => {
                    let end = if person.way > 0.0 {
                        layout.width + 100.0
                    } else {
                        layout.wall - 60.0
                    };
                    let next = if person.stopping { gate.x } else { end };
                    if person.walk(point(next, SIDEWALK), dt) && person.stopping {
                        person.stopping = false;
                        if person.rescuer || (!taken && !self.kitten.busy()) {
                            taken = true;
                            person.then(Doing::Coming);
                        }
                    }
                }
                Doing::Coming if person.rescuer => {
                    let under = point(layout.width - 190.0, 782.0);
                    let to = if person.at.y < 750.0 && person.who != Who::Owner {
                        point(layout.steps, 752.0)
                    } else {
                        under
                    };
                    // They hurry.
                    if person.walk(to, dt * 1.8) && to == under {
                        person.facing = 1.0;
                        person.then(Doing::Lifting);
                    }
                }
                Doing::Lifting => {
                    if person.since > 1.5 && self.kitten.act == Act::Stuck {
                        self.kitten.begin(Act::Rescued, 1.8);
                        self.kitten.lift = PERCH;
                    }
                    if person.since > 4.0 {
                        person.then(Doing::Returning);
                    }
                }
                Doing::Coming if person.who == Who::Owner => {
                    let to = point(layout.pot.x - 150.0, 800.0);
                    if person.walk(to, dt) {
                        person.facing = 1.0;
                        person.then(Doing::Sweeping);
                    }
                }
                Doing::Coming => {
                    // Down the steps first, then across to the kitten.
                    if person.at.y < 750.0 {
                        person.walk(point(layout.steps, 752.0), dt);
                    } else {
                        let kitten = self.kitten.at;
                        let side = if person.at.x < kitten.x { -1.0 } else { 1.0 };
                        let spot = point(kitten.x + side * 120.0, kitten.y - 12.0);
                        if person.walk(spot, dt) {
                            person.facing = -side;
                            // The kitten may have gone off to do something else.
                            if self.kitten.busy() {
                                person.then(Doing::Returning);
                            } else {
                                person.then(Doing::Petting);
                                self.kitten.facing = side;
                                self.kitten.goal = Goal::Greet;
                                self.kitten.begin(Act::Petted, 30.0);
                            }
                        }
                    }
                    if person.since > 25.0 {
                        person.then(Doing::Returning);
                    }
                }
                Doing::Petting => {
                    let stay = if person.who == Who::Neighbor {
                        11.0
                    } else {
                        7.0
                    };
                    if person.since > stay || self.kitten.act != Act::Petted {
                        if self.kitten.act == Act::Petted {
                            self.kitten.begin(Act::Sit, 4.0);
                        }
                        person.then(Doing::Returning);
                    }
                }
                Doing::Sweeping => {
                    if person.since > 6.0 {
                        tidy = true;
                        person.then(Doing::Returning);
                    }
                }
                Doing::Returning if person.who == Who::Owner => {
                    if person.walk(point(layout.door, 765.0), dt) {
                        person.then(Doing::Leaving);
                    }
                }
                Doing::Returning => {
                    let foot = point(layout.steps, 752.0);
                    if person.at.y > 752.0 {
                        person.walk(foot, dt);
                    } else if person.walk(gate, dt) {
                        person.then(Doing::Leaving);
                    }
                }
                Doing::Leaving => {
                    let end = if person.way > 0.0 {
                        layout.width + 100.0
                    } else {
                        layout.wall - 60.0
                    };
                    person.walk(point(end, SIDEWALK), dt);
                }
            }
        }
        people.retain(|p| {
            let indoors = p.who == Who::Owner && p.doing == Doing::Leaving;
            let gone = matches!(p.doing, Doing::Passing | Doing::Leaving)
                && (p.at.x >= layout.width + 90.0 || p.at.x <= layout.wall - 50.0);
            !indoors && !gone
        });
        self.people = people;
        if tidy {
            self.tidy();
        }
    }
}
