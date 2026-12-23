//! GPU batches, in drawing units.

use fidorust_core::{CanvasPalette, Point};
use lyon::math::point;
use lyon::path::Path;
use lyon::tessellation::{
    self, BuffersBuilder, FillOptions, FillRule, FillTessellator, VertexBuffers,
};

use crate::font::for_each_glyph;
use crate::shapes::{ellipse_in, xy};
use crate::theme::Rgba;

/// Thick segment with round caps.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, bytemuck::Pod, bytemuck::Zeroable)]
pub struct LineInstance {
    pub a: [f32; 2],
    pub b: [f32; 2],
    pub width: f32,
    pub color: Rgba,
}

/// Corner of a triangle.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, bytemuck::Pod, bytemuck::Zeroable)]
pub struct FillVertex {
    pub pos: [f32; 2],
    pub color: Rgba,
}

/// Ellipse, either stroked or filled.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, bytemuck::Pod, bytemuck::Zeroable)]
pub struct CircleInstance {
    pub center: [f32; 2],
    pub radii: [f32; 2],
    /// Size of the hole of a filled ellipse, as a fraction of the radii.
    pub inner: f32,
    /// Stroke width, `0` when filled.
    pub stroke: f32,
    pub color: Rgba,
}

/// Hole of a pad, punched once the layer of the pad is drawn.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, bytemuck::Pod, bytemuck::Zeroable)]
pub struct PadHole {
    pub center: [f32; 2],
    pub r: f32,
}

/// Where a layer ends in each batch.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct LayerEnd {
    pub fills: usize,
    pub lines: usize,
    pub circles: usize,
    pub pad_holes: usize,
}

/// Selection rectangle, in pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Marquee {
    pub corners: [f32; 4],
    pub color: [f32; 3],
}

/// Within a layer, fills are below lines and lines below circles.
/// `Primitive::paint_order` makes hit-testing agree.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Scene {
    pub fills: Vec<FillVertex>,
    pub lines: Vec<LineInstance>,
    pub circles: Vec<CircleInstance>,
    pub pad_holes: Vec<PadHole>,
    /// From the bottom one up.
    pub layers: Vec<LayerEnd>,
    /// Centres of the handles of the selection.
    pub handles: Vec<[f32; 2]>,
    pub marquee: Option<Marquee>,
}

#[derive(Clone, Copy)]
pub(crate) struct Paint {
    pub color: Rgba,
    /// Width of what is not filled.
    pub stroke: f32,
}

impl Scene {
    /// What was added since the previous call is a layer.
    pub(crate) fn end_layer(&mut self) {
        self.layers.push(LayerEnd {
            fills: self.fills.len(),
            lines: self.lines.len(),
            circles: self.circles.len(),
            pad_holes: self.pad_holes.len(),
        });
    }

    pub(crate) fn line(&mut self, a: [f32; 2], b: [f32; 2], paint: Paint) {
        self.lines.push(LineInstance {
            a,
            b,
            width: paint.stroke,
            color: paint.color,
        });
    }

    pub(crate) fn open_polyline(&mut self, pts: &[Point], paint: Paint) {
        for side in pts.windows(2) {
            self.line(xy(side[0]), xy(side[1]), paint);
        }
    }

    pub(crate) fn polygon(&mut self, pts: &[Point], filled: bool, paint: Paint) {
        if filled && pts.len() >= 3 {
            let mut outline = Path::builder();
            outline.begin(point(pts[0].x as f32, pts[0].y as f32));
            for p in &pts[1..] {
                outline.line_to(point(p.x as f32, p.y as f32));
            }
            outline.close();
            self.fill_path(&outline.build(), FillRule::NonZero, paint.color);
            return;
        }
        self.open_polyline(pts, paint);
        if pts.len() > 2 {
            self.line(xy(pts[pts.len() - 1]), xy(pts[0]), paint);
        }
    }

    /// Ellipse inscribed in the rectangle with corners `a` and `b`.
    pub(crate) fn ellipse(&mut self, a: Point, b: Point, filled: bool, paint: Paint) {
        let (center, radii) = ellipse_in(a, b);
        self.circles.push(CircleInstance {
            center,
            radii,
            inner: 0.0,
            stroke: if filled { 0.0 } else { paint.stroke },
            color: paint.color,
        });
    }

    /// Filled ellipse with a hole, `inner` times as big as the ellipse.
    pub(crate) fn disc(&mut self, center: [f32; 2], radii: [f32; 2], inner: f32, color: Rgba) {
        self.circles.push(CircleInstance {
            center,
            radii,
            inner,
            stroke: 0.0,
            color,
        });
    }

    /// Convex quadrilateral with its corners in order.
    pub(crate) fn fill_quad(&mut self, corners: [[f32; 2]; 4], color: Rgba) {
        let triangles = [0, 1, 2, 0, 2, 3].map(|i| FillVertex {
            pos: corners[i],
            color,
        });
        self.fills.extend(triangles);
    }

    pub(crate) fn fill_path(&mut self, path: &Path, rule: FillRule, color: Rgba) {
        let mut mesh: VertexBuffers<FillVertex, u16> = VertexBuffers::new();
        let mut to_mesh = BuffersBuilder::new(&mut mesh, |v: tessellation::FillVertex| {
            let pos = v.position().to_array();
            FillVertex { pos, color }
        });
        let options = FillOptions::default().with_fill_rule(rule);
        // Outlines beyond what 16-bit indices can address are drawn in part.
        let _ = FillTessellator::new().tessellate_path(path, &options, &mut to_mesh);
        let corners = mesh.indices.iter().map(|&i| mesh.vertices[usize::from(i)]);
        self.fills.extend(corners);
    }

    /// Filled characters, one every `advance`. `place` gets how far a point is along the text and
    /// how far down in the character cell, from 0 to 1.
    pub(crate) fn text(
        &mut self,
        text: &str,
        font: &str,
        advance: f32,
        color: Rgba,
        place: impl Fn(f32, f32) -> [f32; 2],
    ) {
        let mut start = 0.0;
        for_each_glyph(font, text, |triangles| {
            self.fills
                .extend(triangles.iter().map(|&[u, v]| FillVertex {
                    pos: place(u * advance + start, v),
                    color,
                }));
            start += advance;
        });
    }
}

/// How a scene is placed on a canvas.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Frame {
    /// Pixels.
    pub size: (f32, f32),
    pub pan: (f32, f32),
    pub zoom: f32,
    /// Pitch of the grid, if it is shown.
    pub grid: Option<(f32, f32)>,
    pub palette: CanvasPalette,
}
