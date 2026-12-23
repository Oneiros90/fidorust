//! A scene as SVG: small previews of components.

use fidorust_core::Point;
use serde::Serialize;

use crate::scene::{CircleInstance, FillVertex, LineInstance, Scene};
use crate::theme::css_color;

/// Border around thumbnails, as a fraction of their content.
const THUMB_BORDER: f32 = 0.14;
/// Border around cursors, in LU.
const CURSOR_BORDER: f32 = 1.5;
const MIN_RADIUS: f32 = 0.4;

/// SVG in LU, and where the pointer goes in it.
#[derive(Clone, Debug, Default, Serialize)]
pub struct CursorSvg {
    pub svg: String,
    pub ox: f32,
    pub oy: f32,
    pub w: f32,
    pub h: f32,
}

/// Square thumbnail with the whole scene in the middle.
pub fn thumb_svg(scene: &Scene, size: f32) -> String {
    let header = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="{size}" height="{size}" viewBox="0 0 {size} {size}""#
    );
    let Some([x0, y0, x1, y1]) = bounds(scene) else {
        return format!("{header}></svg>");
    };
    let (w, h) = ((x1 - x0).max(1.0), (y1 - y0).max(1.0));
    let border = THUMB_BORDER * w.max(h);
    let side = w.max(h) + 2.0 * border;
    let writer = Writer {
        origin: [x0 - (side - w) * 0.5, y0 - (side - h) * 0.5],
        scale: size / side,
    };
    format!(r#"{header} fill="none">{}</svg>"#, writer.scene(scene))
}

/// What follows the pointer while a component is being placed: `origin` is under the pointer.
pub fn cursor_svg(scene: &Scene, origin: Point) -> CursorSvg {
    let Some([x0, y0, x1, y1]) = bounds(scene) else {
        return CursorSvg::default();
    };
    let (x, y) = (x0 - CURSOR_BORDER, y0 - CURSOR_BORDER);
    let w = (x1 - x0) + 2.0 * CURSOR_BORDER;
    let h = (y1 - y0) + 2.0 * CURSOR_BORDER;
    let writer = Writer {
        origin: [0.0, 0.0],
        scale: 1.0,
    };
    let svg = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="{x} {y} {w} {h}" fill="none" overflow="visible">{}</svg>"#,
        writer.scene(scene)
    );
    CursorSvg {
        svg,
        ox: origin.x as f32 - x,
        oy: origin.y as f32 - y,
        w,
        h,
    }
}

/// `[x0, y0, x1, y1]`, without the thickness of strokes.
fn bounds(scene: &Scene) -> Option<[f32; 4]> {
    let around = |[x, y]: [f32; 2], [rx, ry]: [f32; 2]| [x - rx, y - ry, x + rx, y + ry];
    let lines = scene.lines.iter().flat_map(|l| [l.a, l.b]);
    let corners = lines.chain(scene.fills.iter().map(|v| v.pos));
    let circles = scene.circles.iter().map(|c| around(c.center, c.radii));
    let holes = scene.pad_holes.iter().map(|h| around(h.center, [h.r, h.r]));
    let boxes = corners.map(|p| around(p, [0.0, 0.0]));
    boxes.chain(circles).chain(holes).reduce(|a, b| {
        [
            a[0].min(b[0]),
            a[1].min(b[1]),
            a[2].max(b[2]),
            a[3].max(b[3]),
        ]
    })
}

struct Writer {
    /// Point of the scene in the top-left corner.
    origin: [f32; 2],
    scale: f32,
}

impl Writer {
    fn scene(&self, scene: &Scene) -> String {
        let (triangles, _) = scene.fills.as_chunks::<3>();
        let triangles = triangles.iter().map(|t| self.triangle(t));
        let lines = scene.lines.iter().map(|l| self.line(l));
        let circles = scene.circles.iter().map(|c| self.circle(c));
        triangles.chain(lines).chain(circles).collect()
    }

    fn map(&self, [x, y]: [f32; 2]) -> [f32; 2] {
        [
            (x - self.origin[0]) * self.scale,
            (y - self.origin[1]) * self.scale,
        ]
    }

    /// Strokes stay visible in small thumbnails.
    fn stroke(&self, width: f32) -> f32 {
        let min = if self.scale < 1.5 { 0.175 } else { 0.575 };
        (width * self.scale).max(min)
    }

    fn triangle(&self, corners: &[FillVertex; 3]) -> String {
        let [[x1, y1], [x2, y2], [x3, y3]] = corners.map(|v| self.map(v.pos));
        let fill = css_color(corners[0].color);
        format!(
            r#"<polygon points="{x1:.2},{y1:.2} {x2:.2},{y2:.2} {x3:.2},{y3:.2}" fill="{fill}"/>"#
        )
    }

    fn line(&self, line: &LineInstance) -> String {
        let [x1, y1] = self.map(line.a);
        let [x2, y2] = self.map(line.b);
        let color = css_color(line.color);
        let width = self.stroke(line.width);
        format!(
            r#"<line x1="{x1:.2}" y1="{y1:.2}" x2="{x2:.2}" y2="{y2:.2}" stroke="{color}" stroke-width="{width:.2}" stroke-linecap="round"/>"#
        )
    }

    fn circle(&self, c: &CircleInstance) -> String {
        let [cx, cy] = self.map(c.center);
        let [rx, ry] = c.radii.map(|r| (r * self.scale).max(MIN_RADIUS));
        let color = css_color(c.color);
        if c.inner > 0.01 {
            // A hole in the shape of the outline, as in the shader.
            let (x0, x1) = (cx - rx, cx + rx);
            let (hrx, hry) = (c.inner * rx, c.inner * ry);
            let (hx0, hx1) = (cx - hrx, cx + hrx);
            return format!(
                r#"<path fill-rule="evenodd" fill="{color}" d="M {x0:.2},{cy:.2} A {rx:.2},{ry:.2} 0 1 1 {x1:.2},{cy:.2} A {rx:.2},{ry:.2} 0 1 1 {x0:.2},{cy:.2} Z M {hx0:.2},{cy:.2} A {hrx:.2},{hry:.2} 0 1 0 {hx1:.2},{cy:.2} A {hrx:.2},{hry:.2} 0 1 0 {hx0:.2},{cy:.2} Z"/>"#
            );
        }
        let paint = if c.stroke > 0.001 {
            let width = self.stroke(c.stroke);
            format!(r#"fill="none" stroke="{color}" stroke-width="{width:.2}""#)
        } else {
            format!(r#"fill="{color}""#)
        };
        format!(r#"<ellipse cx="{cx:.2}" cy="{cy:.2}" rx="{rx:.2}" ry="{ry:.2}" {paint}/>"#)
    }
}
