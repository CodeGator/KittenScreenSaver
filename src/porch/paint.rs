//! Paints the porch: the scenery once, then everything that moves over a copy of it.

use super::visitors::Doing;
use super::{Act, Clock, FLOOR, Goal, HEIGHT, Person, Point, Porch, point};
use tiny_skia::*;

/// The outline everything is drawn with.
pub(super) const INK: u32 = 0x4a3428;

/// A canvas that draws in the porch's units, under the present light.
pub(super) struct Brush<'a> {
    pub pixmap: &'a mut Pixmap,
    pub transform: Transform,
    /// What each color channel is multiplied by.
    pub light: [f32; 3],
}

impl Brush<'_> {
    fn paint(&self, rgb: u32, alpha: f32) -> Paint<'static> {
        let channel = |shift: u32, light: f32| (((rgb >> shift) & 0xff) as f32 * light) as u8;
        let mut paint = Paint::default();
        paint.set_color_rgba8(
            channel(16, self.light[0]),
            channel(8, self.light[1]),
            channel(0, self.light[2]),
            (alpha.clamp(0.0, 1.0) * 255.0) as u8,
        );
        paint.anti_alias = true;
        paint
    }

    /// The same brush, drawing about `origin`, scaled and perhaps mirrored.
    pub fn about(&mut self, origin: Point, size: f32, facing: f32) -> Brush<'_> {
        let transform = self
            .transform
            .pre_translate(origin.x, origin.y)
            .pre_scale(size * facing, size);
        Brush {
            pixmap: self.pixmap,
            transform,
            light: self.light,
        }
    }

    pub fn fill(&mut self, path: Option<Path>, rgb: u32, alpha: f32) {
        if let Some(path) = path {
            let paint = self.paint(rgb, alpha);
            self.pixmap
                .fill_path(&path, &paint, FillRule::Winding, self.transform, None);
        }
    }

    pub fn stroke(&mut self, path: Option<Path>, rgb: u32, width: f32, alpha: f32) {
        if let Some(path) = path {
            let paint = self.paint(rgb, alpha);
            let stroke = Stroke {
                width,
                line_cap: LineCap::Round,
                line_join: LineJoin::Round,
                ..Default::default()
            };
            self.pixmap
                .stroke_path(&path, &paint, &stroke, self.transform, None);
        }
    }

    /// Filled, with the outline round it.
    pub fn shape(&mut self, path: Option<Path>, rgb: u32) {
        self.fill(path.clone(), rgb, 1.0);
        self.stroke(path, INK, 3.0, 0.75);
    }

    pub fn oval(&mut self, x: f32, y: f32, rx: f32, ry: f32, rgb: u32) {
        self.shape(oval(x, y, rx, ry), rgb);
    }

    pub fn spot(&mut self, x: f32, y: f32, rx: f32, ry: f32, rgb: u32, alpha: f32) {
        self.fill(oval(x, y, rx, ry), rgb, alpha);
    }

    pub fn block(&mut self, x: f32, y: f32, w: f32, h: f32, rgb: u32) {
        self.shape(rect(x, y, w, h), rgb);
    }

    pub fn flat(&mut self, x: f32, y: f32, w: f32, h: f32, rgb: u32, alpha: f32) {
        self.fill(rect(x, y, w, h), rgb, alpha);
    }

    pub fn line(&mut self, points: &[(f32, f32)], rgb: u32, width: f32) {
        self.stroke(polyline(points, false), rgb, width, 1.0);
    }

    pub fn polygon(&mut self, points: &[(f32, f32)], rgb: u32) {
        self.shape(polyline(points, true), rgb);
    }

    /// A soft round light, not dimmed by the night.
    pub fn glow(&mut self, x: f32, y: f32, radius: f32, rgb: u32, alpha: f32) {
        let color = |a: f32| {
            Color::from_rgba8(
                (rgb >> 16) as u8,
                (rgb >> 8) as u8,
                rgb as u8,
                (a.clamp(0.0, 1.0) * 255.0) as u8,
            )
        };
        let Some(shader) = RadialGradient::new(
            Point2::from_xy(x, y),
            Point2::from_xy(x, y),
            radius,
            vec![
                GradientStop::new(0.0, color(alpha)),
                GradientStop::new(1.0, color(0.0)),
            ],
            SpreadMode::Pad,
            Transform::identity(),
        ) else {
            return;
        };
        let paint = Paint {
            shader,
            ..Default::default()
        };
        if let Some(path) = oval(x, y, radius, radius) {
            self.pixmap
                .fill_path(&path, &paint, FillRule::Winding, self.transform, None);
        }
    }
}

type Point2 = tiny_skia::Point;

pub(super) fn oval(x: f32, y: f32, rx: f32, ry: f32) -> Option<Path> {
    PathBuilder::from_oval(Rect::from_xywh(x - rx, y - ry, 2.0 * rx, 2.0 * ry)?)
}

fn rect(x: f32, y: f32, w: f32, h: f32) -> Option<Path> {
    Rect::from_xywh(x, y, w, h).map(PathBuilder::from_rect)
}

fn polyline(points: &[(f32, f32)], close: bool) -> Option<Path> {
    let mut path = PathBuilder::new();
    let mut points = points.iter();
    let &(x, y) = points.next()?;
    path.move_to(x, y);
    for &(x, y) in points {
        path.line_to(x, y);
    }
    if close {
        path.close();
    }
    path.finish()
}

/// What the scenery was painted for.
#[derive(PartialEq)]
struct Made {
    month: u16,
    /// The night, in steps fine enough not to be seen.
    night: u8,
}

pub struct Painter {
    pub frame: Pixmap,
    /// The sky, which the clouds drift over.
    backdrop: Pixmap,
    /// What is fixed in front of the sky, clear where the sky shows.
    scenery: Pixmap,
    made: Option<Made>,
    /// Pixels to a unit.
    scale: f32,
}

fn made_for(clock: Clock) -> Made {
    Made {
        month: clock.month,
        night: (clock.night() * 60.0) as u8,
    }
}

/// How the night colors everything.
fn light(night: f32) -> [f32; 3] {
    [1.0 - 0.62 * night, 1.0 - 0.56 * night, 1.0 - 0.38 * night]
}

fn blend(from: u32, to: u32, share: f32) -> u32 {
    let mix = |shift: u32| {
        let (a, b) = (
            ((from >> shift) & 0xff) as f32,
            ((to >> shift) & 0xff) as f32,
        );
        ((a + (b - a) * share) as u32) << shift
    };
    mix(16) | mix(8) | mix(0)
}

impl Painter {
    pub fn new(porch: &Porch, rows: u32) -> Result<Self, String> {
        let scale = rows as f32 / HEIGHT;
        let width = (porch.layout.width * scale).round().max(1.0) as u32;
        let make = || Pixmap::new(width, rows).ok_or("There is not enough memory for the picture.");
        Ok(Self {
            frame: make()?,
            backdrop: make()?,
            scenery: make()?,
            made: None,
            scale,
        })
    }

    pub fn paint(&mut self, porch: &Porch) {
        let wanted = made_for(porch.clock);
        if self.made.as_ref() != Some(&wanted) {
            let night = porch.clock.night();
            let transform = Transform::from_scale(self.scale, self.scale);
            let mut brush = Brush {
                pixmap: &mut self.backdrop,
                transform,
                light: light(night),
            };
            sky(&mut brush, porch);
            self.scenery.fill(Color::TRANSPARENT);
            let mut brush = Brush {
                pixmap: &mut self.scenery,
                transform,
                light: light(night),
            };
            scenery(&mut brush, porch);
            self.made = Some(wanted);
        }
        self.frame.data_mut().copy_from_slice(self.backdrop.data());
        let night = porch.clock.night();
        let mut brush = Brush {
            pixmap: &mut self.frame,
            transform: Transform::from_scale(self.scale, self.scale),
            light: light(night),
        };
        drifting(&mut brush, porch);
        self.frame.draw_pixmap(
            0,
            0,
            self.scenery.as_ref(),
            &PixmapPaint::default(),
            Transform::identity(),
            None,
        );
        let mut brush = Brush {
            pixmap: &mut self.frame,
            transform: Transform::from_scale(self.scale, self.scale),
            light: light(night),
        };
        moving(&mut brush, porch);
    }
}

// ----- the scenery, which does not move -----

fn scenery(b: &mut Brush, porch: &Porch) {
    let l = porch.layout;
    let clock = porch.clock;
    // Hills, and the neighbors' houses across the street.
    let (grass, far) = if clock.winter() {
        (0xe4ecf2, 0xc3d2de)
    } else if clock.autumn() {
        (0xb3a552, 0x8f9a62)
    } else {
        (0x86b657, 0x7ba276)
    };
    let mut x = -100.0;
    while x < l.width + 200.0 {
        b.spot(x, 520.0, 330.0, 150.0, far, 1.0);
        x += 430.0;
    }
    let mut x = l.wall + 60.0;
    for (i, wall) in [0xd9a48f, 0xa9c2d1, 0xe6d3a3, 0xb9c9a1, 0xc9b1c9]
        .iter()
        .cycle()
        .enumerate()
    {
        if x > l.width {
            break;
        }
        neighbor(b, porch, x, i, *wall);
        // A tree between the houses.
        let leaves = if clock.winter() {
            None
        } else if clock.autumn() {
            Some(0xd9822f)
        } else {
            Some(0x5f9648)
        };
        b.line(&[(x + 215.0, 530.0), (x + 215.0, 440.0)], 0x6b4a36, 16.0);
        match leaves {
            Some(color) => {
                b.oval(x + 215.0, 420.0, 52.0, 58.0, color);
                b.spot(x + 198.0, 402.0, 24.0, 24.0, 0xffffff, 0.12);
            }
            None => {
                for (dx, dy) in [(-44.0, -52.0), (38.0, -60.0), (0.0, -86.0)] {
                    b.line(
                        &[(x + 215.0, 452.0), (x + 215.0 + dx, 440.0 + dy)],
                        0x6b4a36,
                        8.0,
                    );
                }
            }
        }
        x += 290.0;
    }

    // The yard, the sidewalk and the street's curb.
    b.flat(0.0, 520.0, l.width, FLOOR - 520.0, grass, 1.0);
    b.flat(0.0, 570.0, l.width, 40.0, 0xc9c4bb, 1.0);
    b.flat(0.0, 608.0, l.width, 6.0, 0x99948c, 1.0);
    let mut x = 40.0;
    while x < l.width {
        b.line(&[(x, 570.0), (x - 12.0, 608.0)], 0x99948c, 3.0);
        x += 120.0;
    }
    // The path down from the steps.
    b.polygon(
        &[
            (l.steps - 40.0, 608.0),
            (l.steps + 40.0, 608.0),
            (l.steps + 110.0, FLOOR),
            (l.steps - 110.0, FLOOR),
        ],
        0xd6cbb8,
    );

    // The porch floor, board by board.
    let mut y = FLOOR;
    let mut tall = 30.0;
    let mut row = 0;
    while y < HEIGHT {
        let wood = if row % 2 == 0 { 0xc08a5c } else { 0xb78053 };
        b.flat(0.0, y, l.width, tall + 1.0, wood, 1.0);
        b.line(&[(0.0, y), (l.width, y)], 0x8a5c3c, 3.0);
        let mut x = ((row * 331) % 700) as f32;
        while x < l.width {
            b.line(&[(x, y), (x, y + tall)], 0x8a5c3c, 3.0);
            x += 700.0;
        }
        y += tall;
        tall += 6.0;
        row += 1;
    }

    house(b, porch);
    // The porch roof's beam.
    b.block(-10.0, -10.0, l.width + 20.0, 62.0, 0xf1e9da);
    b.flat(0.0, 38.0, l.width, 14.0, 0xd8cdb9, 1.0);
}

/// One of the houses across the street, with its left edge at `x`. Its feet are at 520.
fn neighbor(b: &mut Brush, porch: &Porch, x: f32, i: usize, wall: u32) {
    let clock = porch.clock;
    let night = clock.night();
    let tall = 100.0 + (i % 3) as f32 * 14.0;
    let top = 520.0 - tall;
    let snowy = clock.winter();
    let shade = |rgb: u32| blend(rgb, 0x000000, 0.14);

    // A chimney, behind the roof.
    if i.is_multiple_of(2) {
        b.block(x + 128.0, top - 62.0, 22.0, 56.0, 0x9a6a58);
        b.block(x + 124.0, top - 70.0, 30.0, 10.0, 0x7e5446);
        if snowy {
            b.flat(x + 124.0, top - 76.0, 30.0, 8.0, 0xf4f8fb, 1.0);
        }
    }
    b.block(x, top, 170.0, tall, wall);
    // Siding.
    let mut y = top + 14.0;
    while y < 518.0 {
        b.line(&[(x + 2.0, y), (x + 168.0, y)], shade(wall), 2.0);
        y += 14.0;
    }
    // The roof, with its shingles and the shadow it throws.
    let roof = if snowy { 0xf4f8fb } else { 0x8d5b4c };
    b.polygon(
        &[(x - 18.0, top), (x + 85.0, top - 70.0), (x + 188.0, top)],
        roof,
    );
    if !snowy {
        for row in 1..4 {
            let f = row as f32 * 0.22;
            let y = top - 70.0 * f;
            let half = 103.0 * (1.0 - f);
            b.line(
                &[(x + 85.0 - half, y), (x + 85.0 + half, y)],
                shade(roof),
                2.5,
            );
        }
    }
    b.flat(x, top, 170.0, 8.0, 0x000000, 0.18);

    // The door, with a step and a lamp.
    let door = [0x4f7f8f, 0xa8473f, 0x5b7a4a][i % 3];
    b.block(x + 66.0, 520.0 - 62.0, 38.0, 62.0, door);
    b.block(x + 73.0, 520.0 - 52.0, 24.0, 20.0, shade(door));
    b.oval(x + 98.0, 520.0 - 30.0, 3.0, 3.0, 0xe3c262);
    b.block(x + 60.0, 516.0, 50.0, 6.0, 0xb5afa5);
    b.oval(x + 118.0, 520.0 - 52.0, 5.0, 7.0, 0xfff1c4);
    if night > 0.4 {
        b.glow(x + 118.0, 520.0 - 52.0, 34.0, 0xffd98a, night);
    }

    // Windows, with frames, panes, sills and, on some houses, shutters.
    for window in [26.0, 110.0] {
        let (wx, wy) = (x + window, top + 22.0);
        if i % 2 == 1 {
            b.block(wx - 11.0, wy, 9.0, 40.0, door);
            b.block(wx + 38.0, wy, 9.0, 40.0, door);
        }
        b.block(wx - 3.0, wy - 3.0, 40.0, 42.0, 0xf3ead8);
        b.block(wx, wy, 34.0, 36.0, 0x7d93a3);
        b.flat(wx, wy, 34.0, 14.0, 0xffffff, 0.18);
        b.line(&[(wx + 17.0, wy), (wx + 17.0, wy + 36.0)], 0xf3ead8, 3.0);
        b.line(&[(wx, wy + 18.0), (wx + 34.0, wy + 18.0)], 0xf3ead8, 3.0);
        b.block(wx - 6.0, wy + 38.0, 46.0, 6.0, 0xe4d9c3);
        if night > 0.4 && (i + window as usize).is_multiple_of(2) {
            b.glow(wx + 17.0, wy + 18.0, 40.0, 0xffd98a, night);
        }
    }
    // Shrubs along the front.
    let leaf = if clock.winter() {
        0xdfe7ea
    } else if clock.autumn() {
        0x9a8a3a
    } else {
        0x4f8a46
    };
    for bush in [10.0, 140.0] {
        b.oval(x + bush, 512.0, 20.0, 14.0, leaf);
    }
}

fn sky(b: &mut Brush, porch: &Porch) {
    let l = porch.layout;
    let night = porch.clock.night();
    let dusk = 1.0 - (2.0 * night - 1.0).abs();
    let top = blend(blend(0x8cc7ee, 0x131c3d, night), 0x6c6aa8, dusk * 0.6);
    let low = blend(blend(0xdcf0f8, 0x2a3862, night), 0xf7b58a, dusk * 0.8);
    // The sky makes its own light, so the night's dimming is taken off it.
    let dimmed = b.light;
    b.light = [1.0; 3];
    for band in 0..26 {
        let color = blend(top, low, band as f32 / 25.0);
        b.flat(0.0, band as f32 * 20.0, l.width, 21.0, color, 1.0);
    }
    if night > 0.5 {
        for i in 0..90u32 {
            let x = (i.wrapping_mul(2_654_435_761) % 10_000) as f32 / 10_000.0 * l.width;
            let y = 60.0 + (i.wrapping_mul(40_503) % 330) as f32;
            b.spot(x, y, 2.2, 2.2, 0xffffff, (night - 0.5) * 1.6);
        }
        b.glow(l.width * 0.77, 140.0, 110.0, 0xcfd8ff, night * 0.5);
        b.spot(l.width * 0.77, 140.0, 38.0, 38.0, 0xf6f2d8, night);
    } else {
        b.glow(l.width * 0.77, 140.0, 150.0, 0xfff2b0, 0.8);
        b.spot(l.width * 0.77, 140.0, 40.0, 40.0, 0xffe88a, 1.0);
    }
    b.light = dimmed;
}

/// The clouds drifting over the sky, and the stars twinkling in it.
fn drifting(b: &mut Brush, porch: &Porch) {
    let l = porch.layout;
    let night = porch.clock.night();
    let time = porch.time;
    if night > 0.5 {
        for i in (0..90u32).step_by(3) {
            let x = (i.wrapping_mul(2_654_435_761) % 10_000) as f32 / 10_000.0 * l.width;
            let y = 60.0 + (i.wrapping_mul(40_503) % 330) as f32;
            let blink = (time * 1.4 + i as f32 * 1.7).sin().max(0.0);
            b.glow(x, y, 9.0, 0xffffff, blink * (night - 0.5) * 1.6);
        }
        return;
    }
    // Each has a height, a size and a speed of its own.
    let span = l.width + 500.0;
    let clouds = [
        (0.34, 150.0, 1.0, 9.0),
        (0.58, 250.0, 0.8, 6.0),
        (0.94, 210.0, 1.2, 12.0),
        (0.12, 300.0, 0.7, 7.5),
        (0.76, 110.0, 0.6, 5.0),
    ];
    for (start, y, size, speed) in clouds {
        let x = (l.width * start + time * speed).rem_euclid(span) - 250.0;
        for (dx, dy, r) in [(-50.0, 8.0, 34.0), (0.0, -10.0, 48.0), (52.0, 10.0, 32.0)] {
            b.spot(
                x + dx * size,
                y + dy * size,
                r * 1.3 * size,
                r * size,
                0xffffff,
                0.85 * (1.0 - night * 2.0),
            );
        }
    }
}

fn house(b: &mut Brush, porch: &Porch) {
    let l = porch.layout;
    let night = porch.clock.night();
    b.block(-10.0, 40.0, l.wall + 10.0, 722.0, 0xe9c98f);
    let mut y = 84.0;
    while y < 750.0 {
        b.line(&[(0.0, y), (l.wall, y)], 0xcfae74, 3.0);
        y += 42.0;
    }
    b.block(l.wall - 16.0, 40.0, 22.0, 722.0, 0xf1e9da);

    // The door, with its little window and knob.
    let (door, wide) = (l.door, (l.wall * 0.42).min(170.0));
    b.block(
        door - wide / 2.0 - 12.0,
        268.0,
        wide + 24.0,
        494.0,
        0xf1e9da,
    );
    b.block(door - wide / 2.0, 280.0, wide, 482.0, 0x4f7f86);
    b.block(door - wide * 0.28, 320.0, wide * 0.56, 110.0, 0xbfe0ea);
    b.block(door - wide * 0.33, 480.0, wide * 0.66, 230.0, 0x46727a);
    b.oval(door + wide * 0.33, 540.0, 11.0, 11.0, 0xe7c14e);
    if porch.clock.month == 12 {
        b.stroke(oval(door, 455.0, 34.0, 34.0), 0x3f7d46, 22.0, 1.0);
        for i in 0..7 {
            let a = i as f32 * 0.9;
            b.spot(
                door + a.cos() * 34.0,
                455.0 + a.sin() * 34.0,
                6.0,
                6.0,
                0xc8362f,
                1.0,
            );
        }
        b.polygon(
            &[(door, 488.0), (door - 24.0, 510.0), (door - 4.0, 510.0)],
            0xc8362f,
        );
        b.polygon(
            &[(door, 488.0), (door + 24.0, 510.0), (door + 4.0, 510.0)],
            0xc8362f,
        );
    }

    // The porch light by the door.
    let lamp = door + wide / 2.0 + 40.0;
    b.block(lamp - 14.0, 318.0, 28.0, 46.0, 0x584236);
    b.oval(lamp, 340.0, 9.0, 15.0, 0xfff0b8);
    if night > 0.0 {
        b.glow(lamp, 340.0, 420.0, 0xffc873, 0.42 * night);
        b.glow(lamp, 340.0, 70.0, 0xfff0c0, 0.9 * night);
    }

    // The mat.
    b.polygon(
        &[
            (l.mat.x - 92.0, 774.0),
            (l.mat.x + 84.0, 774.0),
            (l.mat.x + 104.0, 812.0),
            (l.mat.x - 110.0, 812.0),
        ],
        0x9c6b45,
    );
}

fn bench(b: &mut Brush, porch: &Porch) {
    let at = porch.layout.bench;
    for x in [-150.0, 130.0] {
        b.block(at.x + x, 560.0, 20.0, 200.0, 0x6f8f6a);
    }
    for y in [578.0, 618.0] {
        b.block(at.x - 160.0, y, 320.0, 28.0, 0x85a87e);
    }
    b.block(at.x - 172.0, 690.0, 344.0, 30.0, 0x93b88b);
    for x in [-158.0, 138.0] {
        b.block(at.x + x, 718.0, 20.0, 62.0, 0x6f8f6a);
    }
}

// ----- what moves -----

/// Something standing on the floor, to be drawn after whatever is behind it.
enum Thing<'a> {
    Person(&'a Person),
    Kitten,
    Yarn,
    Basket,
    Pot,
    Carton,
    Frog,
    Pumpkin,
    Bag,
}

fn railing(b: &mut Brush, porch: &Porch) {
    let l = porch.layout;
    let spans = [(l.wall, l.steps - 130.0), (l.steps + 130.0, l.width)];
    for (from, to) in spans {
        let mut x = from + 24.0;
        while x < to - 10.0 {
            b.block(x, 638.0, 12.0, FLOOR - 632.0, 0xf1e9da);
            x += 46.0;
        }
        b.block(from, 624.0, to - from, 20.0, 0xf6efe2);
        b.block(to - 22.0, 612.0, 26.0, FLOOR - 604.0, 0xe4dac6);
        if porch.clock.winter() {
            b.flat(from, 618.0, to - from, 8.0, 0xffffff, 1.0);
        }
    }
    b.block(l.steps - 134.0, 612.0, 26.0, FLOOR - 604.0, 0xe4dac6);
}

/// The post that holds up the roof, at the right hand end.
fn post(b: &mut Brush, porch: &Porch) {
    let x = porch.layout.width - 70.0;
    b.block(x, 50.0, 46.0, 694.0, 0xf1e9da);
    b.flat(x + 30.0, 52.0, 14.0, 690.0, 0xd8cdb9, 1.0);
    b.block(x - 10.0, 726.0, 66.0, 24.0, 0xe4dac6);
}

fn chime(b: &mut Brush, porch: &Porch) {
    let x = porch.layout.chime;
    let swing = (porch.time * 5.0).sin() * porch.ring * 0.22 + (porch.time * 0.9).sin() * 0.03;
    b.line(&[(x, 50.0), (x, 120.0)], INK, 3.0);
    b.oval(x, 126.0, 52.0, 12.0, 0x8a5c3c);
    for (i, long) in [120.0, 160.0, 210.0, 145.0, 105.0].iter().enumerate() {
        let top = x + (i as f32 - 2.0) * 20.0;
        let lean = (swing + (porch.time * 6.0 + i as f32).sin() * porch.ring * 0.05) * long;
        b.line(&[(top, 134.0), (top + lean * 0.3, 190.0)], INK, 2.0);
        b.line(
            &[(top + lean * 0.3, 190.0), (top + lean, 190.0 + long)],
            0xaebfc9,
            11.0,
        );
    }
    // The clapper's sail, which the kitten is after.
    let low = x + swing * 560.0;
    b.line(&[(x, 134.0), (low, 640.0)], INK, 2.0);
    b.polygon(
        &[
            (low, 628.0),
            (low + 22.0, 656.0),
            (low, 686.0),
            (low - 22.0, 656.0),
        ],
        0xc8574a,
    );
}

fn moving(b: &mut Brush, porch: &Porch) {
    let l = porch.layout;
    let night = porch.clock.night();

    // Those out on the sidewalk go behind the railing.
    let (mut away, mut near): (Vec<&Person>, Vec<&Person>) =
        porch.people.iter().partition(|p| p.at.y < FLOOR);
    away.sort_by(|a, b| a.at.y.total_cmp(&b.at.y));
    for person in away {
        super::actors::person(b, porch, person);
    }
    railing(b, porch);
    bench(b, porch);
    post(b, porch);
    chime(b, porch);
    bird(b, porch);

    // Paw prints and thread lie flat.
    for print in &porch.prints {
        let fade = (1.0 - print.age / 600.0).min(0.8);
        let Point { x, y } = print.at;
        b.spot(x, y, 7.0, 5.0, 0x3d281c, fade);
        for toe in [-7.0, 0.0, 7.0] {
            b.spot(x + toe, y - 8.0, 2.8, 2.5, 0x3d281c, fade);
        }
    }
    if porch.pot_tipped {
        let pot = l.pot;
        b.spot(pot.x - 66.0, pot.y + 6.0, 74.0, 18.0, 0x5a3d2b, 1.0);
        for i in 0..14u32 {
            let x = pot.x - 150.0 + (i * 37 % 190) as f32;
            let y = pot.y - 6.0 + (i * 13 % 34) as f32;
            b.spot(x, y, 5.0, 3.5, 0x5a3d2b, 1.0);
        }
    }
    let thread: Vec<(f32, f32)> = porch.thread.iter().map(|p| (p.x, p.y + 16.0)).collect();
    b.line(&thread, 0xd9536a, 4.0);

    near.sort_by(|a, b| a.at.y.total_cmp(&b.at.y));
    let mut things: Vec<(f32, Thing)> = vec![
        (porch.kitten.at.y, Thing::Kitten),
        (porch.yarn.at.y, Thing::Yarn),
        (l.basket.y, Thing::Basket),
        (l.pot.y, Thing::Pot),
        // The carton is drawn just after a kitten that is in it.
        (l.carton.y + 1.0, Thing::Carton),
        // And the bag over one that is in it.
        (porch.bag.y + 1.0, Thing::Bag),
    ];
    things.extend(near.into_iter().map(|p| (p.at.y, Thing::Person(p))));
    if let Some(frog) = porch.frog {
        things.push((frog.at.y, Thing::Frog));
    }
    if matches!(porch.clock.month, 10 | 11) {
        things.push((782.0, Thing::Pumpkin));
    }
    things.sort_by(|a, b| a.0.total_cmp(&b.0));
    for (_, thing) in things {
        match thing {
            Thing::Person(person) => super::actors::person(b, porch, person),
            Thing::Kitten => super::actors::kitten(b, porch),
            Thing::Yarn => yarn(b, porch),
            Thing::Basket => basket(b, l.basket),
            Thing::Pot => pot(b, porch),
            Thing::Carton => carton(b, l.carton),
            Thing::Frog => frog(b, porch),
            Thing::Bag => bag(b, porch),
            Thing::Pumpkin => {
                let (x, y) = (l.width - 165.0, 752.0);
                for dx in [-34.0, 34.0, 0.0] {
                    b.oval(x + dx, y, 36.0, 44.0, 0xe8842c);
                }
                b.line(&[(x, y - 42.0), (x + 10.0, y - 66.0)], 0x5f7a3a, 12.0);
            }
        }
    }

    weather(b, porch);
    cries(b, porch);
    if let Some(moth) = porch.moth {
        let (x, y) = (moth.at.x, moth.at.y - moth.lift);
        let flap = 6.0 + (porch.time * 22.0).sin().abs() * 14.0;
        let wing = if porch.clock.summer() {
            0xf3a53b
        } else {
            0xf6efe2
        };
        b.oval(x - flap * 0.8, y - 3.0, flap, 13.0, wing);
        b.oval(x + flap * 0.8, y - 3.0, flap, 13.0, wing);
        b.line(&[(x, y - 9.0), (x, y + 10.0)], INK, 5.0);
    }
    // Fireflies on summer nights, out in the yard.
    if porch.clock.summer() && night > 0.6 {
        for i in 0..16 {
            let phase = porch.time * 0.3 + i as f32 * 2.4;
            let x = l.wall + (i as f32 * 0.618).fract() * (l.width - l.wall) + phase.sin() * 40.0;
            let y = 520.0 + (i * 29 % 110) as f32 + (phase * 1.7).cos() * 26.0;
            let blink = (porch.time * 1.6 + i as f32 * 1.9).sin().max(0.0);
            b.glow(x, y, 16.0, 0xf4ff8a, blink);
        }
    }
    // A sleeping kitten dreams.
    if porch.kitten.act == Act::Nap {
        for i in 0..3 {
            let along = (porch.time * 0.35 + i as f32 / 3.0).fract();
            let x = porch.kitten.at.x + porch.kitten.facing * 50.0 + along * 40.0;
            let y = porch.kitten.at.y - 70.0 - along * 90.0;
            let s = 7.0 + along * 10.0;
            let z = [
                (x - s, y - s),
                (x + s, y - s),
                (x - s, y + s),
                (x + s, y + s),
            ];
            b.stroke(polyline(&z, false), 0xffffff, 4.0, 1.0 - along);
        }
    }
    // A broom for whoever is sweeping.
    for person in porch.people.iter().filter(|p| p.doing == Doing::Sweeping) {
        let sway = (person.since * 5.0).sin() * 46.0;
        let hand = point(person.at.x + 40.0, person.at.y - 190.0);
        let end = point(person.at.x + 110.0 + sway, person.at.y);
        b.line(&[(hand.x, hand.y), (end.x, end.y - 30.0)], 0x9c6b45, 9.0);
        b.polygon(
            &[
                (end.x - 8.0, end.y - 34.0),
                (end.x + 8.0, end.y - 34.0),
                (end.x + 34.0, end.y),
                (end.x - 34.0, end.y),
            ],
            0xe7c14e,
        );
    }
}

fn bird(b: &mut Brush, porch: &Porch) {
    let Some(bird) = porch.bird else { return };
    let flying = !bird.settled();
    let y = super::RAIL - bird.up;
    // It faces the porch's left, where the trouble mostly comes from.
    let mut p = b.about(point(bird.x, y), 1.0, -1.0);
    if !flying {
        p.line(&[(-6.0, -12.0), (-6.0, 0.0)], INK, 3.0);
        p.line(&[(8.0, -12.0), (8.0, 0.0)], INK, 3.0);
    }
    p.polygon(&[(-20.0, -30.0), (-52.0, -40.0), (-46.0, -20.0)], 0x3f6fa8);
    p.oval(0.0, -28.0, 28.0, 20.0, 0x4f86c6);
    p.spot(8.0, -22.0, 17.0, 13.0, 0xf0a868, 1.0);
    p.oval(20.0, -48.0, 16.0, 15.0, 0x4f86c6);
    p.polygon(&[(33.0, -52.0), (49.0, -46.0), (33.0, -42.0)], 0xe7b23e);
    p.spot(25.0, -51.0, 3.5, 3.5, 0x1d1512, 1.0);
    let flap = if flying {
        (porch.time * 20.0).sin() * 26.0
    } else {
        0.0
    };
    p.polygon(
        &[(-16.0, -34.0), (10.0, -32.0), (-10.0, -18.0 - flap)],
        0x3f6fa8,
    );
}

/// The paper bag: lying on its side, or walking about with a kitten's back end showing.
fn bag(b: &mut Brush, porch: &Porch) {
    let at = porch.bag;
    let k = &porch.kitten;
    b.spot(at.x, at.y + 4.0, 84.0, 12.0, INK, 0.25);
    if k.act == Act::Bag {
        let waddle = (k.stride / 9.0).sin();
        let mut p = b.about(point(at.x, at.y - waddle.abs() * 7.0), 1.0, k.facing);
        p.transform = p.transform.pre_concat(Transform::from_rotate(waddle * 5.0));
        p.polygon(
            &[
                (-56.0, -6.0),
                (-48.0, -112.0),
                (-22.0, -100.0),
                (4.0, -116.0),
                (34.0, -102.0),
                (58.0, -112.0),
                (66.0, -6.0),
            ],
            0xc49a6c,
        );
        p.line(&[(30.0, -100.0), (36.0, -10.0)], 0xa57d52, 4.0);
    } else {
        b.polygon(
            &[
                (at.x - 70.0, at.y - 66.0),
                (at.x + 78.0, at.y - 54.0),
                (at.x + 82.0, at.y),
                (at.x - 70.0, at.y + 4.0),
            ],
            0xc49a6c,
        );
        b.oval(at.x - 70.0, at.y - 31.0, 17.0, 35.0, 0x7a5a3c);
        b.line(
            &[(at.x + 44.0, at.y - 54.0), (at.x + 50.0, at.y - 2.0)],
            0xa57d52,
            4.0,
        );
    }
}

/// Little marks: the chatter at a bird, the yowls from up the post, and the dust of a dash.
fn cries(b: &mut Brush, porch: &Porch) {
    let k = &porch.kitten;
    let Point { x, y } = k.at;
    let way = k.facing;
    let mut burst = |x: f32, y: f32, side: f32, long: f32| {
        for (dx, dy) in [(1.0, -0.7), (1.2, 0.0), (1.0, 0.7)] {
            let from = (x + side * dx * 14.0, y + dy * 14.0);
            let to = (x + side * dx * (14.0 + long), y + dy * (14.0 + long));
            b.line(&[from, to], 0xffffff, 7.0);
            b.line(&[from, to], INK, 3.0);
        }
    };
    match k.act {
        Act::Crouch if k.goal == Goal::Bird && (k.since * 3.0).fract() < 0.5 => {
            burst(x + way * 90.0, y - 50.0, way, 12.0);
        }
        Act::Stuck if (porch.time * 0.9).fract() < 0.6 => {
            let top = y - k.lift;
            burst(x - 40.0, top - 140.0, -1.0, 26.0);
        }
        Act::Zoom => {
            for (i, back) in [90.0, 130.0, 165.0].iter().enumerate() {
                let dust = 16.0 - i as f32 * 4.0;
                b.spot(
                    x - way * back,
                    y - 8.0 - i as f32 * 7.0,
                    dust,
                    dust,
                    0xe8dcc8,
                    0.8,
                );
                let high = y - 30.0 - i as f32 * 26.0;
                b.line(
                    &[(x - way * 80.0, high), (x - way * (back + 20.0), high)],
                    0xffffff,
                    4.0,
                );
            }
        }
        _ => {}
    }
}

fn yarn(b: &mut Brush, porch: &Porch) {
    let Point { x, y } = porch.yarn.at;
    b.spot(x, y + 20.0, 30.0, 7.0, INK, 0.25);
    b.oval(x, y - 4.0, 26.0, 26.0, 0xd9536a);
    let mut ball = b.about(point(x, y - 4.0), 1.0, 1.0);
    ball.transform = ball
        .transform
        .pre_concat(Transform::from_rotate(porch.yarn.spin.to_degrees()));
    for bend in [-12.0, 0.0, 12.0] {
        ball.line(
            &[(-20.0, bend - 6.0), (0.0, bend + 4.0), (20.0, bend - 2.0)],
            0xa83a50,
            3.0,
        );
    }
}

fn basket(b: &mut Brush, at: Point) {
    b.spot(at.x, at.y + 4.0, 72.0, 13.0, INK, 0.25);
    for (dx, color) in [(-26.0, 0x6c9ac4), (24.0, 0xe7c14e), (0.0, 0x8fb573)] {
        b.oval(at.x + dx, at.y - 58.0, 28.0, 26.0, color);
    }
    b.polygon(
        &[
            (at.x - 66.0, at.y - 54.0),
            (at.x + 66.0, at.y - 54.0),
            (at.x + 50.0, at.y),
            (at.x - 50.0, at.y),
        ],
        0xc99a5b,
    );
    for y in [at.y - 36.0, at.y - 18.0] {
        b.line(&[(at.x - 56.0, y), (at.x + 56.0, y)], 0x9c7240, 4.0);
    }
}

fn pot(b: &mut Brush, porch: &Porch) {
    let at = porch.layout.pot;
    let k = &porch.kitten;
    // It rocks harder and harder before it goes.
    let rock = if k.act == Act::Push {
        (k.since * 9.0).sin() * k.since * 3.0
    } else {
        0.0
    };
    let angle = if porch.pot_tipped { -98.0 } else { rock };
    b.spot(at.x, at.y + 4.0, 60.0, 11.0, INK, 0.25);
    let lift = if porch.pot_tipped { 40.0 } else { 0.0 };
    let mut p = b.about(point(at.x, at.y - lift), 1.0, 1.0);
    p.transform = p.transform.pre_concat(Transform::from_rotate(angle));
    for (dx, dy, color) in [
        (-30.0, -150.0, 0xe4739a),
        (28.0, -164.0, 0xf2c14e),
        (0.0, -128.0, 0xe4739a),
    ] {
        p.line(&[(0.0, -80.0), (dx, dy)], 0x4f8a3e, 6.0);
        for petal in 0..5 {
            let a = petal as f32 * 1.2566;
            p.spot(
                dx + a.cos() * 12.0,
                dy + a.sin() * 12.0,
                10.0,
                10.0,
                color,
                1.0,
            );
        }
        p.spot(dx, dy, 8.0, 8.0, 0xfff2b0, 1.0);
    }
    p.oval(-22.0, -92.0, 24.0, 11.0, 0x5f9648);
    p.oval(24.0, -96.0, 24.0, 11.0, 0x5f9648);
    p.polygon(
        &[(-44.0, -86.0), (44.0, -86.0), (32.0, 0.0), (-32.0, 0.0)],
        0xc96f48,
    );
    p.block(-50.0, -94.0, 100.0, 20.0, 0xd97f55);
}

fn carton(b: &mut Brush, at: Point) {
    b.spot(at.x, at.y + 16.0, 112.0, 14.0, INK, 0.25);
    b.block(at.x - 92.0, at.y - 62.0, 184.0, 78.0, 0xc9a06c);
    b.polygon(
        &[
            (at.x - 92.0, at.y - 62.0),
            (at.x - 128.0, at.y - 84.0),
            (at.x - 66.0, at.y - 66.0),
        ],
        0xd6b07e,
    );
    b.polygon(
        &[
            (at.x + 92.0, at.y - 62.0),
            (at.x + 130.0, at.y - 78.0),
            (at.x + 62.0, at.y - 62.0),
        ],
        0xd6b07e,
    );
    b.flat(at.x - 16.0, at.y - 60.0, 32.0, 74.0, 0xe4cfa4, 1.0);
}

fn frog(b: &mut Brush, porch: &Porch) {
    let Some(frog) = porch.frog else { return };
    let up = (frog.hop * std::f32::consts::PI).sin().max(0.0) * 90.0;
    b.spot(frog.at.x, frog.at.y + 4.0, 34.0, 7.0, INK, 0.25);
    let mut f = b.about(point(frog.at.x, frog.at.y - up), 1.0, frog.way);
    f.oval(-26.0, -10.0, 20.0, 12.0, 0x5f9a3c);
    f.oval(0.0, -20.0, 32.0, 21.0, 0x74b24a);
    for x in [8.0, 28.0] {
        f.oval(x, -40.0, 11.0, 11.0, 0x74b24a);
        f.spot(x + 2.0, -40.0, 4.5, 5.0, 0x1d1512, 1.0);
    }
    f.line(&[(12.0, -16.0), (32.0, -20.0)], INK, 2.5);
}

fn weather(b: &mut Brush, porch: &Porch) {
    let clock = porch.clock;
    for (i, flake) in porch.flakes.iter().enumerate() {
        let Point { x, y } = flake.at;
        if y < 50.0 {
            continue;
        }
        if clock.winter() {
            b.spot(
                x,
                y,
                3.5 + (i % 3) as f32,
                3.5 + (i % 3) as f32,
                0xffffff,
                0.9,
            );
        } else {
            let turn = (flake.phase * 2.0).sin();
            let color = [0xd9822f, 0xc9542f, 0xe7b23e][i % 3];
            b.oval(x, y, 13.0, 3.0 + 6.0 * turn.abs(), color);
        }
    }
    if porch.rain > 0.0 {
        let l = porch.layout;
        // Behind the porch only: it has a roof.
        for i in 0..220u32 {
            let x = l.wall
                + (i.wrapping_mul(2_654_435_761) % 10_000) as f32 / 10_000.0 * (l.width - l.wall);
            let y = 60.0 + ((i * 97) as f32 + porch.time * 900.0) % 640.0;
            b.stroke(
                polyline(&[(x, y), (x - 6.0, y + 28.0)], false),
                0xd6e8ff,
                2.5,
                0.55 * porch.rain,
            );
        }
    }
}
