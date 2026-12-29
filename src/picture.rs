//! Draws the porch without a window and saves it, to look at a change:
//! `cargo test --release -- --ignored`. The pictures are target/picture-*.png.

use crate::porch::{Act, Clock, Coat, Goal, Painter, Porch, Rules};
use std::time::Instant;

fn porch(seed: u64, coat: Coat, month: u16, hour: f32) -> Porch {
    let rules = Rules {
        playfulness: 1.0,
        visitors: 2.0,
        coat: Some(coat),
        hour: Some(hour),
    };
    Porch::new(rules, 16.0 / 9.0, seed, Clock { month, hour })
}

fn save(porch: &Porch, name: &str) {
    let mut painter = Painter::new(porch, 1080).unwrap();
    let started = Instant::now();
    painter.paint(porch);
    let first = started.elapsed();
    let started = Instant::now();
    painter.paint(porch);
    println!("{name}: first {first:?}, then {:?}", started.elapsed());
    let path = format!("{}/target/picture-{name}.png", env!("CARGO_MANIFEST_DIR"));
    painter.frame.save_png(path).unwrap();
}

/// Runs the porch until `ready`, or for ten minutes.
fn until(porch: &mut Porch, ready: impl Fn(&Porch) -> bool) -> bool {
    (0..30 * 600).any(|_| {
        porch.step(1.0 / 30.0);
        ready(porch)
    })
}

#[test]
#[ignore = "is for looking at"]
fn porches_draw_pictures() {
    let mut day = porch(3, Coat::Orange, 5, 12.0);
    until(&mut day, |p| p.time > 8.0);
    save(&day, "day");
    assert!(until(&mut day, |p| p.kitten.act == Act::Petted
        && p.kitten.since > 2.0));
    save(&day, "petted");
    assert!(until(&mut day, |p| p.pot_tipped && p.prints.len() > 6));
    save(&day, "mischief");

    let mut night = porch(8, Coat::Gray, 7, 23.0);
    until(&mut night, |p| p.kitten.act == Act::Nap && p.time > 20.0);
    save(&night, "night");

    let mut winter = porch(5, Coat::Calico, 12, 12.0);
    until(&mut winter, |p| {
        p.kitten.act == Act::Carton && p.kitten.since > 3.0
    });
    save(&winter, "winter");

    let mut autumn = porch(21, Coat::Black, 10, 18.9);
    until(&mut autumn, |p| {
        p.kitten.act == Act::Reach && p.kitten.since > 1.0
    });
    save(&autumn, "autumn");

    for (name, act) in [
        ("bird", Act::Crouch),
        ("leap", Act::Leap),
        ("stuck", Act::Stuck),
        ("lifted", Act::Rescued),
        ("bag", Act::Bag),
        ("zoom", Act::Zoom),
    ] {
        let found = (0..20).any(|seed| {
            let mut p = porch(seed, Coat::Orange, 5, 12.0);
            let ready = until(&mut p, |p| {
                let k = &p.kitten;
                k.act == act
                    && match act {
                        Act::Crouch => k.goal == Goal::Bird && k.since > 0.2,
                        Act::Leap => k.goal == Goal::Bird && k.since > 0.33,
                        Act::Stuck => p.people.iter().any(|w| w.rescuer && w.at.y > 700.0),
                        Act::Rescued => k.since > 0.5,
                        Act::Bag => k.since > 4.0,
                        _ => k.since > 0.3,
                    }
            });
            if ready {
                save(&p, name);
            }
            ready
        });
        assert!(found, "never saw {name}");
    }

    // Every pose, side by side on one porch each.
    let poses = [
        ("walk", Act::Walk),
        ("groom", Act::Groom),
        ("stretch", Act::Stretch),
        ("crouch", Act::Crouch),
        ("mat", Act::Mat),
        ("startle", Act::Startle),
        ("bat", Act::Bat),
        ("spin", Act::Spin),
        ("sneeze", Act::Sneeze),
    ];
    for (name, act) in poses {
        let mut p = porch(2, Coat::Orange, 5, 12.0);
        p.kitten.act = act;
        p.kitten.since = 0.6;
        if act == Act::Mat {
            p.kitten.at = p.layout.mat;
        }
        save(&p, name);
    }
}

#[test]
#[ignore = "is for looking at"]
fn new_gags_draw_pictures() {
    for (name, act, since) in [
        ("spin", Act::Spin, 0.05),
        ("spin2", Act::Spin, 0.15),
        ("sneeze", Act::Sneeze, 0.1),
        ("sneeze2", Act::Sneeze, 0.4),
    ] {
        let mut p = porch(2, Coat::Orange, 5, 12.0);
        p.kitten.act = act;
        p.kitten.since = since;
        save(&p, name);
    }
}
