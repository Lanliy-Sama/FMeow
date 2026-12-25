//! Vector glyphs — a port of prism_ui's glyph system (`icons/glyph.dart`,
//! `icons/glyph_painter.dart`) and FMeow's `lib/ui/icons/app_glyphs.dart`.
//! Every glyph is drawn on a 24 grid with a 1.8 stroke, round caps and joins,
//! scaled to the size it is painted at.

use gpui::{
    canvas, point, px, App, Bounds, Hsla, IntoElement, PathBuilder, Pixels, Point, Styled,
    Window,
};

/// What a shape is drawn with: a body fills when the glyph is filled, a
/// detail thins away before it and returns as a cutout after, a line only
/// ever gains weight.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Role {
    Body,
    Detail,
    Line,
}

#[derive(Clone, Copy, PartialEq)]
pub enum Shape {
    /// `GlyphBox` — a rounded rectangle.
    RRect {
        l: f32,
        t: f32,
        r: f32,
        b: f32,
        radius: f32,
    },
    /// `GlyphCircle`; `solid` fills it.
    Circle {
        x: f32,
        y: f32,
        radius: f32,
        solid: bool,
    },
    /// `GlyphOval`
    Oval {
        l: f32,
        t: f32,
        r: f32,
        b: f32,
    },
    /// `GlyphArc` — radians, clockwise, 0 at three o'clock.
    Arc {
        x: f32,
        y: f32,
        radius: f32,
        start: f32,
        sweep: f32,
    },
    /// `GlyphLink` — joins two circles clear of their strokes.
    Link {
        from: (f32, f32),
        to: (f32, f32),
        radius: f32,
    },
    /// `GlyphPolyline` — (x, y, corner radius).
    Poly {
        points: &'static [(f32, f32, f32)],
        closed: bool,
    },
    /// A straight segment.
    Seg {
        x1: f32,
        y1: f32,
        x2: f32,
        y2: f32,
    },
}

#[derive(Clone, Copy, PartialEq)]
pub struct Part {
    pub shape: Shape,
    pub role: Role,
}

pub type Glyph = &'static [Part];

const fn body(shape: Shape) -> Part {
    Part { shape, role: Role::Body }
}
const fn detail(shape: Shape) -> Part {
    Part { shape, role: Role::Detail }
}
const fn line(shape: Shape) -> Part {
    Part { shape, role: Role::Line }
}

pub const fn rrect(l: f32, t: f32, r: f32, b: f32, radius: f32) -> Shape {
    Shape::RRect { l, t, r, b, radius }
}
pub const fn circle(x: f32, y: f32, radius: f32) -> Shape {
    Shape::Circle { x, y, radius, solid: false }
}
pub const fn dot(x: f32, y: f32, radius: f32) -> Shape {
    Shape::Circle { x, y, radius, solid: true }
}
pub const fn oval(l: f32, t: f32, r: f32, b: f32) -> Shape {
    Shape::Oval { l, t, r, b }
}
pub const fn arc(x: f32, y: f32, radius: f32, start: f32, sweep: f32) -> Shape {
    Shape::Arc { x, y, radius, start, sweep }
}
pub const fn link(from: (f32, f32), to: (f32, f32), radius: f32) -> Shape {
    Shape::Link { from, to, radius }
}
pub const fn poly(points: &'static [(f32, f32, f32)], closed: bool) -> Shape {
    Shape::Poly { points, closed }
}
pub const fn seg(x1: f32, y1: f32, x2: f32, y2: f32) -> Shape {
    Shape::Seg { x1, y1, x2, y2 }
}
const fn lseg(x1: f32, y1: f32, x2: f32, y2: f32) -> Part {
    line(seg(x1, y1, x2, y2))
}
const fn dpoly(points: &'static [(f32, f32, f32)], closed: bool) -> Part {
    detail(poly(points, closed))
}
const fn lpoly(points: &'static [(f32, f32, f32)], closed: bool) -> Part {
    line(poly(points, closed))
}

pub const PI: f32 = 3.14159265;
const GRID: f32 = 24.0;
const STROKE: f32 = 1.8;
const FILLED_LINE: f32 = 2.2;

// ---- the glyphs FMeow draws (app_glyphs.dart, glyphs.dart) ---------------

pub const DASHBOARD: Glyph = &[
    body(rrect(3.5, 3.5, 10.5, 11.5, 2.0)),
    body(rrect(13.5, 3.5, 20.5, 9.5, 2.0)),
    body(rrect(3.5, 14.5, 10.5, 20.5, 2.0)),
    body(rrect(13.5, 12.5, 20.5, 20.5, 2.0)),
];

pub const PROXIES: Glyph = &[
    body(circle(12.0, 12.0, 8.8)),
    detail(oval(8.2, 3.2, 15.8, 20.8)),
    detail(seg(3.2, 12.0, 20.8, 12.0)),
];

const PROFILES_OUTLINE: &[(f32, f32, f32)] =
    &[(5.0, 3.0, 2.5), (13.5, 3.0, 1.0), (19.0, 8.5, 1.0), (19.0, 21.0, 2.5), (5.0, 21.0, 2.5)];
const PROFILES_FOLD: &[(f32, f32, f32)] = &[(13.5, 3.2, 0.0), (13.5, 8.5, 1.5), (18.8, 8.5, 0.0)];
pub const PROFILES: Glyph = &[
    body(poly(PROFILES_OUTLINE, true)),
    dpoly(PROFILES_FOLD, false),
    detail(seg(8.5, 12.5, 15.5, 12.5)),
    detail(seg(8.5, 16.0, 13.0, 16.0)),
];

const REQ_UP_HEAD: &[(f32, f32, f32)] = &[(6.4, 10.4, 0.0), (9.0, 7.8, 0.4), (11.6, 10.4, 0.0)];
const REQ_DOWN_HEAD: &[(f32, f32, f32)] = &[(12.4, 13.6, 0.0), (15.0, 16.2, 0.4), (17.6, 13.6, 0.0)];
pub const REQUESTS: Glyph = &[
    body(rrect(3.5, 3.5, 20.5, 20.5, 5.0)),
    detail(seg(9.0, 16.5, 9.0, 7.8)),
    dpoly(REQ_UP_HEAD, false),
    detail(seg(15.0, 7.5, 15.0, 16.2)),
    dpoly(REQ_DOWN_HEAD, false),
];

const LOG_CHEVRON: &[(f32, f32, f32)] = &[(7.3, 9.3, 0.0), (9.9, 11.9, 0.4), (7.3, 14.5, 0.0)];
pub const LOGS: Glyph = &[
    body(rrect(3.0, 4.5, 21.0, 19.5, 3.5)),
    dpoly(LOG_CHEVRON, false),
    detail(seg(12.2, 14.5, 16.2, 14.5)),
];

const TOOLS_HANDLE: &[(f32, f32, f32)] =
    &[(9.0, 7.0, 0.0), (9.0, 4.6, 1.4), (15.0, 4.6, 1.4), (15.0, 7.0, 0.0)];
pub const TOOLS: Glyph = &[
    body(rrect(3.0, 7.0, 21.0, 20.0, 2.8)),
    lpoly(TOOLS_HANDLE, false),
    detail(seg(3.2, 12.6, 9.6, 12.6)),
    detail(seg(14.4, 12.6, 20.8, 12.6)),
    detail(rrect(10.4, 11.0, 13.6, 14.4, 1.0)),
];

pub const RESOURCES: Glyph = &[
    body(rrect(3.0, 3.5, 21.0, 8.5, 1.8)),
    body(rrect(4.5, 10.8, 19.5, 20.5, 2.2)),
    detail(seg(10.0, 14.2, 14.0, 14.2)),
];

/// `dataUsage` — the pie of the usage page, drawn as an arc and a wedge.
pub const DATA_USAGE: Glyph = &[
    body(arc(12.0, 12.0, 8.8, PI * 0.52, PI * 1.98)),
    detail(seg(12.0, 12.0, 12.0, 3.2)),
    detail(arc(14.6, 9.4, 6.4, PI * 1.02, PI * 0.66)),
    detail(seg(13.6, 9.4, 13.6, 3.4)),
    detail(seg(13.6, 3.4, 20.6, 3.4)),
    detail(seg(20.6, 3.4, 20.6, 10.4)),
];

const STATUS_PULSE: &[(f32, f32, f32)] = &[
    (6.4, 12.3, 0.0),
    (8.8, 12.3, 0.5),
    (10.4, 8.2, 0.5),
    (13.4, 16.4, 0.5),
    (15.0, 12.3, 0.5),
    (17.6, 12.3, 0.0),
];
pub const STATUS: Glyph = &[body(rrect(3.0, 4.2, 21.0, 19.8, 4.5)), dpoly(STATUS_PULSE, false)];

pub const SPEED: Glyph = &[
    body(arc(12.0, 13.4, 8.8, PI, PI)),
    detail(dot(12.0, 13.4, 1.4)),
    detail(seg(12.0, 13.4, 15.47, 9.26)),
];

pub const ARROW_UP: Glyph = &[lseg(12.0, 5.0, 12.0, 19.0), lpoly(&[(5.5, 11.5, 0.0), (12.0, 5.0, 0.4), (18.5, 11.5, 0.0)], false)];
pub const ARROW_DOWN: Glyph = &[lseg(12.0, 5.0, 12.0, 19.0), lpoly(&[(5.5, 12.5, 0.0), (12.0, 19.0, 0.4), (18.5, 12.5, 0.0)], false)];
pub const ARROW_BACK: Glyph = &[
    lseg(5.0, 12.0, 19.0, 12.0),
    lpoly(&[(11.5, 5.5, 0.0), (5.0, 12.0, 0.4), (11.5, 18.5, 0.0)], false),
];
pub const CHEVRON_BACK: Glyph = &[lpoly(&[(15.25, 5.5, 0.0), (8.75, 12.0, 0.4), (15.25, 18.5, 0.0)], false)];
pub const CHEVRON_FORWARD: Glyph = &[lpoly(&[(8.75, 5.5, 0.0), (15.25, 12.0, 0.4), (8.75, 18.5, 0.0)], false)];
pub const CHEVRON_DOWN: Glyph = &[lpoly(&[(5.5, 8.75, 0.0), (12.0, 15.25, 0.4), (18.5, 8.75, 0.0)], false)];
pub const CHEVRON_UP: Glyph = &[lpoly(&[(5.5, 15.25, 0.0), (12.0, 8.75, 0.4), (18.5, 15.25, 0.0)], false)];
pub const PICKER: Glyph = &[
    lpoly(&[(7.5, 9.5, 0.0), (12.0, 5.0, 0.4), (16.5, 9.5, 0.0)], false),
    lpoly(&[(7.5, 14.5, 0.0), (12.0, 19.0, 0.4), (16.5, 14.5, 0.0)], false),
];
pub const CARET_DOWN: Glyph = &[body(poly(&[(5.2, 8.0, 1.0), (18.8, 8.0, 1.0), (12.0, 16.0, 1.0)], true))];
pub const CLOSE: Glyph = &[lseg(6.0, 6.0, 18.0, 18.0), lseg(18.0, 6.0, 6.0, 18.0)];
pub const CHECK: Glyph = &[lpoly(&[(4.8, 12.5, 0.0), (9.6, 17.3, 0.0), (19.4, 6.7, 0.0)], false)];
pub const ADD: Glyph = &[lseg(12.0, 5.0, 12.0, 19.0), lseg(5.0, 12.0, 19.0, 12.0)];
pub const ADD_CIRCLE: Glyph = &[
    line(circle(12.0, 12.0, 8.8)),
    lseg(12.0, 7.8, 12.0, 16.2),
    lseg(7.8, 12.0, 16.2, 12.0),
];
pub const MORE: Glyph = &[line(dot(12.0, 4.2, 1.65)), line(dot(12.0, 12.0, 1.65)), line(dot(12.0, 19.8, 1.65))];
pub const SEARCH: Glyph = &[line(circle(10.3, 10.3, 6.9)), lseg(15.18, 15.18, 20.6, 20.6)];
pub const COPY: Glyph = &[body(rrect(8.5, 7.5, 20.5, 21.0, 2.5)), lpoly(&[(4.0, 16.5, 0.0), (4.0, 3.0, 2.5), (16.0, 3.0, 0.0)], false)];
pub const EDIT: Glyph = &[
    body(poly(
        &[(4.0, 20.0, 1.0), (8.75, 18.75, 1.0), (20.25, 7.25, 1.5), (16.75, 3.75, 1.5), (5.25, 15.25, 1.0)],
        true,
    )),
    detail(seg(13.25, 7.25, 16.75, 10.75)),
];
pub const SYNC: Glyph = &[
    line(arc(12.0, 12.0, 7.78, PI * 1.144, PI * 0.889)),
    lpoly(&[(5.0, 5.0, 0.0), (5.0, 8.6, 0.4), (8.6, 8.6, 0.0)], false),
    line(arc(12.0, 12.0, 7.78, PI * 0.144, PI * 0.889)),
    lpoly(&[(19.0, 19.0, 0.0), (19.0, 15.4, 0.4), (15.4, 15.4, 0.0)], false),
];
pub const REFRESH: Glyph = &[
    line(arc(12.0, 12.0, 7.78, PI * 0.19, PI * 1.666)),
    lpoly(&[(19.0, 5.0, 0.0), (19.0, 8.6, 0.4), (15.4, 8.6, 0.0)], false),
];
pub const SORT: Glyph = &[lseg(4.0, 7.0, 20.0, 7.0), lseg(4.0, 12.0, 15.0, 12.0), lseg(4.0, 17.0, 10.0, 17.0)];
pub const FILTER: Glyph = &[lseg(4.0, 7.0, 20.0, 7.0), lseg(7.0, 12.0, 17.0, 12.0), lseg(10.0, 17.0, 14.0, 17.0)];
pub const SWAP: Glyph = &[
    lseg(3.5, 8.0, 20.5, 8.0),
    lpoly(&[(17.5, 5.0, 0.0), (20.5, 8.0, 0.4), (17.5, 11.0, 0.0)], false),
    lseg(20.5, 16.0, 3.5, 16.0),
    lpoly(&[(6.5, 13.0, 0.0), (3.5, 16.0, 0.4), (6.5, 19.0, 0.0)], false),
];
pub const SHUFFLE: Glyph = &[
    lpoly(&[(3.0, 7.0, 2.0), (7.0, 7.0, 2.0), (15.0, 17.0, 2.0), (20.5, 17.0, 0.0)], false),
    lpoly(&[(17.5, 14.0, 0.0), (20.5, 17.0, 0.4), (17.5, 20.0, 0.0)], false),
    lpoly(&[(17.5, 4.0, 0.0), (20.5, 7.0, 0.4), (17.5, 10.0, 0.0)], false),
    lseg(3.0, 17.0, 5.0, 17.0),
];
pub const SPLIT: Glyph = &[
    lpoly(&[(4.5, 4.0, 0.0), (12.0, 11.5, 2.5), (12.0, 20.5, 0.0)], false),
    lpoly(&[(19.5, 4.0, 0.0), (12.0, 11.5, 2.5), (12.0, 20.5, 0.0)], false),
    lpoly(&[(4.5, 9.5, 0.0), (4.5, 4.0, 0.5), (10.0, 4.0, 0.0)], false),
    lpoly(&[(14.0, 4.0, 0.0), (19.5, 4.0, 0.5), (19.5, 9.5, 0.0)], false),
];
pub const BOLT: Glyph = &[body(poly(
    &[(8.4, 2.8, 2.0), (16.8, 2.8, 2.0), (13.8, 9.4, 1.2), (19.2, 9.4, 2.2), (9.4, 21.2, 4.2), (11.0, 13.6, 1.2), (5.2, 13.6, 2.2)],
    true,
))];
pub const LOCATE: Glyph = &[
    body(circle(12.0, 12.0, 6.2)),
    detail(dot(12.0, 12.0, 1.8)),
    lseg(12.0, 2.9, 12.0, 5.8),
    lseg(12.0, 18.2, 12.0, 21.1),
    lseg(2.9, 12.0, 5.8, 12.0),
    lseg(18.2, 12.0, 21.1, 12.0),
];
pub const NODE_GROUP: Glyph = &[
    body(circle(12.0, 5.4, 2.3)),
    body(circle(4.8, 18.0, 2.3)),
    body(circle(19.2, 18.0, 2.3)),
    line(link((12.0, 5.4), (4.8, 18.0), 2.3)),
    line(link((12.0, 5.4), (19.2, 18.0), 2.3)),
    line(link((4.8, 18.0), (19.2, 18.0), 2.3)),
];
pub const MEMORY: Glyph = &[
    body(rrect(3.5, 7.2, 20.5, 16.8, 2.5)),
    lseg(8.0, 7.2, 8.0, 3.8),
    lseg(12.0, 7.2, 12.0, 3.8),
    lseg(16.0, 7.2, 16.0, 3.8),
    lseg(8.0, 16.8, 8.0, 20.2),
    lseg(12.0, 16.8, 12.0, 20.2),
    lseg(16.0, 16.8, 16.0, 20.2),
];
pub const DEVICES: Glyph = &[
    body(rrect(2.5, 4.5, 16.5, 14.5, 2.0)),
    lseg(6.0, 18.0, 13.0, 18.0),
    body(rrect(16.0, 10.0, 21.5, 19.5, 1.8)),
];
pub const WIFI: Glyph = &[
    line(arc(12.0, 19.0, 2.5, PI * 1.25, PI * 0.5)),
    line(arc(12.0, 19.0, 6.5, PI * 1.25, PI * 0.5)),
    line(arc(12.0, 19.0, 10.5, PI * 1.25, PI * 0.5)),
    line(dot(12.0, 18.6, 1.4)),
];
pub const INFO: Glyph = &[body(circle(12.0, 12.0, 8.8)), detail(dot(12.0, 7.5, 1.4)), detail(seg(12.0, 11.8, 12.0, 16.7))];
pub const WARNING: Glyph = &[
    body(poly(&[(12.0, 1.6, 3.0), (21.9, 20.3, 2.5), (2.1, 20.3, 2.5)], true)),
    detail(seg(12.0, 9.0, 12.0, 12.1)),
    detail(dot(12.0, 16.2, 1.4)),
];
pub const ERROR: Glyph = &[body(circle(12.0, 12.0, 8.8)), detail(seg(12.0, 7.3, 12.0, 12.2)), detail(dot(12.0, 16.5, 1.4))];
pub const CHECK_CIRCLE: Glyph = &[
    body(circle(12.0, 12.0, 8.8)),
    dpoly(&[(7.59, 12.3, 0.0), (10.49, 15.2, 0.0), (16.41, 8.79, 0.0)], false),
];
/// `vpn` — the shield the TUN switch wears.
pub const VPN: Glyph = &[
    body(poly(
        &[(12.0, 2.9, 1.5), (19.6, 5.5, 2.0), (19.6, 12.5, 5.0), (12.0, 21.1, 2.5), (4.4, 12.5, 5.0), (4.4, 5.5, 2.0)],
        true,
    )),
    detail(dot(12.0, 10.2, 1.6)),
    detail(seg(12.0, 11.0, 12.0, 14.6)),
];
pub const TARGET: Glyph = &[
    line(arc(12.0, 12.0, 8.8, PI * -0.93, PI * 0.86)),
    line(arc(12.0, 12.0, 8.8, PI * 0.07, PI * 0.86)),
    body(circle(12.0, 12.0, 2.0)),
];
pub const RULES: Glyph = &[
    body(rrect(3.0, 4.0, 21.0, 20.0, 3.0)),
    detail(dot(7.0, 8.0, 1.1)),
    detail(seg(10.8, 8.0, 17.2, 8.0)),
    detail(dot(7.0, 12.0, 1.1)),
    detail(seg(10.8, 12.0, 17.2, 12.0)),
    detail(dot(7.0, 16.0, 1.1)),
    detail(seg(10.8, 16.0, 17.2, 16.0)),
];
pub const CLOCK: Glyph = &[
    body(circle(12.0, 12.0, 8.8)),
    lpoly(&[(12.0, 7.2, 0.0), (12.0, 12.0, 0.6), (15.2, 14.0, 0.0)], false),
];

const GEAR: &[(f32, f32, f32)] = &[
    (9.87, 5.44, 0.6), (10.09, 3.0, 0.9), (13.91, 3.0, 0.9), (14.13, 5.44, 0.6),
    (16.62, 6.87, 0.6), (18.84, 5.84, 0.9), (20.75, 9.16, 0.9), (18.75, 10.57, 0.6),
    (18.75, 13.43, 0.6), (20.75, 14.84, 0.9), (18.84, 18.16, 0.9), (16.62, 17.13, 0.6),
    (14.13, 18.56, 0.6), (13.91, 21.0, 0.9), (10.09, 21.0, 0.9), (9.87, 18.56, 0.6),
    (7.38, 17.13, 0.6), (5.16, 18.16, 0.9), (3.25, 14.84, 0.9), (5.25, 13.43, 0.6),
    (5.25, 10.57, 0.6), (3.25, 9.16, 0.9), (5.16, 5.84, 0.9), (7.38, 6.87, 0.6),
];
pub const SETTINGS: Glyph = &[body(poly(GEAR, true)), detail(circle(12.0, 12.0, 3.0))];
pub const SLIDERS: Glyph = &[
    lseg(3.2, 5.5, 10.4, 5.5),
    lseg(18.6, 5.5, 20.8, 5.5),
    body(circle(14.5, 5.5, 2.5)),
    lseg(3.2, 12.0, 4.4, 12.0),
    lseg(12.6, 12.0, 20.8, 12.0),
    body(circle(8.5, 12.0, 2.5)),
    lseg(3.2, 18.5, 11.4, 18.5),
    lseg(19.6, 18.5, 20.8, 18.5),
    body(circle(15.5, 18.5, 2.5)),
];
pub const LANGUAGE: Glyph = &[
    body(poly(
        &[(3.2, 3.9, 3.0), (20.8, 3.9, 3.0), (20.8, 17.5, 3.0), (10.0, 17.5, 0.8), (6.2, 21.0, 0.6), (6.2, 17.5, 0.6), (3.2, 17.5, 3.0)],
        true,
    )),
    dpoly(&[(8.6, 14.1, 0.0), (12.0, 7.3, 0.4), (15.4, 14.1, 0.0)], false),
    detail(seg(9.85, 11.6, 14.15, 11.6)),
];
pub const PAINTBRUSH: Glyph = &[
    body(poly(&[(9.1, 10.51, 1.2), (13.49, 14.9, 1.2), (9.95, 18.43, 3.6), (4.08, 20.2, 1.0), (5.57, 14.05, 3.6)], true)),
    body(poly(&[(12.64, 8.96, 0.6), (15.04, 11.36, 0.6), (21.4, 5.0, 1.7), (19.0, 2.6, 1.7)], true)),
];
pub const KEYBOARD: Glyph = &[
    body(rrect(3.0, 4.6, 21.0, 19.4, 2.8)),
    detail(dot(6.75, 8.3, 1.1)),
    detail(dot(10.25, 8.3, 1.1)),
    detail(dot(13.75, 8.3, 1.1)),
    detail(dot(17.25, 8.3, 1.1)),
    detail(dot(6.75, 11.9, 1.1)),
    detail(dot(10.25, 11.9, 1.1)),
    detail(dot(13.75, 11.9, 1.1)),
    detail(dot(17.25, 11.9, 1.1)),
    detail(seg(8.6, 15.6, 15.4, 15.6)),
];
pub const BACKUP_RESTORE: Glyph = &[
    body(circle(12.0, 12.0, 5.4)),
    lpoly(&[(12.0, 9.3, 0.0), (12.0, 12.0, 0.0), (14.2, 13.3, 0.0)], false),
    line(arc(12.0, 12.0, 7.07, PI * 1.15, PI * -1.65)),
    lseg(12.0, 6.7, 9.9, 6.7),
    lpoly(&[(13.7, 10.5, 0.0), (9.9, 6.7, 0.4), (13.7, 2.9, 0.0)], false),
];
pub const CPU: Glyph = &[
    body(rrect(5.5, 5.5, 18.5, 18.5, 2.2)),
    detail(rrect(9.2, 9.2, 14.8, 14.8, 1.2)),
    lseg(8.4, 5.5, 8.4, 2.9),
    lseg(12.0, 5.5, 12.0, 2.9),
    lseg(15.6, 5.5, 15.6, 2.9),
    lseg(8.4, 18.5, 8.4, 21.1),
    lseg(12.0, 18.5, 12.0, 21.1),
    lseg(15.6, 18.5, 15.6, 21.1),
];
pub const CODE: Glyph = &[
    lpoly(&[(7.5, 7.5, 0.0), (3.0, 12.0, 0.5), (7.5, 16.5, 0.0)], false),
    lpoly(&[(16.5, 7.5, 0.0), (21.0, 12.0, 0.5), (16.5, 16.5, 0.0)], false),
    lseg(13.8, 5.0, 10.2, 19.0),
];
pub const LAYERS: Glyph = &[
    body(poly(&[(12.0, 3.0, 1.5), (20.8, 7.6, 1.2), (12.0, 12.2, 1.5), (3.2, 7.6, 1.2)], true)),
    lpoly(&[(3.2, 12.0, 0.0), (12.0, 16.6, 1.5), (20.8, 12.0, 0.0)], false),
    lpoly(&[(3.2, 16.4, 0.0), (12.0, 21.0, 1.5), (20.8, 16.4, 0.0)], false),
];
pub const SEND: Glyph = &[
    body(poly(&[(3.2, 10.8, 1.0), (20.6, 3.4, 1.0), (13.2, 20.8, 1.0), (10.6, 13.4, 0.6)], true)),
    detail(seg(10.6, 13.4, 15.2, 8.8)),
];
pub const OPEN_EXTERNAL: Glyph = &[
    body(rrect(3.0, 3.0, 21.0, 21.0, 3.0)),
    detail(seg(7.6, 16.4, 16.4, 7.6)),
    dpoly(&[(11.0, 7.6, 0.0), (16.4, 7.6, 0.4), (16.4, 13.0, 0.0)], false),
];
pub const DELETE: Glyph = &[
    body(poly(&[(5.8, 6.8, 0.0), (18.2, 6.8, 0.0), (17.2, 21.0, 2.5), (6.8, 21.0, 2.5)], true)),
    detail(seg(10.0, 10.5, 10.0, 17.5)),
    detail(seg(14.0, 10.5, 14.0, 17.5)),
    lseg(3.8, 6.8, 20.2, 6.8),
    lpoly(&[(9.0, 6.8, 0.0), (9.0, 3.2, 1.4), (15.0, 3.2, 1.4), (15.0, 6.8, 0.0)], false),
];
pub const GAVEL: Glyph = &[
    lseg(12.5, 4.5, 19.5, 11.5),
    lseg(10.0, 7.0, 17.0, 14.0),
    lseg(4.0, 19.0, 11.0, 12.0),
    lseg(2.5, 21.5, 8.5, 21.5),
];
pub const SUN: Glyph = &[
    body(circle(12.0, 12.0, 4.0)),
    lseg(12.0, 2.9, 12.0, 4.4),
    lseg(12.0, 19.6, 12.0, 21.1),
    lseg(2.9, 12.0, 4.4, 12.0),
    lseg(19.6, 12.0, 21.1, 12.0),
    lseg(5.57, 5.57, 6.63, 6.63),
    lseg(18.43, 5.57, 17.37, 6.63),
    lseg(5.57, 18.43, 6.63, 17.37),
    lseg(18.43, 18.43, 17.37, 17.37),
];
/// `Glyphs.sidebar(progress)` — the divider walks from 8.5 to 11.5 as the
/// pane expands; the shell only needs the two resting widths.
static SIDEBAR_COMPACT: [Part; 4] = [
    Part { shape: Shape::RRect { l: 3.0, t: 4.5, r: 21.0, b: 19.5, radius: 3.5 }, role: Role::Body },
    Part { shape: Shape::Seg { x1: 8.5, y1: 4.5, x2: 8.5, y2: 19.5 }, role: Role::Detail },
    Part { shape: Shape::Seg { x1: 5.5, y1: 8.5, x2: 6.0, y2: 8.5 }, role: Role::Detail },
    Part { shape: Shape::Seg { x1: 5.5, y1: 13.5, x2: 6.0, y2: 13.5 }, role: Role::Detail },
];
static SIDEBAR_EXPANDED: [Part; 4] = [
    Part { shape: Shape::RRect { l: 3.0, t: 4.5, r: 21.0, b: 19.5, radius: 3.5 }, role: Role::Body },
    Part { shape: Shape::Seg { x1: 11.5, y1: 4.5, x2: 11.5, y2: 19.5 }, role: Role::Detail },
    Part { shape: Shape::Seg { x1: 5.5, y1: 8.5, x2: 9.0, y2: 8.5 }, role: Role::Detail },
    Part { shape: Shape::Seg { x1: 5.5, y1: 13.5, x2: 9.0, y2: 13.5 }, role: Role::Detail },
];
pub fn sidebar(expanded: bool) -> Glyph {
    if expanded { &SIDEBAR_EXPANDED[..] } else { &SIDEBAR_COMPACT[..] }
}
pub const PLAY: Glyph = &[body(poly(&[(8.6, 5.6, 1.6), (18.6, 11.6, 1.6), (8.6, 18.4, 1.6)], true))];
pub const PAUSE: Glyph = &[body(rrect(7.2, 5.4, 10.4, 18.6, 1.6)), body(rrect(13.6, 5.4, 16.8, 18.6, 1.6))];
pub const POWER: Glyph = &[
    lseg(12.0, 3.0, 12.0, 11.0),
    line(arc(12.0, 13.0, 7.6, PI * -0.83, PI * 1.66)),
];

// ---- painting -------------------------------------------------------------

/// A glyph at `size` dp in `color`, outlined — `GlyphIcon(glyph, size:, color:)`.
pub fn icon(glyph: Glyph, size: f32, color: Hsla) -> impl IntoElement {
    icon_fill(glyph, size, color, 0.0, color)
}

/// A glyph at any fill; `cut` is what its details show once they turn to
/// cutouts (the surface the glyph sits on).
pub fn icon_fill(glyph: Glyph, size: f32, color: Hsla, fill: f32, cut: Hsla) -> impl IntoElement {
    canvas(
        |_bounds: Bounds<Pixels>, _window: &mut Window, _cx: &mut App| (),
        move |bounds: Bounds<Pixels>, (): (), window: &mut Window, _cx: &mut App| {
            paint_glyph(window, bounds, glyph, color, fill, cut);
        },
    )
    .size(px(size))
    .flex_none()
}

/// Round caps and joins a stroke leaves, in grid units: (x, y, radius).
type Caps = Vec<(f32, f32, f32)>;

fn pt(x: f32, y: f32) -> Point<Pixels> {
    point(px(x), px(y))
}

fn is_solid(shape: Shape) -> bool {
    matches!(shape, Shape::Circle { solid: true, .. })
}

/// Trace one shape in grid units; a stroke leaves its caps in `caps`.
fn trace(b: &mut PathBuilder, shape: Shape, grow: f32, caps: &mut Caps, cap: f32) {
    match shape {
        Shape::RRect { l, t, r, b: bottom, radius } => {
            let rad = radius.min((r - l) / 2.0).max(0.0);
            b.move_to(pt(l + rad, t));
            b.line_to(pt(r - rad, t));
            turn(b, rad, r, t + rad);
            b.line_to(pt(r, bottom - rad));
            turn(b, rad, r - rad, bottom);
            b.line_to(pt(l + rad, bottom));
            turn(b, rad, l, bottom - rad);
            b.line_to(pt(l, t + rad));
            turn(b, rad, l + rad, t);
            b.close();
        }
        Shape::Circle { x, y, radius, .. } => trace_circle(b, x, y, radius * grow),
        Shape::Oval { l, t, r, b: bottom } => {
            let (cx, cy) = ((l + r) / 2.0, (t + bottom) / 2.0);
            let (rx, ry) = ((r - l) / 2.0, (bottom - t) / 2.0);
            b.move_to(pt(l, cy));
            b.arc_to(point(px(rx), px(ry)), px(0.0), false, true, pt(r, cy));
            b.arc_to(point(px(rx), px(ry)), px(0.0), false, true, pt(l, cy));
            b.close();
        }
        Shape::Arc { x, y, radius, start, sweep } => {
            if sweep.abs() >= 2.0 * PI {
                trace_circle(b, x, y, radius);
                return;
            }
            let (sx, sy) = (x + radius * start.cos(), y + radius * start.sin());
            let end = start + sweep;
            let (ex, ey) = (x + radius * end.cos(), y + radius * end.sin());
            b.move_to(pt(sx, sy));
            b.arc_to(
                point(px(radius), px(radius)),
                px(0.0),
                sweep.abs() > PI,
                sweep >= 0.0,
                pt(ex, ey),
            );
            caps.push((sx, sy, cap));
            caps.push((ex, ey, cap));
        }
        Shape::Link { from, to, radius } => {
            let (dx, dy) = (to.0 - from.0, to.1 - from.1);
            let distance = (dx * dx + dy * dy).sqrt();
            if distance <= 0.0 {
                return;
            }
            let inset = radius + STROKE;
            let (ux, uy) = (dx / distance, dy / distance);
            let (s, e) = (
                (from.0 + ux * inset, from.1 + uy * inset),
                (to.0 - ux * inset, to.1 - uy * inset),
            );
            b.move_to(pt(s.0, s.1));
            b.line_to(pt(e.0, e.1));
            caps.push((s.0, s.1, cap));
            caps.push((e.0, e.1, cap));
        }
        Shape::Poly { points, closed } => {
            let count = points.len();
            if count == 0 {
                return;
            }
            if closed {
                let (_, exit) = corner(points, 0, true);
                b.move_to(pt(exit.0, exit.1));
            } else {
                b.move_to(pt(points[0].0, points[0].1));
                caps.push((points[0].0, points[0].1, cap));
            }
            let last = if closed { count } else { count - 1 };
            for index in 1..=last {
                let (vx, vy, radius) = points[index % count];
                if !closed && index == count - 1 {
                    b.line_to(pt(vx, vy));
                    caps.push((vx, vy, cap));
                    break;
                }
                let (enter, exit) = corner(points, index % count, closed);
                b.line_to(pt(enter.0, enter.1));
                b.curve_to(pt(exit.0, exit.1), pt(vx, vy));
                if radius <= 0.0 {
                    caps.push((vx, vy, cap));
                }
            }
            if closed {
                b.close();
            }
        }
        Shape::Seg { x1, y1, x2, y2 } => {
            b.move_to(pt(x1, y1));
            b.line_to(pt(x2, y2));
            caps.push((x1, y1, cap));
            caps.push((x2, y2, cap));
        }
    }
}

/// A quarter turn, clockwise, from the current point to (x, y).
fn turn(b: &mut PathBuilder, radius: f32, x: f32, y: f32) {
    if radius <= 0.0 {
        b.line_to(pt(x, y));
    } else {
        b.arc_to(point(px(radius), px(radius)), px(0.0), false, true, pt(x, y));
    }
}

fn trace_circle(b: &mut PathBuilder, x: f32, y: f32, radius: f32) {
    if radius <= 0.0 {
        return;
    }
    b.move_to(pt(x - radius, y));
    b.arc_to(point(px(radius), px(radius)), px(0.0), false, true, pt(x + radius, y));
    b.arc_to(point(px(radius), px(radius)), px(0.0), false, true, pt(x - radius, y));
    b.close();
}

/// `GlyphPolyline._corner` — where a rounded corner leaves and reaches a
/// vertex; returns (enter, exit).
fn corner(points: &[(f32, f32, f32)], index: usize, _closed: bool) -> ((f32, f32), (f32, f32)) {
    let count = points.len();
    let (vx, vy, radius) = points[index];
    let (previous_x, previous_y, _) = points[(index + count - 1) % count];
    let (next_x, next_y, _) = points[(index + 1) % count];
    let (to_x, to_y) = (previous_x - vx, previous_y - vy);
    let (from_x, from_y) = (next_x - vx, next_y - vy);
    let to_previous = (to_x * to_x + to_y * to_y).sqrt();
    let to_next = (from_x * from_x + from_y * from_y).sqrt();
    if to_previous <= 0.0 || to_next <= 0.0 {
        return ((vx, vy), (vx, vy));
    }
    let back = radius.min(to_previous / 2.0);
    let ahead = radius.min(to_next / 2.0);
    (
        (vx + to_x / to_previous * back, vy + to_y / to_previous * back),
        (vx + from_x / to_next * ahead, vy + from_y / to_next * ahead),
    )
}

/// Build a shape into a paintable path: filled, or stroked `width` px wide.
fn shape_path(shape: Shape, fill: bool, scale: f32, origin: Point<Pixels>, width: f32, grow: f32, caps: &mut Caps) -> Option<gpui::Path<Pixels>> {
    let mut builder = if fill { PathBuilder::fill() } else { PathBuilder::stroke(px(width)) };
    let cap = if fill { 0.0 } else { width / scale / 2.0 };
    trace(&mut builder, shape, grow, caps, cap);
    builder.scale(scale);
    builder.translate(origin);
    builder.build().ok()
}

fn caps_path(caps: &Caps, scale: f32, origin: Point<Pixels>) -> Option<gpui::Path<Pixels>> {
    if caps.is_empty() {
        return None;
    }
    let mut builder = PathBuilder::fill();
    for (x, y, radius) in caps {
        trace_circle(&mut builder, *x, *y, *radius);
    }
    builder.scale(scale);
    builder.translate(origin);
    builder.build().ok()
}

/// `GlyphPainter.paint` — bodies, then details, then lines.
fn paint_glyph(window: &mut Window, bounds: Bounds<Pixels>, glyph: Glyph, color: Hsla, fill: f32, cut: Hsla) {
    let side = f32::from(bounds.size.width);
    if side <= 0.0 || glyph.is_empty() {
        return;
    }
    let scale = side / GRID;
    let origin = bounds.origin;
    let fill = fill.clamp(0.0, 1.0);
    // Details thin away before this point and return as cutouts after it.
    let cut_out = fill > 0.5;
    let filled = fill >= 0.999;
    let stroke = STROKE * scale;
    let line_width = (STROKE + (FILLED_LINE - STROKE) * fill) * scale;
    let detail_scale = if cut_out { (fill - 0.5) / 0.5 } else { 1.0 - fill / 0.5 };

    let paint = |window: &mut Window, shape: Shape, fill_it: bool, width: f32, grow: f32, ink: Hsla| {
        let mut caps = Caps::new();
        if let Some(path) = shape_path(shape, fill_it, scale, origin, width, grow, &mut caps) {
            window.paint_path(path, ink);
        }
        if let Some(path) = caps_path(&caps, scale, origin) {
            window.paint_path(path, ink);
        }
    };

    // Bodies fill as the glyph fills.
    for part in glyph {
        if part.role == Role::Body && filled {
            paint(window, part.shape, true, stroke, 1.0, color);
        }
    }
    // Details draw until the half, then come back cut out of the fill.
    if detail_scale > 0.0 {
        let ink = if cut_out { cut } else { color };
        for part in glyph {
            if part.role != Role::Detail {
                continue;
            }
            if is_solid(part.shape) {
                paint(window, part.shape, true, stroke, detail_scale, ink);
            } else {
                paint(window, part.shape, false, stroke, 1.0, ink);
            }
        }
    }
    // Lines gain weight; solid lines grow with them; bodies stroke.
    for part in glyph {
        if part.role == Role::Detail {
            continue;
        }
        let solid = is_solid(part.shape);
        if solid {
            paint(window, part.shape, true, stroke, line_width / stroke, color);
        } else if part.role == Role::Body && filled {
            // already filled above
        } else {
            let width = if part.role == Role::Line { line_width } else { stroke };
            paint(window, part.shape, false, width, 1.0, color);
        }
    }
}
