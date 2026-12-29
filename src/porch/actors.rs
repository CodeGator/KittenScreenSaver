//! Draws the kitten and the people.
//!
//! Both are drawn facing right about the spot between their feet, and mirrored to face left.

use super::paint::{Brush, INK, oval};
use super::visitors::Doing;
use super::{Act, Coat, Person, Porch, Who, point};
use tiny_skia::PathBuilder;

struct Fur {
    body: u32,
    /// Chest, muzzle and paws.
    pale: u32,
    stripe: Option<u32>,
    patch: Option<u32>,
    eye: u32,
}

fn fur(coat: Coat) -> Fur {
    let (body, pale, stripe, patch, eye) = match coat {
        Coat::Orange => (0xf0a04b, 0xfde5c4, Some(0xcc7428), None, 0x6a9a3a),
        Coat::Gray => (0x9aa1ab, 0xeef0f2, Some(0x6c737e), None, 0xd9a32b),
        Coat::Black => (0x35313a, 0x58525f, None, None, 0xe7c53e),
        Coat::Calico => (0xf6efe2, 0xffffff, None, Some(0xe38a3c), 0x5a8fb0),
    };
    Fur {
        body,
        pale,
        stripe,
        patch,
        eye,
    }
}

/// A thick curve with the outline round it: a tail or a limb.
fn limb(b: &mut Brush, from: (f32, f32), bend: (f32, f32), to: (f32, f32), width: f32, rgb: u32) {
    let mut path = PathBuilder::new();
    path.move_to(from.0, from.1);
    path.quad_to(bend.0, bend.1, to.0, to.1);
    let path = path.finish();
    b.stroke(path.clone(), INK, width + 5.0, 0.75);
    b.stroke(path, rgb, width, 1.0);
}

/// How the eyes look.
#[derive(Clone, Copy, PartialEq)]
enum Eyes {
    Open,
    Shut,
    Wide,
}

fn head(b: &mut Brush, fur: &Fur, x: f32, y: f32, eyes: Eyes, flat_ears: bool) {
    let ear = if flat_ears { 16.0 } else { 0.0 };
    for side in [-1.0, 1.0] {
        let color = match fur.patch {
            Some(patch) if side < 0.0 => patch,
            _ => fur.body,
        };
        let tip = (x + side * (30.0 + ear), y - 50.0 + ear);
        b.polygon(
            &[(x + side * 34.0, y - 8.0), tip, (x + side * 6.0, y - 30.0)],
            color,
        );
        b.fill(
            {
                let mut p = PathBuilder::new();
                p.move_to(x + side * 27.0, y - 20.0);
                p.line_to(tip.0 - side * 2.0, tip.1 + 9.0);
                p.line_to(x + side * 13.0, y - 30.0);
                p.close();
                p.finish()
            },
            0xf0a3a8,
            1.0,
        );
    }
    b.oval(x, y, 39.0, 33.0, fur.body);
    if let Some(patch) = fur.patch {
        b.spot(x - 19.0, y - 14.0, 17.0, 15.0, patch, 1.0);
        b.spot(x + 22.0, y - 18.0, 12.0, 10.0, 0x46362e, 1.0);
    }
    if let Some(stripe) = fur.stripe {
        for dx in [-10.0, 0.0, 10.0] {
            b.line(&[(x + dx, y - 31.0), (x + dx * 0.8, y - 20.0)], stripe, 5.0);
        }
    }
    b.spot(x + 2.0, y + 13.0, 19.0, 13.0, fur.pale, 1.0);
    for dx in [-15.0, 17.0] {
        match eyes {
            Eyes::Shut => b.line(
                &[
                    (x + dx - 8.0, y - 2.0),
                    (x + dx, y + 2.0),
                    (x + dx + 8.0, y - 2.0),
                ],
                INK,
                3.0,
            ),
            _ => {
                let big = if eyes == Eyes::Wide { 1.25 } else { 1.0 };
                b.oval(x + dx, y - 2.0, 9.0 * big, 10.0 * big, fur.eye);
                let pupil = if eyes == Eyes::Wide { 7.0 } else { 4.0 };
                b.spot(x + dx + 1.0, y - 2.0, pupil, 8.0 * big, 0x1d1512, 1.0);
                b.spot(x + dx + 3.0, y - 6.0, 2.8, 2.8, 0xffffff, 1.0);
            }
        }
    }
    b.polygon(
        &[(x - 3.0, y + 7.0), (x + 7.0, y + 7.0), (x + 2.0, y + 13.0)],
        0xe77f88,
    );
    b.line(
        &[
            (x - 6.0, y + 20.0),
            (x + 2.0, y + 14.0),
            (x + 10.0, y + 20.0),
        ],
        INK,
        2.0,
    );
    for side in [-1.0, 1.0] {
        for dy in [8.0, 16.0] {
            b.line(
                &[
                    (x + side * 22.0, y + dy - 2.0),
                    (x + side * 52.0, y + dy - 7.0 + dy * 0.2),
                ],
                INK,
                1.3,
            );
        }
    }
}

/// The body, with whatever markings the coat has.
fn body(b: &mut Brush, fur: &Fur, x: f32, y: f32, rx: f32, ry: f32) {
    b.oval(x, y, rx, ry, fur.body);
    if let Some(patch) = fur.patch {
        b.spot(x - rx * 0.4, y - ry * 0.3, rx * 0.36, ry * 0.5, patch, 1.0);
        b.spot(
            x + rx * 0.35,
            y - ry * 0.45,
            rx * 0.24,
            ry * 0.34,
            0x46362e,
            1.0,
        );
    }
    if let Some(stripe) = fur.stripe {
        for i in -1..=1 {
            let at = x + i as f32 * rx * 0.36 - 6.0;
            b.line(
                &[(at, y - ry * 0.92), (at + 7.0, y - ry * 0.4)],
                stripe,
                8.0,
            );
        }
    }
}

/// Seen from the side, standing or walking.
fn standing(b: &mut Brush, fur: &Fur, swing: f32, tail: f32, eyes: Eyes, arch: f32) {
    let up = arch * 26.0;
    let thick = 17.0 + arch * 16.0;
    limb(
        b,
        (-52.0, -50.0 - up),
        (-100.0, -60.0 - up),
        (-86.0 + tail, -118.0 - up),
        thick,
        fur.body,
    );
    // The far legs first, a shade darker.
    for (x, phase) in [(-36.0, -1.0), (30.0, 1.0)] {
        let step = swing * phase;
        limb(
            b,
            (x + 10.0, -40.0 - up),
            (x + 10.0 + step * 0.4, -18.0),
            (x + 10.0 + step, -4.0 - step.max(0.0) * 0.3),
            15.0,
            fur.stripe.unwrap_or(fur.body),
        );
    }
    body(b, fur, -6.0, -50.0 - up, 58.0, 31.0);
    for (x, phase) in [(-40.0, 1.0), (26.0, -1.0)] {
        let step = swing * phase;
        let foot = (x + step, -5.0 - step.max(0.0) * 0.3);
        limb(
            b,
            (x, -44.0 - up),
            (x + step * 0.4, -20.0),
            foot,
            17.0,
            fur.body,
        );
        b.oval(foot.0 + 4.0, foot.1, 12.0, 8.0, fur.pale);
    }
    head(b, fur, 50.0, -84.0 - up * 0.5, eyes, arch > 0.0);
}

/// Sitting up, facing a little toward us. `paw` raises the near front paw.
fn sitting(b: &mut Brush, fur: &Fur, time: f32, paw: Option<(f32, f32)>, eyes: Eyes, tilt: f32) {
    let flick = (time * 2.3).sin() * 14.0;
    limb(
        b,
        (-26.0, -14.0),
        (-92.0, -4.0),
        (-74.0 + flick, -44.0),
        17.0,
        fur.body,
    );
    body(b, fur, -16.0, -30.0, 42.0, 31.0);
    b.oval(6.0, -55.0, 33.0, 46.0, fur.body);
    b.spot(14.0, -50.0, 19.0, 31.0, fur.pale, 1.0);
    b.oval(-18.0, -6.0, 22.0, 9.0, fur.pale);
    limb(b, (4.0, -48.0), (2.0, -24.0), (4.0, -6.0), 16.0, fur.body);
    b.oval(9.0, -5.0, 12.0, 8.0, fur.pale);
    match paw {
        Some((x, y)) => {
            head(b, fur, 14.0 + tilt, -108.0 + tilt.abs() * 0.4, eyes, false);
            limb(b, (22.0, -58.0), (44.0, -48.0), (x, y), 16.0, fur.body);
            b.oval(x, y, 12.0, 10.0, fur.pale);
        }
        None => {
            limb(
                b,
                (26.0, -50.0),
                (28.0, -24.0),
                (30.0, -6.0),
                16.0,
                fur.body,
            );
            b.oval(35.0, -5.0, 12.0, 8.0, fur.pale);
            head(b, fur, 14.0 + tilt, -108.0, eyes, false);
        }
    }
}

/// Curled up asleep.
fn curled(b: &mut Brush, fur: &Fur, time: f32) {
    let breath = (time * 1.8).sin() * 2.5;
    body(b, fur, -8.0, -34.0 - breath, 64.0, 36.0 + breath);
    head(b, fur, 34.0, -30.0, Eyes::Shut, false);
    limb(
        b,
        (-66.0, -24.0),
        (-40.0, 10.0),
        (30.0, -2.0),
        18.0,
        fur.body,
    );
}

pub(super) fn kitten(b: &mut Brush, porch: &Porch) {
    let k = &porch.kitten;
    let fur = fur(porch.coat);
    let time = porch.time;
    let size = 0.86 + (k.at.y - 770.0) / 185.0 * 0.24;
    let blink = if (time % 4.3) < 0.16 {
        Eyes::Shut
    } else {
        Eyes::Open
    };
    if !matches!(k.act, Act::Carton | Act::Mat) {
        let shrink = (1.0 - k.lift / 300.0).max(0.4);
        b.spot(
            k.at.x,
            k.at.y + 3.0,
            66.0 * size * shrink,
            12.0 * size * shrink,
            INK,
            0.25,
        );
    }
    let at = point(k.at.x, k.at.y - k.lift);
    let mut b = b.about(at, size, k.facing);
    match k.act {
        Act::Walk => {
            let swing = (k.stride / 17.0).sin() * 17.0;
            standing(&mut b, &fur, swing, (time * 3.0).sin() * 10.0, blink, 0.0);
        }
        Act::Leap => standing(&mut b, &fur, 34.0, 20.0, Eyes::Wide, 0.0),
        Act::Zoom => {
            let swing = (k.stride / 26.0).sin() * 36.0;
            standing(&mut b, &fur, swing, 26.0, Eyes::Wide, 0.0);
        }
        Act::Bag => {
            // Only the hind legs and tail show behind the bag.
            let step = (k.stride / 9.0).sin() * 12.0;
            let flick = (time * 5.0).sin() * 14.0;
            limb(
                &mut b,
                (-44.0, -40.0),
                (-96.0, -44.0),
                (-92.0 + flick, -100.0),
                17.0,
                fur.body,
            );
            for dx in [-1.0, 1.0] {
                let foot = (-62.0 + dx * 8.0 + step * dx, -5.0);
                limb(&mut b, (-44.0, -36.0), (-66.0, -20.0), foot, 17.0, fur.body);
                b.oval(foot.0, foot.1, 12.0, 8.0, fur.pale);
            }
        }
        Act::Climb | Act::Stuck | Act::Rescued => {
            // Clinging to the post, which is to the right.
            let scrabble = if k.act == Act::Climb {
                (k.since * 16.0).sin() * 14.0
            } else {
                0.0
            };
            let flick = (time * 2.0).sin() * 16.0;
            limb(
                &mut b,
                (-6.0, -20.0),
                (-46.0, 10.0),
                (-30.0 + flick, 46.0),
                17.0,
                fur.body,
            );
            limb(
                &mut b,
                (0.0, -34.0),
                (26.0, -4.0),
                (40.0, -18.0 - scrabble),
                18.0,
                fur.body,
            );
            body(&mut b, &fur, 2.0, -62.0, 30.0, 52.0);
            for (from, to) in [
                ((8.0, -92.0), (44.0, -112.0 + scrabble)),
                ((6.0, -66.0), (42.0, -72.0 - scrabble)),
            ] {
                limb(&mut b, from, (26.0, from.1 - 4.0), to, 15.0, fur.body);
                b.oval(to.0, to.1, 11.0, 10.0, fur.pale);
            }
            head(&mut b, &fur, -6.0, -132.0, Eyes::Wide, k.act == Act::Stuck);
        }
        Act::Spin => {
            // Round and round: it faces one way, then the other.
            let turn = if (k.since * 5.0).fract() < 0.5 {
                1.0
            } else {
                -1.0
            };
            let mut b = b.about(point(0.0, 0.0), 1.0, turn);
            standing(
                &mut b,
                &fur,
                (k.since * 30.0).sin() * 14.0,
                28.0,
                Eyes::Wide,
                0.0,
            );
        }
        Act::Sneeze => {
            let snap = (k.since * 5.0).sin().max(0.0);
            sitting(
                &mut b,
                &fur,
                time,
                None,
                Eyes::Shut,
                -10.0 * snap + 6.0 * (1.0 - snap),
            );
        }
        Act::Startle => standing(&mut b, &fur, 8.0, 0.0, Eyes::Wide, 1.0),
        Act::Crouch => {
            // The wiggle before the pounce.
            let wiggle = (k.since * 17.0).sin() * 5.0;
            limb(
                &mut b,
                (-54.0, -36.0),
                (-100.0, -30.0),
                (-96.0 + wiggle * 3.0, -58.0),
                16.0,
                fur.body,
            );
            body(&mut b, &fur, -18.0 + wiggle, -34.0, 52.0, 27.0);
            b.oval(-46.0 - wiggle, -12.0, 24.0, 13.0, fur.body);
            for x in [34.0, 58.0] {
                b.oval(x, -7.0, 14.0, 8.0, fur.pale);
            }
            head(&mut b, &fur, 38.0, -42.0, Eyes::Wide, false);
        }
        Act::Nap => curled(&mut b, &fur, time),
        Act::Stretch => {
            limb(
                &mut b,
                (-58.0, -70.0),
                (-100.0, -100.0),
                (-76.0, -130.0),
                16.0,
                fur.body,
            );
            limb(
                &mut b,
                (-46.0, -56.0),
                (-52.0, -28.0),
                (-46.0, -6.0),
                18.0,
                fur.body,
            );
            limb(
                &mut b,
                (20.0, -30.0),
                (50.0, -8.0),
                (88.0, -6.0),
                17.0,
                fur.body,
            );
            body(&mut b, &fur, -16.0, -48.0, 54.0, 28.0);
            head(&mut b, &fur, 48.0, -44.0, Eyes::Shut, false);
        }
        Act::Sit | Act::Shelter => sitting(&mut b, &fur, time, None, blink, 0.0),
        Act::Watch => sitting(&mut b, &fur, time, None, Eyes::Wide, 4.0),
        Act::Petted => {
            let lean = (time * 2.6).sin() * 6.0;
            sitting(&mut b, &fur, time * 2.0, None, Eyes::Shut, 8.0 + lean);
        }
        Act::Groom => {
            let lick = (time * 6.0).sin() * 7.0;
            sitting(
                &mut b,
                &fur,
                time * 0.4,
                Some((40.0, -90.0 + lick)),
                Eyes::Shut,
                -4.0,
            );
        }
        Act::Bat | Act::Push => {
            let swipe = (k.since * 7.0).sin().max(0.0);
            let paw = (48.0 + swipe * 34.0, -20.0 - swipe * 26.0);
            sitting(&mut b, &fur, time * 2.0, Some(paw), Eyes::Wide, 4.0);
        }
        Act::Reach => {
            let swipe = (k.since * 8.0).sin() * 20.0;
            limb(
                &mut b,
                (-18.0, -20.0),
                (-80.0, -6.0),
                (-88.0, -50.0),
                17.0,
                fur.body,
            );
            limb(
                &mut b,
                (-12.0, -40.0),
                (-22.0, -18.0),
                (-12.0, -6.0),
                20.0,
                fur.body,
            );
            b.oval(2.0, -78.0, 29.0, 56.0, fur.body);
            b.spot(10.0, -74.0, 16.0, 38.0, fur.pale, 1.0);
            head(&mut b, &fur, 8.0, -146.0, Eyes::Wide, false);
            for side in [-1.0, 1.0] {
                let paw = (8.0 + side * 36.0, -198.0 + swipe * side);
                limb(
                    &mut b,
                    (8.0 + side * 18.0, -112.0),
                    (8.0 + side * 44.0, -140.0),
                    paw,
                    15.0,
                    fur.body,
                );
                b.oval(paw.0, paw.1, 11.0, 10.0, fur.pale);
            }
        }
        Act::Carton => {
            // Only the head and the paws show over the carton's edge.
            let bob = if (k.since % 7.0) < 2.0 { 22.0 } else { 0.0 };
            head(&mut b, &fur, 0.0, -82.0 + bob, blink, false);
            if bob == 0.0 {
                for x in [-28.0, 28.0] {
                    b.oval(x, -54.0, 13.0, 11.0, fur.pale);
                }
            }
        }
        Act::Mat => {
            let flick = (time * 3.4).sin() * 22.0;
            limb(
                &mut b,
                (-60.0, -14.0),
                (-108.0, -12.0),
                (-112.0 + flick * 0.4, -52.0 + flick),
                17.0,
                fur.body,
            );
            // The mat, humped over the kitten.
            let hump = {
                let mut p = PathBuilder::new();
                p.move_to(-90.0, 8.0);
                p.cubic_to(-60.0, -64.0, 40.0, -66.0, 84.0, 6.0);
                p.close();
                p.finish()
            };
            b.shape(hump, 0x9c6b45);
            b.fill(oval(58.0, -4.0, 24.0, 11.0), 0x3b261a, 1.0);
            for x in [50.0, 68.0] {
                b.spot(x, -5.0, 5.0, 6.0, fur.eye, 1.0);
            }
        }
    }
}

struct Dress {
    top: u32,
    legs: u32,
    hair: u32,
    /// Height against a grown person's.
    height: f32,
}

fn dress(who: Who) -> Dress {
    let (top, legs, hair, height) = match who {
        Who::Mail => (0x5b7fb5, 0x35476b, 0x5a3a26, 1.0),
        Who::Child => (0xe8b23a, 0x4f7f86, 0x3b2a20, 0.68),
        Who::Jogger => (0xd9536a, 0x2f2f3a, 0x8a4a2a, 1.02),
        Who::Neighbor => (0x8a6aa8, 0x6b5a52, 0xd9d6d0, 0.94),
        Who::Owner => (0x6f9a6a, 0x4a5a7a, 0x7a4a30, 1.0),
    };
    Dress {
        top,
        legs,
        hair,
        height,
    }
}

const SKIN: u32 = 0xf0c29c;

pub(super) fn person(b: &mut Brush, porch: &Porch, p: &Person) {
    let d = dress(p.who);
    let size = p.size() * d.height;
    b.spot(p.at.x, p.at.y + 2.0, 70.0 * size, 13.0 * size, INK, 0.25);
    let mut b = b.about(p.at, size, p.facing);
    let kneeling = p.doing == Doing::Petting;
    let stride = if p.who == Who::Jogger { 26.0 } else { 20.0 };
    let swing = if p.moving() {
        (p.stride / stride).sin() * if p.who == Who::Jogger { 70.0 } else { 44.0 }
    } else {
        0.0
    };
    let bob = swing.abs() * 0.12;
    // How far the body comes down to kneel.
    let low = if kneeling {
        (p.since * 2.5).min(1.0) * 115.0
    } else {
        0.0
    };
    let hip = -190.0 + low - bob;
    if kneeling && low > 60.0 {
        limb(
            &mut b,
            (-6.0, hip),
            (-20.0, -10.0),
            (-90.0, -12.0),
            36.0,
            d.legs,
        );
        limb(
            &mut b,
            (6.0, hip),
            (84.0, hip - 30.0),
            (62.0, -10.0),
            36.0,
            d.legs,
        );
        b.oval(74.0, -8.0, 26.0, 13.0, INK);
    } else {
        for side in [-1.0, 1.0] {
            let step = swing * side;
            let foot = (side * 14.0 + step, -10.0 - (step * 0.4).max(0.0));
            limb(
                &mut b,
                (side * 14.0, hip),
                (side * 16.0 + step * 0.7, -96.0),
                foot,
                34.0,
                d.legs,
            );
            b.oval(foot.0 + 10.0, foot.1 + 2.0, 26.0, 13.0, INK);
        }
    }
    let shoulder = hip - 150.0;
    // The far arm.
    limb(
        &mut b,
        (-24.0, shoulder + 24.0),
        (-44.0 - swing * 0.4, shoulder + 90.0),
        (-30.0 - swing, shoulder + 140.0),
        24.0,
        d.top,
    );
    let torso = {
        let mut path = PathBuilder::new();
        path.move_to(-46.0, hip + 12.0);
        path.quad_to(-58.0, shoulder - 6.0, 0.0, shoulder - 8.0);
        path.quad_to(58.0, shoulder - 6.0, 46.0, hip + 12.0);
        path.close();
        path.finish()
    };
    b.shape(torso, d.top);
    if p.who == Who::Mail {
        b.line(
            &[(-30.0, shoulder + 6.0), (36.0, hip - 30.0)],
            0x6b4a36,
            11.0,
        );
        b.block(14.0, hip - 46.0, 70.0, 58.0, 0x8a5c3c);
        b.block(26.0, hip - 58.0, 40.0, 20.0, 0xf6efe2);
    }

    // The head.
    let head_y = shoulder - 58.0;
    let lean = if kneeling { 20.0 } else { 0.0 };
    b.oval(lean, head_y, 46.0, 50.0, SKIN);
    b.spot(lean - 14.0, head_y - 30.0, 42.0, 30.0, d.hair, 1.0);
    b.spot(lean - 34.0, head_y - 4.0, 18.0, 34.0, d.hair, 1.0);
    match p.who {
        Who::Mail => {
            b.oval(lean, head_y - 40.0, 48.0, 20.0, 0x35476b);
            b.block(lean + 24.0, head_y - 36.0, 40.0, 10.0, 0x35476b);
        }
        Who::Neighbor => b.oval(lean - 46.0, head_y - 24.0, 20.0, 20.0, d.hair),
        Who::Child => b.oval(lean - 44.0, head_y - 30.0, 17.0, 30.0, d.hair),
        _ => {}
    }
    b.spot(lean + 20.0, head_y - 4.0, 4.5, 6.0, INK, 1.0);
    b.line(
        &[
            (lean + 16.0, head_y + 20.0),
            (lean + 27.0, head_y + 24.0),
            (lean + 37.0, head_y + 18.0),
        ],
        INK,
        3.0,
    );
    b.spot(lean + 14.0, head_y + 10.0, 10.0, 7.0, 0xe77f88, 0.55);

    // The near arm, stroking the kitten or holding the broom.
    let hand = match p.doing {
        // Up to where the kitten is.
        Doing::Lifting => {
            let held = porch.kitten.lift.min(super::PERCH);
            (96.0, shoulder - 130.0 + (super::PERCH - held) * 0.5)
        }
        Doing::Petting => {
            // The kitten's head, in this person's own measure.
            let reach = ((porch.kitten.at.x - p.at.x).abs() / size - 24.0).clamp(50.0, 160.0);
            let stroke = (p.since * 3.4).sin();
            (reach + stroke * 16.0, -118.0 + stroke.abs() * -14.0)
        }
        Doing::Sweeping => (44.0, -180.0),
        _ => (32.0 + swing, shoulder + 144.0),
    };
    let elbow = (
        (24.0 + hand.0) / 2.0 + 16.0,
        (shoulder + 30.0 + hand.1) / 2.0 + 22.0,
    );
    limb(&mut b, (24.0, shoulder + 26.0), elbow, hand, 24.0, d.top);
    b.oval(hand.0, hand.1, 15.0, 14.0, SKIN);
}
