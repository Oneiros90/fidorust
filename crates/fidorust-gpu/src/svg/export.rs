//! File export: every primitive as the SVG shape closest to it, in LU.

use std::fmt::Display;

use fidorust_core::library::artwork;
use fidorust_core::primitive::{STYLE_BOLD, STYLE_ITALIC, STYLE_MIRRORED, STYLE_UNDERLINE};
use fidorust_core::{
    Aabb, Bezier, LayerSet, LibrarySet, PadStyle, PcbPad, PcbTrack, Point, Poly, Primitive,
    PrimitiveDefaults, Rect, Text, TextLayout, DEFAULT_FONT,
};

use crate::primitives::by_layer;
use crate::scene::PadHole;
use crate::shapes::{ellipse_in, pad_corner, pad_half_size, pad_hole, xy};
use crate::theme::{css_color, from_u8};

const EMPTY: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="1" height="1" viewBox="0 0 1 1" fill="none"></svg>"#;

const PIN_RADIUS: &str = "0.65";
const CONNECTION_RADIUS: &str = "1.30";

/// `prims` with the colours and the visibility of `layers`, and `margin` LU around them.
pub fn export_svg(
    prims: &[Primitive],
    layers: &LayerSet,
    libs: &LibrarySet,
    margin: f32,
    defaults: &PrimitiveDefaults,
) -> String {
    let artwork: Vec<_> = prims.iter().map(|p| artwork(p, libs)).collect();
    let resolved = artwork
        .iter()
        .flat_map(|a| a.iter())
        .filter(|p| !p.is_component());
    let layered = by_layer(resolved, layers, |p| p.layer());

    let mut bounds = Aabb::empty();
    for p in layered.iter().flatten() {
        bounds.include_aabb(&p.aabb());
    }
    if bounds.is_empty() {
        return EMPTY.into();
    }
    let margin = margin.max(0.0);
    let ([x0, y0], [x1, y1]) = (xy(bounds.min), xy(bounds.max));
    let page = Page {
        x: x0 - margin,
        y: y0 - margin,
        w: (x1 - x0 + 2.0 * margin).max(1.0),
        h: (y1 - y0 + 2.0 * margin).max(1.0),
    };
    let Page { x, y, w, h } = page;

    // Holes go through the layer of the pad and all those below it.
    let holes: Vec<Vec<PadHole>> = layered.iter().map(|layer| holes_of(layer)).collect();
    let mut out = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="{w:.2}" height="{h:.2}" viewBox="{x:.2} {y:.2} {w:.2} {h:.2}" fill="none">"#
    );
    out += &page.masks(&holes);
    for i in (0..holes.len()).rev().filter(|&i| !holes[i].is_empty()) {
        out += &format!(r#"<g mask="url(#export-h{i})">"#);
    }
    for (layer, holes) in layered.iter().zip(&holes) {
        for p in layer {
            let color = css_color(from_u8(layers.color(p.layer())));
            out += &primitive(p, &color, defaults.stroke_width_for(p));
        }
        if !holes.is_empty() {
            out.extend(holes.iter().map(hole_marker));
            out += "</g>";
        }
    }
    out + "</svg>"
}

fn holes_of(layer: &[&Primitive]) -> Vec<PadHole> {
    let holes = layer.iter().filter_map(|p| match p {
        Primitive::PcbPad(pad) => pad_hole(pad),
        _ => None,
    });
    holes.collect()
}

struct Page {
    x: f32,
    y: f32,
    w: f32,
    h: f32,
}

impl Page {
    /// One mask for each layer with holes.
    fn masks(&self, holes: &[Vec<PadHole>]) -> String {
        let Self { x, y, w, h } = self;
        let area = format!(r#"x="{x:.2}" y="{y:.2}" width="{w:.2}" height="{h:.2}""#);
        let mut out = String::new();
        for (i, holes) in holes.iter().enumerate().filter(|(_, h)| !h.is_empty()) {
            out += &format!(r#"<mask id="export-h{i}" maskUnits="userSpaceOnUse" {area}>"#);
            out += &format!(r#"<rect {area} fill="white"/>"#);
            out.extend(
                holes
                    .iter()
                    .map(|h| circle(h.center, format_args!("{:.2}", h.r), "black")),
            );
            out += "</mask>";
        }
        if out.is_empty() {
            out
        } else {
            format!("<defs>{out}</defs>")
        }
    }
}

/// Tells viewers and other programs where the holes are.
fn hole_marker(hole: &PadHole) -> String {
    let PadHole {
        center: [cx, cy],
        r,
    } = hole;
    format!(r#"<circle class="pad-hole" cx="{cx:.2}" cy="{cy:.2}" r="{r:.2}" fill="none"/>"#)
}

fn primitive(p: &Primitive, color: &str, stroke: f32) -> String {
    match p {
        Primitive::Line(l) => segment(xy(l.a), xy(l.b), color, stroke),
        Primitive::Rect(r) | Primitive::PcbBoard(r) => rect(r, color, stroke),
        Primitive::Poly(p) => polygon(p, color, stroke),
        Primitive::Ellipse(e) => {
            let (center, radii) = ellipse_in(e.a, e.b);
            let paint = paint(e.filled, color, format_args!("{stroke:.2}"));
            ellipse(center, radii, &paint)
        }
        Primitive::Bezier(b) => bezier(b, color, stroke),
        Primitive::Text(t) => text(t, color, stroke),
        Primitive::Pin(p) => circle(xy(p.pos), PIN_RADIUS, color),
        Primitive::Connection(c) => circle(xy(c.pos), CONNECTION_RADIUS, color),
        Primitive::PcbTrack(t) => track(t, color),
        Primitive::PcbPad(p) => pad(p, color),
        Primitive::Component(_) => String::new(),
    }
}

fn paint(filled: bool, color: &str, stroke: impl Display) -> String {
    if filled {
        format!(r#"fill="{color}""#)
    } else {
        format!(r#"fill="none" stroke="{color}" stroke-width="{stroke}""#)
    }
}

fn segment([x1, y1]: [f32; 2], [x2, y2]: [f32; 2], color: &str, width: f32) -> String {
    format!(
        r#"<line x1="{x1:.2}" y1="{y1:.2}" x2="{x2:.2}" y2="{y2:.2}" stroke="{color}" stroke-width="{width}" stroke-linecap="round"/>"#
    )
}

fn circle([cx, cy]: [f32; 2], r: impl Display, color: &str) -> String {
    format!(r#"<circle cx="{cx:.2}" cy="{cy:.2}" r="{r}" fill="{color}"/>"#)
}

fn ellipse([cx, cy]: [f32; 2], [rx, ry]: [f32; 2], paint: &str) -> String {
    format!(r#"<ellipse cx="{cx:.2}" cy="{cy:.2}" rx="{rx:.2}" ry="{ry:.2}" {paint}/>"#)
}

fn rect(r: &Rect, color: &str, stroke: f32) -> String {
    let (x, y) = (r.a.x.min(r.b.x) as f32, r.a.y.min(r.b.y) as f32);
    let (w, h) = (r.a.x.abs_diff(r.b.x) as f32, r.a.y.abs_diff(r.b.y) as f32);
    let paint = paint(r.filled, color, stroke);
    format!(r#"<rect x="{x:.2}" y="{y:.2}" width="{w:.2}" height="{h:.2}" {paint}/>"#)
}

fn polygon(poly: &Poly, color: &str, stroke: f32) -> String {
    if poly.pts.len() < 2 {
        return String::new();
    }
    let points: Vec<String> = poly.pts.iter().map(|p| point(*p)).collect();
    let points = points.join(" ");
    if poly.filled && poly.pts.len() >= 3 {
        format!(r#"<polygon points="{points}" fill="{color}"/>"#)
    } else {
        let paint = paint(false, color, stroke);
        format!(r#"<polygon points="{points}" {paint} stroke-linejoin="round"/>"#)
    }
}

fn point(p: Point) -> String {
    let [x, y] = xy(p);
    format!("{x:.2},{y:.2}")
}

fn bezier(b: &Bezier, color: &str, stroke: f32) -> String {
    let [p0, p1, p2, p3] = [b.p0, b.p1, b.p2, b.p3].map(point);
    let paint = paint(false, color, stroke);
    format!(r#"<path d="M {p0} C {p1} {p2} {p3}" {paint} stroke-linecap="round"/>"#)
}

fn track(t: &PcbTrack, color: &str) -> String {
    let width = t.width as f32;
    if t.a == t.b {
        circle(xy(t.a), format_args!("{:.2}", width * 0.5), color)
    } else {
        segment(xy(t.a), xy(t.b), color, width)
    }
}

fn pad(pad: &PcbPad, color: &str) -> String {
    let [cx, cy] = xy(pad.pos);
    let [hx, hy] = pad_half_size(pad);
    let corners = match pad.style {
        PadStyle::Oval => return ellipse([cx, cy], [hx, hy], &paint(true, color, "")),
        PadStyle::Rectangular => String::new(),
        PadStyle::RoundedRect => {
            let [rx, ry] = pad_corner([hx, hy]);
            format!(r#" rx="{rx:.2}" ry="{ry:.2}""#)
        }
    };
    let (x, y) = (cx - hx, cy - hy);
    let (w, h) = (pad.dx as f32, pad.dy as f32);
    format!(
        r#"<rect x="{x:.2}" y="{y:.2}" width="{w:.2}" height="{h:.2}"{corners} fill="{color}"/>"#
    )
}

fn text(t: &Text, color: &str, stroke: f32) -> String {
    if t.text.is_empty() {
        return String::new();
    }
    let [x, y] = xy(t.pos);
    let size = (t.sy as f32).max(1.0);
    let width = t.text.chars().count() as f32 * (t.sx as f32).max(1.0);
    let font = match t.font.trim() {
        "" => DEFAULT_FONT,
        font => font,
    };
    let has = |flag| t.style & flag != 0;
    let mirrored = has(STYLE_MIRRORED);
    let place = if t.angle != 0 || mirrored {
        let mirror = if mirrored { " scale(-1,1)" } else { "" };
        let turn = -(t.angle as f32);
        format!(r#"transform="translate({x:.2},{y:.2}) rotate({turn}){mirror}" x="0" y="0""#)
    } else {
        format!(r#"x="{x:.2}" y="{y:.2}""#)
    };
    let italic = if has(STYLE_ITALIC) {
        r#" font-style="italic""#
    } else {
        ""
    };
    let bold = if has(STYLE_BOLD) {
        r#" font-weight="bold""#
    } else {
        ""
    };
    let mut out = format!(
        r#"<text {place} font-family="&quot;{}&quot;,monospace" font-size="{size:.2}" fill="{color}" textLength="{width:.2}" lengthAdjust="spacingAndGlyphs" dominant-baseline="hanging"{italic}{bold}>{}</text>"#,
        xml_escape(font),
        xml_escape(&t.text),
    );
    if has(STYLE_UNDERLINE) {
        let (start, end) = if mirrored {
            (-width, 0.0)
        } else {
            (0.0, width)
        };
        let (sin, cos) = (t.angle as f32).to_radians().sin_cos();
        let below = |along| {
            let (dx, dy) = TextLayout::map_offset(along, size, sin, cos);
            [x + dx, y + dy]
        };
        out += &segment(below(start), below(end), color, stroke);
    }
    out
}

fn xml_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '&' => out += "&amp;",
            '<' => out += "&lt;",
            '>' => out += "&gt;",
            '"' => out += "&quot;",
            '\'' => out += "&apos;",
            _ => out.push(c),
        }
    }
    out
}
