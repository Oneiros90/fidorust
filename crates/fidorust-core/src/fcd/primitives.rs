//! Primitive lines, and the `LB` lines that tie a label to the object it names.

use super::header::push_header;
use super::tokens::{font_from_token, font_token, opcode_args, push_numbers, TokenCursor, EOL};
use crate::geom::Point;
use crate::labels::compact_ids;
use crate::layers::LayerId;
use crate::primitive::{
    ComponentRef, PadAccess, PadStyle, PcbPad, Primitive, Text, DEFAULT_FONT, MAX_POLY_VERTICES,
};

pub fn parse_primitive_line(line: &str) -> Option<Primitive> {
    let line = line.trim();
    let args = TokenCursor::new(line.get(2..)?);
    let opcode = line[..2].to_ascii_uppercase();
    let filled = opcode.ends_with('P');
    Some(match opcode.as_str() {
        "LI" => Primitive::line(args.point(0)?, args.point(2)?, args.layer(4)),
        "SA" => Primitive::connection(args.point(0)?, args.layer(2)),
        "PN" => Primitive::pin(args.point(0)?, args.layer(2)),
        "BE" => Primitive::bezier(
            args.point(0)?,
            args.point(2)?,
            args.point(4)?,
            args.point(6)?,
            args.layer(8),
        ),
        "RP" | "RV" => Primitive::rect(args.point(0)?, args.point(2)?, filled, args.layer(4)),
        "BP" | "BV" => Primitive::pcb_board(args.point(0)?, args.point(2)?, filled, args.layer(4)),
        "EP" | "EV" => Primitive::ellipse(args.point(0)?, args.point(2)?, filled, args.layer(4)),
        "PP" | "PV" => {
            let (pts, layer) = poly_points(&args)?;
            Primitive::poly(pts, filled, layer)
        }
        "PL" => Primitive::pcb_track(
            args.point(0)?,
            args.point(2)?,
            args.i32(4)?.max(1),
            args.layer(5),
        ),
        "PA" => Primitive::PcbPad(PcbPad {
            pos: args.point(0)?,
            dx: args.i32(2)?,
            dy: args.i32(3)?,
            hole: args.i32(4)?,
            style: PadStyle::from_i32(args.i32(5)?),
            layer: args.layer(6),
            access: args.i32(7).map(PadAccess::from_i32).unwrap_or_default(),
            label_id: None,
        }),
        "TE" => Primitive::Text(Text {
            pos: args.point(0)?,
            sy: 5,
            sx: 3,
            angle: 0,
            style: 0,
            layer: LayerId(0),
            font: DEFAULT_FONT.into(),
            text: args.text(2),
            simple: true,
            label_id: None,
        }),
        // `TX` is the older `TY`, without a layer.
        "TX" => styled_text(&args, LayerId(0), 6)?,
        "TY" => styled_text(&args, LayerId::from_i32(args.i32(6)?), 7)?,
        "MC" => component(&args)?,
        _ => return None,
    })
}

/// Coordinates, then the layer when their number is odd.
fn poly_points(args: &TokenCursor) -> Option<(Vec<Point>, LayerId)> {
    let numbers = args.numbers();
    let pairs = numbers.chunks_exact(2);
    let layer = pairs.remainder().first().copied().map(LayerId::from_i32);
    if pairs.len() < 2 {
        return None;
    }
    let pts = pairs.take(MAX_POLY_VERTICES);
    let pts = pts.map(|xy| Point::new(xy[0], xy[1])).collect();
    Some((pts, layer.unwrap_or_default()))
}

fn styled_text(args: &TokenCursor, layer: LayerId, font_at: usize) -> Option<Primitive> {
    Some(Primitive::Text(Text {
        pos: args.point(0)?,
        sy: args.i32(2)?,
        sx: args.i32(3)?,
        angle: args.i32(4)?,
        style: args.get(5)?.parse().unwrap_or(0),
        layer,
        font: font_from_token(args.get(font_at)?),
        text: args.text(font_at + 1),
        simple: false,
        label_id: None,
    }))
}

/// `MC <x> <y> <rotations> <mirrored> <name> [layer]`
fn component(args: &TokenCursor) -> Option<Primitive> {
    let name = args.text(4);
    let (name, layer) = split_component_layer(name.trim());
    if name.is_empty() {
        return None;
    }
    Some(Primitive::Component(ComponentRef {
        pos: args.point(0)?,
        rotations: (args.i32(2)? as u8) % 4,
        mirrored: args.i32(3)? != 0,
        name: name.trim_start_matches('~').to_string(),
        standard: name.starts_with('~') || !name.contains('.'),
        layer: layer.unwrap_or_default(),
        use_component_layers: layer.is_none(),
        label_id: None,
    }))
}

/// A trailing integer assigns the instance to a project layer. Without one the instance keeps
/// the layers of its definition, as in classic FidoCAD.
fn split_component_layer(name: &str) -> (&str, Option<LayerId>) {
    let split = name.rsplit_once(char::is_whitespace).and_then(|(name, n)| {
        let digits = n.bytes().all(|b| b.is_ascii_digit());
        let layer = n.parse().ok().filter(|_| digits)?;
        Some((name.trim_end(), Some(LayerId::from_i32(layer))))
    });
    split.unwrap_or((name, None))
}

/// The primitive's own line. A label tie needs the whole list: see [`push_primitives`].
pub fn serialize_primitive(p: &Primitive) -> String {
    let mut line = p.opcode().to_string();
    push_numbers(
        &mut line,
        p.control_points().iter().flat_map(|pt| [pt.x, pt.y]),
    );
    let layer = i32::from(p.layer().0);
    // Layer 0 goes without saying, except in `TY` and `MC` lines.
    let mut trailing_layer = (layer != 0).then_some(layer);
    match p {
        Primitive::PcbTrack(track) => push_numbers(&mut line, [track.width]),
        Primitive::PcbPad(pad) => {
            push_numbers(&mut line, [pad.dx, pad.dy, pad.hole, pad.style as i32]);
            if pad.access != PadAccess::Both {
                push_numbers(&mut line, [layer, pad.access as i32]);
                trailing_layer = None;
            }
        }
        Primitive::Text(t) => {
            if !t.simple {
                let font = font_token(&t.font);
                push_numbers(&mut line, [t.sy, t.sx, t.angle]);
                line.push_str(&format!(" {} {layer} {font}", t.style));
            }
            line.push(' ');
            line.push_str(&t.text);
            trailing_layer = None;
        }
        Primitive::Component(c) => {
            push_numbers(&mut line, [i32::from(c.rotations), i32::from(c.mirrored)]);
            line.push(' ');
            line.push_str(&c.name);
            trailing_layer = (!c.use_component_layers).then_some(layer);
        }
        _ => {}
    }
    push_numbers(&mut line, trailing_layer);
    line.push_str(EOL);
    line
}

/// One after the other, with an `LB` line after both ends of each label tie.
pub fn push_primitives(out: &mut String, prims: &[Primitive]) {
    let ids = compact_ids(prims);
    for (i, p) in prims.iter().enumerate() {
        out.push_str(&serialize_primitive(p));
        if let Some(id) = ids.get(&i) {
            out.push_str(&format!("LB {id}{EOL}"));
        }
    }
}

pub fn serialize_clipboard(prims: &[Primitive]) -> String {
    let mut out = String::new();
    push_header(&mut out, "FIDOCAD", "");
    push_primitives(&mut out, prims);
    out
}

/// Reads a list of primitives line by line.
#[derive(Default)]
pub struct PrimitiveReader {
    /// The line above is a primitive, so an `LB` line can tie it.
    tieable: bool,
}

impl PrimitiveReader {
    /// A line of another kind was read: it separates a primitive from a following `LB` line.
    pub fn interrupt(&mut self) {
        self.tieable = false;
    }

    /// Add the primitive on `line` to `prims`, or tie the last one. False when `line` does neither.
    pub fn read(&mut self, line: &str, prims: &mut Vec<Primitive>) -> bool {
        let above = prims.last_mut().filter(|_| self.tieable);
        self.tieable = false;
        if let (Some(id), Some(p)) = (parse_lb_line(line), above) {
            return p.set_label_id(Some(id));
        }
        let Some(p) = parse_primitive_line(line) else {
            return false;
        };
        prims.push(p);
        self.tieable = true;
        true
    }
}

/// `LB <id>` ties the object and the label that carry the same number. The line follows each of
/// the two, so `MC`, `PA` and `TY` stay as classic FidoCAD wrote them.
fn parse_lb_line(line: &str) -> Option<u32> {
    let args = opcode_args(line, "LB")?;
    args.split_ascii_whitespace().next()?.parse().ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lines_roundtrip() {
        for line in [
            "LI 0 0 10 20",
            "LI -5 0 10 20 3",
            "RV 0 0 10 20",
            "RP 0 0 10 20 1",
            "BV 0 0 10 20",
            "BP 0 0 10 20 2",
            "EV 0 0 10 20",
            "EP 0 0 10 20 1",
            "PV 0 0 10 20",
            "PP 0 0 10 20 30 5 1",
            "BE 0 1 2 3 4 5 6 7",
            "BE 0 1 2 3 4 5 6 7 9",
            "PN 4 5",
            "SA 4 5 2",
            "PL 0 0 10 20 4",
            "PL 0 0 10 20 4 1",
            "PA 4 5 18 12 8 1",
            "PA 4 5 18 12 8 0 3",
            "PA 4 5 18 12 8 2 0 1",
            "PA 4 5 18 12 8 2 3 2",
            "TE 4 5 plain text",
            "TY 4 5 8 6 90 3 0 * styled  text",
            "TY 4 5 8 6 90 3 2 Lucida++Console x",
            "MC 4 5 1 0 045",
            "MC 4 5 3 1 project.C01 2",
            "MC 4 5 0 0 project.C01 0",
        ] {
            let p = parse_primitive_line(line).expect(line);
            assert_eq!(serialize_primitive(&p), format!("{line}\r\n"));
        }
    }

    #[test]
    fn incomplete_or_foreign_lines_are_refused() {
        for line in [
            "",
            "L",
            "€",
            "LI",
            "LI 0 0 1",
            "LI 0 0 1 x",
            "PV 0 0 1",
            "BE 0 1 2 3 4 5 6",
            "PL 0 0 1 1",
            "PA 0 0 1 1 1",
            "TX 0 0 1 1 0 0",
            "TY 0 0 1 1 0 0 0",
            "MC 0 0 0 0",
            "ZZ 1 2 3 4",
        ] {
            assert_eq!(parse_primitive_line(line), None, "{line}");
        }
    }

    #[test]
    fn poly_reads_an_odd_number_as_the_layer() {
        let poly = |line: &str| match parse_primitive_line(line) {
            Some(Primitive::Poly(p)) => (p.pts.len(), p.layer.0),
            other => panic!("{line}: {other:?}"),
        };
        assert_eq!(poly("PV 0 0 1 1"), (2, 0));
        assert_eq!(poly("PV 0 0 1 1 3"), (2, 3));
        let long = format!("PV{} 2", " 1 1".repeat(MAX_POLY_VERTICES + 3));
        assert_eq!(poly(&long), (MAX_POLY_VERTICES, 2));
    }

    #[test]
    fn tx_has_no_layer() {
        let p = parse_primitive_line("TX 1 2 8 6 0 0 * hi there").unwrap();
        assert_eq!(serialize_primitive(&p), "TY 1 2 8 6 0 0 0 * hi there\r\n");
    }

    #[test]
    fn tie_follows_its_primitive() {
        let mut prims = Vec::new();
        let mut reader = PrimitiveReader::default();
        assert!(!reader.read("LB 1", &mut prims));
        assert!(reader.read("PN 0 0", &mut prims));
        assert!(reader.read("LB 7", &mut prims));
        assert!(!reader.read("LB 8", &mut prims));
        assert_eq!(prims[0].label_id(), Some(7));
        assert!(reader.read("PN 0 0", &mut prims));
        reader.interrupt();
        assert!(!reader.read("LB 9", &mut prims));
        assert!(reader.read("LI 0 0 1 1", &mut prims));
        assert!(!reader.read("LB 9", &mut prims), "a line has no label");
    }
}
