//! Characters as triangles in a unit cell: `u` goes from 0 to 1 along the advance, `v` from 0 at
//! the top of the cell to 1 at its bottom. Descenders go beyond.

use std::cell::RefCell;
use std::collections::HashMap;

use lyon::math::point;
use lyon::path::path::Builder;
use lyon::path::Path;
use lyon::tessellation::{BuffersBuilder, FillOptions, FillTessellator, FillVertex, VertexBuffers};
use ttf_parser::{Face, GlyphId, OutlineBuilder};

use super::registry::{font_key, with_font_data};

/// Three consecutive vertices make a triangle.
type Triangles = Vec<[f32; 2]>;

/// Characters of a font tessellated so far.
struct GlyphCache {
    key: String,
    glyphs: HashMap<char, Triangles>,
}

impl GlyphCache {
    fn get(&mut self, ch: char) -> &[[f32; 2]] {
        let key = &self.key;
        self.glyphs.entry(ch).or_insert_with(|| {
            if ch.is_whitespace() {
                return Triangles::new();
            }
            with_font_data(key, |data, face| tessellate(data, face, ch))
        })
    }
}

thread_local! {
    static CACHES: RefCell<HashMap<String, GlyphCache>> = RefCell::default();
}

/// Unknown fonts look like the default one.
fn with_glyphs<R>(font: &str, f: impl FnOnce(&mut GlyphCache) -> R) -> R {
    CACHES.with_borrow_mut(|caches| {
        let cache = caches.entry(font_key(font));
        f(cache.or_insert_with_key(|key| GlyphCache {
            key: key.clone(),
            glyphs: HashMap::new(),
        }))
    })
}

/// Calls `f` with the triangles of each character of `text`, blanks included.
pub(crate) fn for_each_glyph(font: &str, text: &str, mut f: impl FnMut(&[[f32; 2]])) {
    with_glyphs(font, |glyphs| {
        for ch in text.chars() {
            f(glyphs.get(ch));
        }
    });
}

/// Extents `[u0, v0, u1, v1]` of a character. `None` if it draws nothing.
fn glyph_bounds(font: &str, ch: char) -> Option<[f32; 4]> {
    with_glyphs(font, |glyphs| {
        let points = glyphs.get(ch).iter().map(|&[u, v]| [u, v, u, v]);
        points.reduce(|a, b| {
            [
                a[0].min(b[0]),
                a[1].min(b[1]),
                a[2].max(b[2]),
                a[3].max(b[3]),
            ]
        })
    })
}

/// True if a character has ink at `(u, v)`.
fn glyph_covers(font: &str, ch: char, u: f32, v: f32) -> bool {
    with_glyphs(font, |glyphs| {
        let mut triangles = glyphs.get(ch).chunks_exact(3);
        triangles.any(|t| in_triangle([u, v], [t[0], t[1], t[2]]))
    })
}

fn in_triangle(p: [f32; 2], [a, b, c]: [[f32; 2]; 3]) -> bool {
    let from_a = |q: [f32; 2]| [q[0] - a[0], q[1] - a[1]];
    let dot = |p: [f32; 2], q: [f32; 2]| p[0] * q[0] + p[1] * q[1];
    let (ac, ab, ap) = (from_a(c), from_a(b), from_a(p));
    let (cc, bc, bb) = (dot(ac, ac), dot(ac, ab), dot(ab, ab));
    let (cp, bp) = (dot(ac, ap), dot(ab, ap));
    let denominator = cc * bb - bc * bc;
    if denominator.abs() < 1e-20 {
        return false;
    }
    // Barycentric coordinates.
    let inverse = 1.0 / denominator;
    let s = (bb * cp - bc * bp) * inverse;
    let t = (cc * bp - bc * cp) * inverse;
    s >= 0.0 && t >= 0.0 && s + t <= 1.0
}

/// Let the core hit-test texts by their characters. Calling it again does nothing.
pub fn install_hit_hooks() {
    fidorust_core::primitive::install_glyph_hooks(glyph_covers, glyph_bounds);
}

/// Glyph outline as a lyon path.
struct Outline(Builder);

impl OutlineBuilder for Outline {
    fn move_to(&mut self, x: f32, y: f32) {
        self.0.begin(point(x, y));
    }

    fn line_to(&mut self, x: f32, y: f32) {
        self.0.line_to(point(x, y));
    }

    fn quad_to(&mut self, x1: f32, y1: f32, x: f32, y: f32) {
        self.0.quadratic_bezier_to(point(x1, y1), point(x, y));
    }

    fn curve_to(&mut self, x1: f32, y1: f32, x2: f32, y2: f32, x: f32, y: f32) {
        self.0
            .cubic_bezier_to(point(x1, y1), point(x2, y2), point(x, y));
    }

    fn close(&mut self) {
        self.0.close();
    }
}

fn tessellate(data: &[u8], face_index: u32, ch: char) -> Triangles {
    let Ok(face) = Face::parse(data, face_index) else {
        return Triangles::new();
    };
    let glyph = face
        .glyph_index(ch)
        .or_else(|| face.glyph_index('?'))
        .unwrap_or(GlyphId(0));
    let mut outline = Outline(Path::builder());
    if face.outline_glyph(glyph, &mut outline).is_none() {
        return Triangles::new();
    }

    let units = f32::from(face.units_per_em());
    let ascent = f32::from(face.ascender());
    let wide = face.glyph_index('M').or_else(|| face.glyph_index('0'));
    let advance = wide
        .and_then(|g| face.glyph_hor_advance(g))
        .map_or(units, f32::from)
        .max(1.0);

    let mut mesh: VertexBuffers<[f32; 2], u16> = VertexBuffers::new();
    let mut to_mesh = BuffersBuilder::new(&mut mesh, |v: FillVertex| {
        let p = v.position();
        [p.x / advance, (ascent - p.y) / units]
    });
    let options = FillOptions::tolerance((units * 0.012).max(0.5));
    let path = outline.0.build();
    let _ = FillTessellator::new().tessellate_path(&path, &options, &mut to_mesh);
    let vertices = mesh.indices.iter().map(|&i| mesh.vertices[usize::from(i)]);
    vertices.collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use fidorust_core::DEFAULT_FONT;

    fn triangles(font: &str, ch: char) -> Triangles {
        with_glyphs(font, |glyphs| glyphs.get(ch).to_vec())
    }

    #[test]
    fn characters_are_whole_triangles() {
        let a = triangles(DEFAULT_FONT, 'A');
        assert!(a.len() >= 9, "{} vertices", a.len());
        assert_eq!(a.len() % 3, 0);
    }

    #[test]
    fn the_counter_of_an_o_is_empty() {
        let grid = (0..21).flat_map(|i| (0..21).map(move |j| [i, j].map(|k| k as f32 / 20.0)));
        let (ink, empty): (Vec<_>, Vec<_>) =
            grid.partition(|&[u, v]| glyph_covers(DEFAULT_FONT, 'O', u, v));
        assert!(!ink.is_empty());
        let middle = 0.3..0.7;
        assert!(empty
            .iter()
            .any(|[u, v]| middle.contains(u) && middle.contains(v)));
    }

    #[test]
    fn blanks_draw_nothing_and_have_no_bounds() {
        assert!(triangles(DEFAULT_FONT, ' ').is_empty());
        assert_eq!(glyph_bounds(DEFAULT_FONT, ' '), None);
        assert!(!glyph_covers(DEFAULT_FONT, ' ', 0.5, 0.5));
    }

    #[test]
    fn bounds_enclose_the_ink() {
        let [u0, v0, u1, v1] = glyph_bounds(DEFAULT_FONT, 'g').unwrap();
        assert!(0.0 <= u0 && u0 < u1 && u1 <= 1.0);
        assert!(0.0 < v0 && v0 < v1);
        assert!(!glyph_covers(DEFAULT_FONT, 'g', u0 - 0.01, (v0 + v1) / 2.0));
    }

    #[test]
    fn empty_and_unknown_fonts_look_like_the_default_one() {
        let q = triangles(DEFAULT_FONT, 'Q');
        assert_eq!(triangles("", 'Q'), q);
        assert_eq!(triangles("Missing Mono Face", 'Q'), q);
    }

    #[test]
    fn triangles_include_their_sides_and_ignore_degenerate_ones() {
        let t = [[0.0, 0.0], [4.0, 0.0], [0.0, 4.0]];
        assert!(in_triangle([1.0, 1.0], t));
        assert!(in_triangle([2.0, 2.0], t));
        assert!(!in_triangle([3.0, 3.0], t));
        assert!(!in_triangle(
            [1.0, 0.0],
            [[0.0, 0.0], [1.0, 0.0], [2.0, 0.0]]
        ));
    }
}
