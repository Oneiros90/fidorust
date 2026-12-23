//! Project and sheet settings: `LD` layers, `CN` common nodes, `PD` drawing defaults, `PS` grid.

use super::tokens::{
    font_from_token, font_token, opcode_args, push_numbers, TokenCursor as Args, EOL,
};
use crate::consts::{Limits, GRID_PITCH, SNAP_PITCH, STROKE_HUNDREDTHS, TEXT_SIZE};
use crate::document::{GridSettings, PrimitiveDefaults, ShapeDefaults, Sheet};
use crate::layers::LayerInfo;
use crate::primitive::PadStyle;

const COLOR: Limits = Limits::new(0, 255);
const AT_LEAST_ONE: Limits = Limits::new(1, i32::MAX);
const NOT_NEGATIVE: Limits = Limits::new(0, i32::MAX);

/// `LD <r> <g> <b> <visible> [a] <name…>`: `a` is optional (0–255, default 255).
pub fn parse_ld_line(line: &str) -> Option<LayerInfo> {
    let args = Args::new(opcode_args(line, "LD")?);
    let channel = |i: usize| args.i32(i).map(|v| COLOR.clamp(v) as u8);
    let (r, g, b) = (channel(0)?, channel(1)?, channel(2)?);
    let show = args.i32(3)? != 0;
    let alpha = alpha_at(&args, 4);
    let name_at = if alpha.is_some() { 5 } else { 4 };
    let alpha = alpha.unwrap_or(255);
    Some(LayerInfo::new(args.text(name_at), [r, g, b, alpha], show))
}

fn alpha_at(args: &Args, i: usize) -> Option<u8> {
    args.i32(i).and_then(|a| u8::try_from(a).ok())
}

pub fn push_ld_line(out: &mut String, layer: &LayerInfo) {
    let [r, g, b, alpha] = layer.color.map(i32::from);
    // A name like `2 copper` would lose its number, read as the alpha that is not there.
    let is_ambiguous = alpha_at(&Args::new(&layer.name), 0).is_some();
    out.push_str("LD");
    push_numbers(out, [r, g, b, i32::from(layer.show)]);
    push_numbers(out, (alpha != 255 || is_ambiguous).then_some(alpha));
    out.push(' ');
    out.push_str(&layer.name);
    out.push_str(EOL);
}

/// `CN <name>[ | <name>…]`: components that are one electrical node, named as in their `MC` line.
pub fn parse_cn_line(line: &str) -> Option<Vec<String>> {
    let mut names: Vec<String> = Vec::new();
    for name in opcode_args(line, "CN")?.split('|').map(str::trim) {
        if !name.is_empty() && !names.iter().any(|n| n == name) {
            names.push(name.to_string());
        }
    }
    (!names.is_empty()).then_some(names)
}

pub fn push_cn_line(out: &mut String, group: &[String]) {
    let names: Vec<&str> = group
        .iter()
        .map(String::as_str)
        .filter(|name| !name.is_empty())
        .collect();
    if !names.is_empty() {
        out.push_str("CN ");
        out.push_str(&names.join(" | "));
        out.push_str(EOL);
    }
}

/// What a `PS` line says of its sheet and, the first one, of the project.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SheetSettings {
    pub grid: GridSettings,
    pub hide_component_origin: bool,
    /// Defaults of every shape in older files: `PD` lines took their place.
    pub legacy_shape: ShapeDefaults,
}

/// `PS <gridX> <gridY> <snapX> <snapY> <showGrid> <snapEnable> <hideOrigin> [<stroke> <filled>]`
///
/// Missing fields keep their default.
pub fn parse_ps_line(line: &str) -> Option<SheetSettings> {
    let args = Args::new(opcode_args(line, "PS")?);
    let mut grid = GridSettings::default();
    let mut hide_component_origin = true;
    let mut legacy_shape = ShapeDefaults::default();
    args.read_i32(0, GRID_PITCH, &mut grid.grid);
    args.read_i32(1, GRID_PITCH, &mut grid.grid_y);
    args.read_i32(2, SNAP_PITCH, &mut grid.snap);
    args.read_i32(3, SNAP_PITCH, &mut grid.snap_y);
    args.read_flag(4, &mut grid.show_grid);
    args.read_flag(5, &mut grid.snap_enable);
    args.read_flag(6, &mut hide_component_origin);
    args.read_i32(7, STROKE_HUNDREDTHS, &mut legacy_shape.stroke_hundredths);
    args.read_flag(8, &mut legacy_shape.filled);
    Some(SheetSettings {
        grid,
        hide_component_origin,
        legacy_shape,
    })
}

pub fn push_ps_line(out: &mut String, sheet: &Sheet, hide_component_origin: bool) {
    out.push_str("PS");
    push_numbers(out, [sheet.grid, sheet.grid_y, sheet.snap, sheet.snap_y]);
    push_numbers(
        out,
        [sheet.show_grid, sheet.snap_enable, hide_component_origin].map(i32::from),
    );
    out.push_str(EOL);
}

/// `PD <kind> <params…>`: defaults of one drawing tool.
///
/// Returns `true` when the line is a `PD` opcode. Unknown kinds are consumed and ignored.
pub fn apply_pd_line(line: &str, defaults: &mut PrimitiveDefaults) -> bool {
    let Some(args) = opcode_args(line, "PD").map(Args::new) else {
        return false;
    };
    let stroke = |slot: &mut i32| args.read_i32(1, STROKE_HUNDREDTHS, slot);
    let shape = |shape: &mut ShapeDefaults| {
        stroke(&mut shape.stroke_hundredths);
        args.read_flag(2, &mut shape.filled);
    };
    let kind = args.get(0).unwrap_or_default().to_ascii_uppercase();
    match kind.as_str() {
        "LI" => stroke(&mut defaults.line_stroke_hundredths),
        "BE" => stroke(&mut defaults.bezier_stroke_hundredths),
        "RV" => shape(&mut defaults.rect),
        "BV" => shape(&mut defaults.board),
        "EV" => shape(&mut defaults.ellipse),
        "PV" => shape(&mut defaults.poly),
        "TY" => {
            let text = &mut defaults.text;
            args.read_i32(1, TEXT_SIZE, &mut text.sy);
            args.read_i32(2, TEXT_SIZE, &mut text.sx);
            if let Some(style) = args.i32(3) {
                text.style = style.max(0) as u32;
            }
            let font = args.text(4);
            if !font.is_empty() {
                text.font = font_from_token(&font);
            }
        }
        "PL" => args.read_i32(1, AT_LEAST_ONE, &mut defaults.track_width),
        "PA" => {
            let pad = &mut defaults.pad;
            args.read_i32(1, AT_LEAST_ONE, &mut pad.dx);
            args.read_i32(2, AT_LEAST_ONE, &mut pad.dy);
            args.read_i32(3, NOT_NEGATIVE, &mut pad.hole);
            if let Some(style) = args.i32(4) {
                pad.style = PadStyle::from_i32(style);
            }
        }
        _ => {}
    }
    true
}

pub fn push_pd_lines(out: &mut String, defaults: &PrimitiveDefaults) {
    let shape = |s: &ShapeDefaults| format!("{} {}", s.stroke_hundredths, i32::from(s.filled));
    let (text, pad) = (&defaults.text, &defaults.pad);
    let font = font_token(&text.font);
    let lines = [
        ("LI", defaults.line_stroke_hundredths.to_string()),
        ("BE", defaults.bezier_stroke_hundredths.to_string()),
        ("RV", shape(&defaults.rect)),
        ("BV", shape(&defaults.board)),
        ("EV", shape(&defaults.ellipse)),
        ("PV", shape(&defaults.poly)),
        (
            "TY",
            format!("{} {} {} {font}", text.sy, text.sx, text.style),
        ),
        ("PL", defaults.track_width.to_string()),
        (
            "PA",
            format!("{} {} {} {}", pad.dx, pad.dy, pad.hole, pad.style as i32),
        ),
    ];
    for (kind, params) in lines {
        out.push_str(&format!("PD {kind} {params}{EOL}"));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ld_alpha_is_optional() {
        let opaque = parse_ld_line("LD 1 2 300 0 My layer").unwrap();
        assert_eq!(opaque, LayerInfo::new("My layer", [1, 2, 255, 255], false));
        let translucent = parse_ld_line("ld 1 2 3 1 80 My layer").unwrap();
        assert_eq!(translucent.color, [1, 2, 3, 80]);
        assert_eq!(translucent.name, "My layer");
        for layer in [opaque, translucent] {
            let mut line = String::new();
            push_ld_line(&mut line, &layer);
            assert_eq!(parse_ld_line(line.trim_end()), Some(layer));
        }
        assert!(parse_ld_line("LD 1 2 3").is_none());
    }

    #[test]
    fn names_that_begin_with_a_number_are_kept() {
        for (name, expected) in [
            ("2 copper", "LD 1 2 3 1 255 2 copper\r\n"),
            ("255", "LD 1 2 3 1 255 255\r\n"),
            ("256 copper", "LD 1 2 3 1 256 copper\r\n"),
            ("2nd copper", "LD 1 2 3 1 2nd copper\r\n"),
        ] {
            let layer = LayerInfo::new(name, [1, 2, 3, 255], true);
            let mut line = String::new();
            push_ld_line(&mut line, &layer);
            assert_eq!(line, expected);
            assert_eq!(parse_ld_line(line.trim_end()), Some(layer));
        }
    }

    #[test]
    fn cn_drops_blanks_and_repeats() {
        let names = parse_cn_line("CN 045 | project.C01 || 045").unwrap();
        assert_eq!(names, ["045", "project.C01"]);
        let mut line = String::new();
        push_cn_line(&mut line, &names);
        assert_eq!(line, "CN 045 | project.C01\r\n");
        assert!(parse_cn_line("CN  | ").is_none());
        push_cn_line(&mut line, &[String::new()]);
        assert_eq!(line, "CN 045 | project.C01\r\n");
    }

    #[test]
    fn ps_clamps_and_keeps_defaults() {
        let s = parse_ps_line("PS 99 0 3 x 0 1 0 5000 1").unwrap();
        let default = GridSettings::default();
        assert_eq!((s.grid.grid, s.grid.grid_y, s.grid.snap), (40, 1, 3));
        assert_eq!((s.grid.snap_y, s.grid.show_grid), (default.snap_y, false));
        assert!(!s.hide_component_origin && s.legacy_shape.filled);
        assert_eq!(s.legacy_shape.stroke_hundredths, 2000);
        assert_eq!(parse_ps_line("PS").map(|s| s.grid), Some(default));
        assert!(parse_ps_line("PSX 1").is_none());
    }

    #[test]
    fn pd_lines_roundtrip() {
        let mut defaults = PrimitiveDefaults::default();
        let lines = "PD LI 50\r\nPD BE 60\r\nPD RV 70 1\r\nPD BV 80 0\r\nPD EV 90 1\r\n\
                     PD PV 100 0\r\nPD TY 8 6 3 Lucida++Console\r\nPD PL 9\r\nPD PA 20 10 0 2\r\n";
        for line in lines.lines() {
            assert!(apply_pd_line(line, &mut defaults), "{line}");
        }
        let mut out = String::new();
        push_pd_lines(&mut out, &defaults);
        assert_eq!(out, lines);
    }

    #[test]
    fn pd_consumes_unknown_kinds() {
        let mut defaults = PrimitiveDefaults::default();
        assert!(apply_pd_line("PD", &mut defaults));
        assert!(apply_pd_line("PD ZZ 9", &mut defaults));
        assert_eq!(defaults, PrimitiveDefaults::default());
        assert!(!apply_pd_line("PDX", &mut defaults));
    }
}
