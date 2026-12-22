use fidorust_core::parse::{builtin_libraries, parse_document, parse_primitive_line};
use fidorust_core::primitive::STYLE_MIRRORED;
use fidorust_core::serialize::{serialize_document, serialize_primitive};
use fidorust_core::{
    ComponentRef, Connection, DblClickAction, Document, Editor, Ellipse, LayerId, Line, PadAccess,
    PadStyle, PcbBoard, PcbPad, PcbTrack, Point, Poly, Primitive, PropPatch, Rect, Text, Tool,
    Transform, COMPONENT_ORIGIN, DEFAULT_FONT,
};

const WEBSITE_SAMPLE: &str = r#"[FIDOCAD]
MC 65 35 0 0 410
MC 65 55 0 0 420
LI 65 35 65 55
LI 80 45 95 45
LI 65 45 50 45
MC 80 65 0 0 040
SA 80 45
LI 95 43 95 47
LI 95 47 102 47
LI 95 43 102 43
LI 102 43 105 45
LI 105 45 102 47
LI 40 43 40 47
LI 40 47 47 47
LI 40 43 47 43
LI 47 43 50 45
LI 50 45 47 47
SA 65 45
TE 40 35 IN
TE 95 35 OUT
MC 80 25 3 0 010
"#;

#[test]
fn parse_website_sample() {
    let doc = parse_document(WEBSITE_SAMPLE).unwrap();
    assert!(doc.primitives.len() >= 20);
    let macros = doc
        .primitives
        .iter()
        .filter(|p| matches!(p, Primitive::Component(ComponentRef { .. })))
        .count();
    assert_eq!(macros, 4);
    let texts = doc
        .primitives
        .iter()
        .filter(|p| matches!(p, Primitive::Text(Text { .. })))
        .count();
    assert_eq!(texts, 2);
}

#[test]
fn skip_fcj_and_splines() {
    let src = "[FIDOCAD]\nLI 0 0 10 10\nFCJ 1 0 8 4 0 0\nCV 0 0 0 10 10 0\nFJC A 0.5\nSA 5 5\n";
    let doc = parse_document(src).unwrap();
    assert_eq!(doc.primitives.len(), 2);
}

#[test]
fn layer_omitted_means_zero() {
    let p = parse_primitive_line("LI 1 2 3 4").unwrap();
    match p {
        Primitive::Line(Line { layer, .. }) => assert_eq!(layer.0, 0),
        _ => panic!("expected line"),
    }
    let p = parse_primitive_line("LI 1 2 3 4 7").unwrap();
    match p {
        Primitive::Line(Line { layer, .. }) => assert_eq!(layer.0, 7),
        _ => panic!(),
    }
}

#[test]
fn roundtrip_line_layer() {
    let p = parse_primitive_line("LI 10 20 30 40 2").unwrap();
    let s = serialize_primitive(&p);
    assert_eq!(s, "LI 10 20 30 40 2\r\n");
    let p0 = parse_primitive_line("LI 10 20 30 40").unwrap();
    assert_eq!(serialize_primitive(&p0), "LI 10 20 30 40\r\n");
}

#[test]
fn alimentatore_golden() {
    let src = include_str!("Alimentatore.fcd");
    let doc = parse_document(src).unwrap();
    assert!(doc.title.contains("Alimentatore"));
    assert!(doc.primitives.len() > 50);
    let out = serialize_document(&doc, None);
    let doc2 = parse_document(&out).unwrap();
    assert_eq!(doc.primitives.len(), doc2.primitives.len());
}

#[test]
fn builtin_stdlib_has_resistor() {
    let libs = builtin_libraries();
    let found = libs.lookup("080").expect("resistor 080");
    assert!(found.1.name.to_lowercase().contains("resist"));
    assert!(!found.1.primitives.is_empty());
}

#[test]
fn macro_transform_matches_fidocad() {
    use fidorust_core::geom::{Point, Transform};
    use fidorust_core::COMPONENT_ORIGIN;

    let xf = |origin, rotations, mirrored| Transform {
        origin,
        rotations,
        mirrored,
    };

    // FidoCadJ MapCoordinates: local (110, 100) at MC 105 30 0 0 → (115, 30)
    assert_eq!(
        xf(Point::new(105, 30), 0, false).apply(Point::new(110, 100), COMPONENT_ORIGIN),
        Point::new(115, 30)
    );

    // MC 105 30 1 0 210 — diode tip at macro (110, 90)
    assert_eq!(
        xf(Point::new(105, 30), 1, false).apply(Point::new(110, 90), COMPONENT_ORIGIN),
        Point::new(115, 40)
    );

    // MC 115 80 3 0 210
    assert_eq!(
        xf(Point::new(115, 80), 3, false).apply(Point::new(110, 90), COMPONENT_ORIGIN),
        Point::new(105, 70)
    );

    // Mirrored macro 300 at (195, 100) 0 1
    assert_eq!(
        xf(Point::new(195, 100), 0, true).apply(Point::new(110, 100), COMPONENT_ORIGIN),
        Point::new(185, 100)
    );
}

#[test]
fn expand_terminal() {
    let libs = builtin_libraries();
    let doc = parse_document("[FIDOCAD]\nMC 10 10 0 0 000\n").unwrap();
    let flat = fidorust_core::library::expand_primitive(&doc.primitives[0], &libs);
    assert!(flat.len() >= 2);
}

#[test]
fn mc_optional_layer_token() {
    let doc = parse_document("[FIDOCAD]\nMC 10 20 0 0 080 2\n").unwrap();
    match &doc.primitives[0] {
        Primitive::Component(c) => {
            assert_eq!(c.name, "080");
            assert_eq!(c.layer.0, 2);
            assert!(!c.use_component_layers);
        }
        _ => panic!(),
    }
    let out = serialize_document(&doc, None);
    assert!(out.contains("MC 10 20 0 0 080 2"), "{out}");
}

#[test]
fn mc_missing_layer_uses_component_layers() {
    let p = parse_primitive_line("MC 10 20 0 0 080").unwrap();
    match &p {
        Primitive::Component(c) => {
            assert!(c.use_component_layers);
            assert_eq!(c.layer.0, 0);
        }
        _ => panic!(),
    }
    assert_eq!(serialize_primitive(&p), "MC 10 20 0 0 080\r\n");
}

#[test]
fn mc_layer_zero_token_assigns_layer() {
    let p = parse_primitive_line("MC 10 20 0 0 080 0").unwrap();
    match &p {
        Primitive::Component(c) => {
            assert!(!c.use_component_layers);
            assert_eq!(c.layer.0, 0);
        }
        _ => panic!(),
    }
    assert_eq!(serialize_primitive(&p), "MC 10 20 0 0 080 0\r\n");
}

#[test]
fn hover_label_includes_component_id() {
    let p = parse_primitive_line("MC 10 20 0 0 080").unwrap();
    assert_eq!(p.hover_label(), "MC 080");
    let p = parse_primitive_line("MC 10 20 0 0 project.C01").unwrap();
    assert_eq!(p.hover_label(), "MC C01");
    let p = parse_primitive_line("LI 0 0 10 0 0").unwrap();
    assert_eq!(p.hover_label(), "LI");
}

#[test]
fn mirrored_text_aabb_extends_left_of_origin() {
    let p = parse_primitive_line("TY 1100 265 30 15 0 5 1 * Propic2 compatible PCB").unwrap();
    let bb = p.aabb();
    // style 5 includes mirrored (bit 4): glyphs sit left of pos, not right.
    assert!(bb.max.x <= 1100, "max.x={} should be ≤ origin", bb.max.x);
    assert!(
        bb.min.x < 1100 - 100,
        "min.x={} should cover the string leftward",
        bb.min.x
    );
    assert!(bb.min.y <= 265);
    assert!(bb.max.y >= 265 + 30);
}

#[test]
fn axis_aligned_text_aabb_extends_right_of_origin() {
    let p = parse_primitive_line("TY 100 200 20 10 0 0 0 * Hello").unwrap();
    let bb = p.aabb();
    assert_eq!(bb.min, Point::new(100, 200));
    assert_eq!(bb.max, Point::new(100 + 10 * 5, 200 + 20));
}

#[test]
fn star_token_is_courier_prime_and_roundtrips() {
    let p = parse_primitive_line("TY 0 0 4 3 0 0 0 * Hello").unwrap();
    match &p {
        Primitive::Text(t) => {
            assert_eq!(t.font, DEFAULT_FONT);
            assert_eq!(t.font, "Courier Prime");
        }
        other => panic!("expected text, got {other:?}"),
    }
    let out = serialize_primitive(&p);
    assert!(
        out.contains(" * Hello"),
        "default font must serialize as *: {out}"
    );
}

#[test]
fn text_angle_90_aabb_goes_up() {
    let p = parse_primitive_line("TY 301 203 4 2 90 1 0 * Azzurro").unwrap();
    let bb = p.aabb();
    assert!(
        bb.max.y <= 203,
        "90° CCW must not extend below origin, max.y={}",
        bb.max.y
    );
    assert!(
        bb.min.y < 203 - 10,
        "baseline should go up, min.y={}",
        bb.min.y
    );
    assert!(bb.max.x > 301);
}

#[test]
fn text_angle_90_hit_is_above_origin() {
    let p = parse_primitive_line("TY 301 203 4 2 90 1 0 * Azzurro").unwrap();
    assert!(
        p.body_hit(Point::new(301, 198), 0.0),
        "point above origin should hit"
    );
    assert!(
        !p.body_hit(Point::new(301, 208), 0.0),
        "point below origin should miss"
    );
}

#[test]
fn rotate_selected_swaps_pad_width_and_height() {
    let mut ed = Editor::new(builtin_libraries());
    ed.doc_mut().insert(Primitive::PcbPad(PcbPad {
        pos: Point::new(10, 20),
        dx: 40,
        dy: 12,
        hole: 8,
        style: PadStyle::Rectangular,
        layer: LayerId(1),
        access: PadAccess::Both,
        instance_name: String::new(),
    }));
    ed.set_selected(vec![0]);
    ed.rotate_selected();
    match &ed.doc().primitives[0] {
        Primitive::PcbPad(pad) => {
            assert_eq!(pad.pos, Point::new(10, 20));
            assert_eq!((pad.dx, pad.dy), (12, 40));
            assert_eq!(pad.hole, 8);
        }
        _ => panic!("expected pad"),
    }
    ed.rotate_selected();
    match &ed.doc().primitives[0] {
        Primitive::PcbPad(pad) => assert_eq!((pad.dx, pad.dy), (40, 12)),
        _ => panic!("expected pad"),
    }
}

#[test]
fn rotate_selected_increments_text_angle() {
    let mut ed = Editor::new(builtin_libraries());
    ed.doc_mut().insert(sample_text(Point::new(10, 20), "AB"));
    ed.set_selected(vec![0]);
    ed.rotate_selected();
    match &ed.doc().primitives[0] {
        Primitive::Text(t) => assert_eq!(t.angle, 90),
        _ => panic!("expected text"),
    }
    ed.rotate_selected();
    match &ed.doc().primitives[0] {
        Primitive::Text(t) => assert_eq!(t.angle, 180),
        _ => panic!("expected text"),
    }
}

#[test]
fn apply_transform_rotates_text_angle_with_map_coordinates() {
    let mut p = parse_primitive_line("TY 110 100 4 2 180 1 1 * +").unwrap();
    p.apply_transform(Transform {
        origin: COMPONENT_ORIGIN,
        rotations: 1,
        mirrored: false,
    });
    match &p {
        Primitive::Text(t) => {
            // Clockwise MapCoordinates step: (10,0) → (0,10), angle 180 − 90.
            assert_eq!(t.pos, Point::new(100, 110));
            assert_eq!(t.angle, 90);
        }
        other => panic!("expected text, got {other:?}"),
    }

    let mut q = parse_primitive_line("TY 110 100 4 2 180 1 1 * +").unwrap();
    q.apply_transform(Transform {
        origin: COMPONENT_ORIGIN,
        rotations: 3,
        mirrored: false,
    });
    match &q {
        Primitive::Text(t) => {
            // CCW step used by rotate_at: (10,0) → (0,−10), angle 180 + 90.
            assert_eq!(t.pos, Point::new(100, 90));
            assert_eq!(t.angle, 270);
        }
        other => panic!("expected text, got {other:?}"),
    }
}

#[test]
fn apply_transform_mirrors_text_style_like_specchia() {
    let mut p = parse_primitive_line("TY 110 100 4 2 0 1 1 * +").unwrap();
    p.apply_transform(Transform {
        origin: COMPONENT_ORIGIN,
        rotations: 0,
        mirrored: true,
    });
    match &p {
        Primitive::Text(t) => {
            assert_eq!(t.pos, Point::new(90, 100));
            assert_eq!(t.angle, 0);
            assert_ne!(t.style & STYLE_MIRRORED, 0);
        }
        other => panic!("expected text, got {other:?}"),
    }
}

#[test]
fn mirror_selected_toggles_text_mirrored_like_the_property() {
    let mut ed = Editor::new(builtin_libraries());
    ed.doc_mut().insert(sample_text(Point::new(10, 20), "AB"));
    ed.set_selected(vec![0]);
    match &ed.doc().primitives[0] {
        Primitive::Text(t) => assert_eq!(t.style & STYLE_MIRRORED, 0),
        _ => panic!("expected text"),
    }
    ed.mirror_selected();
    match &ed.doc().primitives[0] {
        Primitive::Text(t) => {
            assert_ne!(
                t.style & STYLE_MIRRORED,
                0,
                "Specchia must set the same mirrored style bit as the text property"
            );
        }
        _ => panic!("expected text"),
    }
    ed.mirror_selected();
    match &ed.doc().primitives[0] {
        Primitive::Text(t) => assert_eq!(t.style & STYLE_MIRRORED, 0),
        _ => panic!("expected text"),
    }
}

#[test]
fn pcb_pad_and_track() {
    let p = parse_primitive_line("PA 100 100 18 18 8 0 1").unwrap();
    match p {
        Primitive::PcbPad(PcbPad {
            hole,
            layer,
            access,
            ..
        }) => {
            assert_eq!(hole, 8);
            assert_eq!(layer.0, 1);
            assert_eq!(access, PadAccess::Both);
        }
        _ => panic!(),
    }
    assert_eq!(serialize_primitive(&p), "PA 100 100 18 18 8 0 1\r\n");
    let solder = parse_primitive_line("PA 10 20 18 12 8 1 0 1").unwrap();
    match &solder {
        Primitive::PcbPad(pad) => {
            assert_eq!(pad.layer.0, 0);
            assert_eq!(pad.access, PadAccess::Solder);
        }
        _ => panic!(),
    }
    assert_eq!(serialize_primitive(&solder), "PA 10 20 18 12 8 1 0 1\r\n");
    let component = parse_primitive_line("PA 10 20 18 12 8 0 2 2").unwrap();
    match &component {
        Primitive::PcbPad(pad) => assert_eq!(pad.access, PadAccess::Component),
        _ => panic!(),
    }
    assert_eq!(
        serialize_primitive(&component),
        "PA 10 20 18 12 8 0 2 2\r\n"
    );
    let t = parse_primitive_line("PL 0 0 50 0 10 1").unwrap();
    match t {
        Primitive::PcbTrack(PcbTrack { width, layer, .. }) => {
            assert_eq!(width, 10);
            assert_eq!(layer.0, 1);
        }
        _ => panic!(),
    }
}

#[test]
fn empty_document_ok() {
    let d = Document::default();
    let s = serialize_document(&d, None);
    assert!(s.starts_with("[FIDOCAD]"));
}

#[test]
fn reject_zero_length_line() {
    let mut ed = Editor::new(builtin_libraries());
    ed.set_tool(Tool::Line);
    ed.doc_mut().snap = 1;
    let p = Point::new(10, 10);
    ed.pointer_down(p, (0.0, 0.0), false, false);
    ed.pointer_move(p, (0.0, 0.0));
    ed.pointer_up(p);
    assert!(
        ed.doc_mut().primitives.is_empty(),
        "original FidoCAD ignores a second point that coincides with the first"
    );
}

#[test]
fn accept_nonzero_line() {
    let mut ed = Editor::new(builtin_libraries());
    ed.set_tool(Tool::Line);
    ed.doc_mut().snap = 1;
    ed.pointer_down(Point::new(10, 10), (0.0, 0.0), false, false);
    ed.pointer_move(Point::new(30, 10), (20.0, 0.0));
    ed.pointer_up(Point::new(30, 10));
    assert_eq!(ed.doc_mut().primitives.len(), 1);
}

fn click_click(ed: &mut Editor, a: Point, b: Point) {
    ed.pointer_down(a, (a.x as f32, a.y as f32), false, false);
    ed.pointer_up(a);
    ed.pointer_move(b, (b.x as f32, b.y as f32));
    ed.pointer_down(b, (b.x as f32, b.y as f32), false, false);
    ed.pointer_up(b);
}

#[test]
fn click_click_keeps_draft_after_first_click() {
    let mut ed = Editor::new(builtin_libraries());
    ed.set_tool(Tool::Line);
    ed.doc_mut().snap = 1;
    let p = Point::new(10, 10);
    ed.pointer_down(p, (0.0, 0.0), false, false);
    ed.pointer_up(p);
    assert!(ed.doc().primitives.is_empty());
    assert_eq!(ed.draft_tool(), Some(Tool::Line));
}

#[test]
fn click_click_escape_cancels_draft() {
    let mut ed = Editor::new(builtin_libraries());
    ed.set_tool(Tool::Rect);
    ed.doc_mut().snap = 1;
    let p = Point::new(4, 4);
    ed.pointer_down(p, (4.0, 4.0), false, false);
    ed.pointer_up(p);
    assert_eq!(ed.draft_tool(), Some(Tool::Rect));
    ed.cancel_draft();
    assert!(ed.draft_tool().is_none());
    assert!(ed.doc().primitives.is_empty());
}

#[test]
fn click_click_places_line() {
    let mut ed = Editor::new(builtin_libraries());
    ed.set_tool(Tool::Line);
    ed.doc_mut().snap = 1;
    let a = Point::new(10, 10);
    let b = Point::new(30, 10);
    click_click(&mut ed, a, b);
    assert!(ed.draft_tool().is_none());
    match &ed.doc().primitives[..] {
        [Primitive::Line(Line { a: pa, b: pb, .. })] => assert_eq!((*pa, *pb), (a, b)),
        other => panic!("expected one line, got {other:?}"),
    }
}

#[test]
fn click_click_places_rect() {
    let mut ed = Editor::new(builtin_libraries());
    ed.set_tool(Tool::Rect);
    ed.doc_mut().snap = 1;
    ed.set_filled(true);
    let a = Point::new(0, 10);
    let b = Point::new(10, 20);
    click_click(&mut ed, a, b);
    match &ed.doc().primitives[..] {
        [Primitive::Rect(Rect {
            a: pa,
            b: pb,
            filled,
            ..
        })] => {
            assert_eq!((*pa, *pb), (a, b));
            assert!(filled);
        }
        other => panic!("expected one rect, got {other:?}"),
    }
}

#[test]
fn click_click_places_pcb_board() {
    let mut ed = Editor::new(builtin_libraries());
    ed.set_tool(Tool::PcbBoard);
    ed.doc_mut().snap = 1;
    ed.set_filled(true);
    let a = Point::new(0, 10);
    let b = Point::new(10, 20);
    click_click(&mut ed, a, b);
    match &ed.doc().primitives[..] {
        [Primitive::PcbBoard(PcbBoard {
            a: pa,
            b: pb,
            filled,
            ..
        })] => {
            assert_eq!((*pa, *pb), (a, b));
            assert!(filled);
        }
        other => panic!("expected one board, got {other:?}"),
    }
}

#[test]
fn click_click_places_ellipse() {
    let mut ed = Editor::new(builtin_libraries());
    ed.set_tool(Tool::Ellipse);
    ed.doc_mut().snap = 1;
    let a = Point::new(20, 0);
    let b = Point::new(30, 10);
    click_click(&mut ed, a, b);
    match &ed.doc().primitives[..] {
        [Primitive::Ellipse(Ellipse { a: pa, b: pb, .. })] => assert_eq!((*pa, *pb), (a, b)),
        other => panic!("expected one ellipse, got {other:?}"),
    }
}

#[test]
fn click_click_places_pcb_track() {
    let mut ed = Editor::new(builtin_libraries());
    ed.set_tool(Tool::PcbTrack);
    ed.doc_mut().snap = 1;
    ed.set_track_width(6);
    let a = Point::new(0, 30);
    let b = Point::new(20, 30);
    click_click(&mut ed, a, b);
    match &ed.doc().primitives[..] {
        [Primitive::PcbTrack(PcbTrack {
            a: pa,
            b: pb,
            width,
            ..
        })] => {
            assert_eq!((*pa, *pb), (a, b));
            assert_eq!(*width, 6);
        }
        other => panic!("expected one pcb track, got {other:?}"),
    }
}

#[test]
fn marquee_rect_while_dragging() {
    let mut ed = Editor::new(builtin_libraries());
    ed.set_tool(Tool::Select);
    ed.pointer_down(Point::new(0, 0), (0.0, 0.0), false, false);
    ed.pointer_move(Point::new(40, 25), (40.0, 25.0));
    assert_eq!(ed.marquee_screen_rect(), Some((0.0, 0.0, 40.0, 25.0)));
    ed.pointer_up(Point::new(40, 25));
    assert!(ed.marquee_screen_rect().is_none());
}

fn marquee_editor() -> Editor {
    let mut ed = Editor::new(builtin_libraries());
    ed.set_tool(Tool::Select);
    ed.set_view(1.0, (0.0, 0.0));
    ed.set_snap_enable(false);
    ed.doc_mut().insert(Primitive::Connection(Connection {
        pos: Point::new(20, 20),
        layer: LayerId(0),
    }));
    ed.doc_mut().insert(Primitive::Connection(Connection {
        pos: Point::new(80, 20),
        layer: LayerId(0),
    }));
    ed
}

#[test]
fn marquee_selects_live_during_drag() {
    let mut ed = marquee_editor();
    ed.pointer_down(Point::new(0, 0), (0.0, 0.0), false, false);
    assert!(ed.selected().is_empty());
    ed.pointer_move(Point::new(30, 30), (30.0, 30.0));
    assert_eq!(ed.selected(), [0].as_slice());
    assert!(ed.marquee_screen_rect().is_some());
    ed.pointer_up(Point::new(30, 30));
    assert_eq!(ed.selected(), [0].as_slice());
    assert!(ed.marquee_screen_rect().is_none());
}

#[test]
fn marquee_shrink_deselects() {
    let mut ed = marquee_editor();
    ed.pointer_down(Point::new(0, 0), (0.0, 0.0), false, false);
    ed.pointer_move(Point::new(100, 40), (100.0, 40.0));
    assert_eq!(ed.selected(), [0, 1].as_slice());
    ed.pointer_move(Point::new(30, 30), (30.0, 30.0));
    assert_eq!(ed.selected(), [0].as_slice());
}

#[test]
fn marquee_shift_keeps_prior_selection() {
    let mut ed = marquee_editor();
    ed.set_selected(vec![0]);
    ed.pointer_down(Point::new(0, 0), (0.0, 0.0), true, false);
    ed.pointer_move(Point::new(100, 40), (100.0, 40.0));
    assert_eq!(ed.selected(), [0, 1].as_slice());
    ed.pointer_move(Point::new(0, 0), (0.0, 0.0));
    assert_eq!(ed.selected(), [0].as_slice());
}

#[test]
fn right_click_cancels_marquee_and_restores_kept() {
    let mut ed = marquee_editor();
    ed.set_selected(vec![0]);
    ed.pointer_down(Point::new(0, 0), (0.0, 0.0), true, false);
    ed.pointer_move(Point::new(100, 40), (100.0, 40.0));
    assert_eq!(ed.selected(), [0, 1].as_slice());
    assert!(ed.right_click(Point::new(50, 20)));
    assert_eq!(ed.selected(), [0].as_slice());
    assert!(ed.marquee_screen_rect().is_none());
}

#[test]
fn begin_marquee_starts_on_occupied_point() {
    let mut ed = marquee_editor();
    ed.pointer_down(Point::new(20, 20), (20.0, 20.0), false, false);
    assert!(ed.marquee_screen_rect().is_none());
    assert_eq!(ed.selected(), [0].as_slice());
    ed.pointer_up(Point::new(20, 20));

    ed.set_selected(Vec::new());
    ed.begin_marquee((20.0, 20.0), false);
    assert_eq!(ed.marquee_screen_rect(), Some((20.0, 20.0, 20.0, 20.0)));
}

#[test]
fn right_click_rotates_pending_component() {
    let mut ed = Editor::new(builtin_libraries());
    ed.set_tool(Tool::Component);
    ed.set_pending_component(Some("080".into()));
    ed.set_pending_follow(true);
    assert!(ed.right_click(Point::new(20, 20)));
    assert_eq!(ed.pending_rotations(), 1);
    assert!(ed.right_click(Point::new(20, 20)));
    assert_eq!(ed.pending_rotations(), 2);
}

#[test]
fn right_click_on_selected_component_does_not_rotate() {
    let mut ed = Editor::new(builtin_libraries());
    ed.set_tool(Tool::Component);
    ed.set_pending_component(Some("080".into()));
    assert!(!ed.right_click(Point::new(20, 20)));
    assert_eq!(ed.pending_rotations(), 0);
}

#[test]
fn click_places_pending_component_without_follow() {
    let mut ed = Editor::new(builtin_libraries());
    ed.set_tool(Tool::Component);
    ed.set_pending_component(Some("080".into()));
    ed.pointer_down(Point::new(20, 20), (20.0, 20.0), false, false);
    assert_eq!(ed.doc().primitives.len(), 1);
    assert_eq!(ed.tool(), Tool::Component);
    assert_eq!(ed.pending_component(), Some("080"));
    assert!(ed.selected().is_empty());
    match &ed.doc().primitives[0] {
        Primitive::Component(c) => {
            assert!(c.use_component_layers);
        }
        _ => panic!("expected component instance"),
    }
}

#[test]
fn drop_places_component_and_returns_to_select() {
    let mut ed = Editor::new(builtin_libraries());
    ed.set_tool(Tool::Component);
    ed.set_pending_component(Some("080".into()));
    ed.place_dropped_component(Point::new(20, 20));
    assert_eq!(ed.doc().primitives.len(), 1);
    assert_eq!(ed.tool(), Tool::Select);
    assert!(ed.pending_component().is_none());
    assert_eq!(ed.selected(), &[0]);
    match &ed.doc().primitives[0] {
        Primitive::Component(c) => {
            assert!(c.use_component_layers);
        }
        _ => panic!("expected component instance"),
    }
}

#[test]
fn right_click_rotates_while_moving_selection() {
    let mut ed = Editor::new(builtin_libraries());
    ed.set_tool(Tool::Select);
    ed.doc_mut().snap = 1;
    ed.doc_mut().insert(Primitive::Line(Line {
        a: Point::new(0, 0),
        b: Point::new(10, 0),
        layer: LayerId(0),
    }));
    ed.selected_mut().push(0);
    ed.pointer_down(Point::new(5, 0), (5.0, 0.0), false, false);
    ed.pointer_move(Point::new(8, 0), (8.0, 0.0));
    assert!(ed.right_click(Point::new(8, 0)));
    match &ed.doc_mut().primitives[0] {
        Primitive::Line(Line { a, b, .. }) => {
            assert_ne!((*a, *b), (Point::new(3, 0), Point::new(13, 0)));
        }
        _ => panic!("expected line"),
    }
}

#[test]
fn invert_selection_toggles_indices() {
    let mut ed = Editor::new(builtin_libraries());
    ed.doc_mut().insert(Primitive::Connection(Connection {
        pos: Point::new(0, 0),
        layer: LayerId(0),
    }));
    ed.doc_mut().insert(Primitive::Connection(Connection {
        pos: Point::new(10, 0),
        layer: LayerId(0),
    }));
    ed.set_selected(vec![0]);
    ed.invert_selection();
    assert_eq!(ed.selected(), [1].as_slice());
}

#[test]
fn hidden_layer_is_not_selectable() {
    let mut ed = Editor::new(builtin_libraries());
    ed.set_snap_enable(false);
    ed.set_tool(Tool::Select);
    ed.set_view(1.0, (0.0, 0.0));
    ed.doc_mut().insert(Primitive::Connection(Connection {
        pos: Point::new(20, 20),
        layer: LayerId(0),
    }));
    ed.doc_mut().insert(Primitive::Connection(Connection {
        pos: Point::new(80, 20),
        layer: LayerId(1),
    }));
    ed.set_layer_show(0, false);

    ed.select_all();
    assert_eq!(ed.selected(), [1].as_slice());
    ed.set_selected(vec![1]);
    ed.invert_selection();
    assert!(ed.selected().is_empty());

    ed.set_selected(vec![0, 1]);
    ed.set_layer_show(1, false);
    assert!(ed.selected().is_empty());
    ed.set_layer_show(1, true);

    ed.begin_marquee((-5.0, -5.0), false);
    ed.pointer_move(Point::new(100, 40), (100.0, 40.0));
    ed.pointer_up(Point::new(100, 40));
    assert_eq!(ed.selected(), [1].as_slice());

    ed.pointer_down(Point::new(20, 20), (20.0, 20.0), false, false);
    assert!(ed.selected().is_empty());
}

fn sample_text(pos: Point, text: &str) -> Primitive {
    Primitive::Text(Text {
        pos,
        sy: 4,
        sx: 3,
        angle: 0,
        style: 0,
        layer: LayerId(0),
        font: DEFAULT_FONT.into(),
        text: text.into(),
        simple: false,
    })
}

#[test]
fn text_hit_matches_glyph_box() {
    let mut ed = Editor::new(builtin_libraries());
    ed.doc_mut().snap = 1;
    ed.doc_mut().insert(sample_text(Point::new(10, 20), "AB"));
    // "AB" is 2×3 LU wide and 4 LU tall, origin top-left at (10, 20).
    assert!(ed.begin_text_edit_at(Point::new(11, 21)).is_some());
    ed.cancel_text_edit();
    assert!(ed.begin_text_edit_at(Point::new(13, 14)).is_none());
    assert!(ed.begin_text_edit_at(Point::new(22, 22)).is_none());
}

#[test]
fn text_edit_commit_replaces_content() {
    let mut ed = Editor::new(builtin_libraries());
    ed.doc_mut().snap = 1;
    ed.doc_mut().insert(sample_text(Point::new(0, 0), "IN"));
    let session = ed.begin_text_edit_at(Point::new(1, 1)).expect("hit text");
    assert_eq!(session.text, "IN");
    assert_eq!(ed.editing_text(), Some(0));
    ed.commit_text_edit("OUT".into());
    assert!(ed.editing_text().is_none());
    assert!(ed.can_undo());
    match &ed.doc_mut().primitives[0] {
        Primitive::Text(Text { text, .. }) => assert_eq!(text, "OUT"),
        _ => panic!("expected text"),
    }
}

#[test]
fn dblclick_finishes_poly_instead_of_text_edit() {
    let mut ed = Editor::new(builtin_libraries());
    ed.set_tool(Tool::Poly);
    ed.doc_mut().snap = 1;
    ed.pointer_down(Point::new(0, 0), (0.0, 0.0), false, false);
    ed.pointer_up(Point::new(0, 0));
    ed.pointer_down(Point::new(10, 0), (10.0, 0.0), false, false);
    ed.pointer_up(Point::new(10, 0));
    assert!(ed.begin_text_edit_at(Point::new(5, 0)).is_none());
    assert!(ed
        .doc()
        .primitives
        .iter()
        .any(|p| matches!(p, Primitive::Poly(Poly { .. }))));
}

#[test]
fn dblclick_opens_properties_on_non_text() {
    let mut ed = Editor::new(builtin_libraries());
    ed.doc_mut().snap = 1;
    ed.doc_mut().insert(Primitive::Line(Line {
        a: Point::new(0, 0),
        b: Point::new(10, 0),
        layer: LayerId(0),
    }));
    assert_eq!(
        ed.handle_dblclick(Point::new(5, 0)),
        DblClickAction::OpenProperties
    );
    assert_eq!(ed.selected(), &[0]);
}

#[test]
fn dblclick_empty_space_does_not_open_properties() {
    let mut ed = Editor::new(builtin_libraries());
    ed.doc_mut().snap = 1;
    ed.doc_mut().insert(Primitive::Line(Line {
        a: Point::new(0, 0),
        b: Point::new(10, 0),
        layer: LayerId(0),
    }));
    *ed.selected_mut() = vec![0];
    assert_eq!(ed.handle_dblclick(Point::new(80, 80)), DblClickAction::None);
}

#[test]
fn dblclick_keeps_multi_selection_for_properties() {
    let mut ed = Editor::new(builtin_libraries());
    ed.doc_mut().snap = 1;
    ed.doc_mut().insert(Primitive::Line(Line {
        a: Point::new(0, 0),
        b: Point::new(10, 0),
        layer: LayerId(0),
    }));
    ed.doc_mut().insert(Primitive::Line(Line {
        a: Point::new(0, 5),
        b: Point::new(10, 5),
        layer: LayerId(0),
    }));
    *ed.selected_mut() = vec![0, 1];
    assert_eq!(
        ed.handle_dblclick(Point::new(5, 0)),
        DblClickAction::OpenProperties
    );
    assert_eq!(ed.selected(), &[0, 1]);
}

#[test]
fn snap_xy_independent_and_disable() {
    let mut ed = Editor::new(builtin_libraries());
    ed.doc_mut().snap = 10;
    ed.doc_mut().snap_y = 5;
    assert_eq!(ed.snap_pt(Point::new(14, 8)), Point::new(10, 10));
    ed.set_snap_enable(false);
    assert_eq!(ed.snap_pt(Point::new(14, 8)), Point::new(14, 8));
}

#[test]
fn file_without_ld_uses_four_fidocad_layers() {
    let doc = parse_document("[FIDOCAD]\nLI 0 0 10 10\nLI 0 0 10 10 1\n").unwrap();
    assert_eq!(doc.layers.len(), 4);
    assert_eq!(doc.layers.get(0).unwrap().name, "Schematic");
    assert_eq!(doc.layers.get(1).unwrap().name, "PCB copper side");
    assert_eq!(doc.layers.get(1).unwrap().color, [0, 0, 192, 255]);
}

#[test]
fn file_without_ld_pads_generic_layers() {
    let doc = parse_document("[FIDOCAD]\nLI 0 0 10 10 6\n").unwrap();
    assert_eq!(doc.layers.len(), 7);
    assert_eq!(doc.layers.get(4).unwrap().name, "Layer 5");
    assert_eq!(doc.layers.get(4).unwrap().color, [192, 0, 0, 255]);
    assert_eq!(doc.layers.get(6).unwrap().name, "Layer 7");
    assert_eq!(doc.layers.get(6).unwrap().color, [192, 128, 0, 255]);
    match &doc.primitives[0] {
        Primitive::Line(Line { layer, .. }) => assert_eq!(layer.0, 6),
        _ => panic!(),
    }
}

#[test]
fn file_without_ld_pads_layers_from_component_def() {
    let src = "\
[FIDOCAD]
MC 10 20 0 0 project.C01
[FIDOLIB project]
[C01 Box]
LI 0 0 10 10 6
";
    let mut ed = Editor::new(builtin_libraries());
    ed.load_text(src).unwrap();
    assert_eq!(ed.doc().layers.len(), 7);
    assert_eq!(ed.doc().layers.get(4).unwrap().name, "Layer 5");
    assert_eq!(ed.doc().layers.get(4).unwrap().color, [192, 0, 0, 255]);
    assert_eq!(ed.doc().layers.get(6).unwrap().name, "Layer 7");
    assert_eq!(ed.doc().layers.get(6).unwrap().color, [192, 128, 0, 255]);
}

#[test]
fn ld_lines_replace_defaults() {
    let src = "[FIDOCAD]\nLD 10 20 30 0 Bottom copper\nLD 255 0 0 1 Top\nLI 0 0 10 10 1\n";
    let doc = parse_document(src).unwrap();
    assert_eq!(doc.layers.len(), 2);
    assert_eq!(doc.layers.get(0).unwrap().name, "Bottom copper");
    assert_eq!(doc.layers.get(0).unwrap().color, [10, 20, 30, 255]);
    assert!(!doc.layers.get(0).unwrap().show);
    assert_eq!(doc.layers.get(1).unwrap().name, "Top");
    assert!(doc.layers.get(1).unwrap().show);
    match &doc.primitives[0] {
        Primitive::Line(Line { layer, .. }) => assert_eq!(layer.0, 1),
        _ => panic!(),
    }
}

#[test]
fn ld_out_of_range_primitive_clamps_to_zero() {
    let src = "[FIDOCAD]\nLD 0 0 0 1 Only\nLI 0 0 10 10 3\n";
    let doc = parse_document(src).unwrap();
    assert_eq!(doc.layers.len(), 1);
    match &doc.primitives[0] {
        Primitive::Line(Line { layer, .. }) => assert_eq!(layer.0, 0),
        _ => panic!(),
    }
}

#[test]
fn serialize_writes_ld_and_roundtrips() {
    let src = "[FIDOCAD Title]\nLD 1 2 3 0 Hidden sheet\nLD 0 80 200 1 Rame\nLI 1 2 3 4 1\n";
    let doc = parse_document(src).unwrap();
    let out = serialize_document(&doc, None);
    assert!(out.starts_with(
        "[FIDOCAD Title]\r\nLD 1 2 3 0 Hidden sheet\r\nLD 0 80 200 1 Rame\r\nPD LI 25\r\n"
    ));
    assert!(out.contains("PS 5 5 5 5 1 1 1\r\n"));
    let doc2 = parse_document(&out).unwrap();
    assert_eq!(doc.layers.len(), doc2.layers.len());
    assert_eq!(
        doc.layers.get(0).unwrap().name,
        doc2.layers.get(0).unwrap().name
    );
    assert_eq!(
        doc.layers.get(0).unwrap().show,
        doc2.layers.get(0).unwrap().show
    );
    assert_eq!(doc.primitives.len(), doc2.primitives.len());
}

#[test]
fn ld_optional_alpha_roundtrips() {
    let src = "[FIDOCAD]\nLD 10 20 30 1 128 Overlay\nLI 0 0 10 10\n";
    let doc = parse_document(src).unwrap();
    assert_eq!(doc.layers.get(0).unwrap().color, [10, 20, 30, 128]);
    let out = serialize_document(&doc, None);
    assert!(out.contains("LD 10 20 30 1 128 Overlay"));
    let doc2 = parse_document(&out).unwrap();
    assert_eq!(doc2.layers.get(0).unwrap().color, [10, 20, 30, 128]);
}

#[test]
fn new_document_has_four_fallback_layers() {
    let d = Document::default();
    assert_eq!(d.layers.len(), 4);
    let s = serialize_document(&d, None);
    assert!(s.contains("LD 0 0 0 1 Schematic"));
    assert!(s.contains("LD 0 0 192 1 PCB copper side"));
    assert!(s.contains("PS 5 5 5 5 1 1 1\r\n"));
    assert!(s.contains("PD LI 25\r\n"));
}

#[test]
fn ps_line_roundtrips() {
    let src = "[FIDOCAD]\nLD 0 0 0 1 Schema\nPS 10 8 4 2 0 0 0 50 1\nLI 0 0 10 10\n";
    let doc = parse_document(src).unwrap();
    assert_eq!(doc.grid, 10);
    assert_eq!(doc.grid_y, 8);
    assert_eq!(doc.snap, 4);
    assert_eq!(doc.snap_y, 2);
    assert!(!doc.show_grid);
    assert!(!doc.snap_enable);
    assert!(!doc.hide_component_origin);
    assert_eq!(doc.defaults.line_stroke_hundredths, 50);
    assert!(doc.defaults.rect.filled);
    assert_eq!(doc.defaults.bezier_stroke_hundredths, 50);
    assert!(doc.defaults.ellipse.filled);
    let out = serialize_document(&doc, None);
    assert!(out.contains("PS 10 8 4 2 0 0 0\r\n"));
    assert!(out.contains("PD LI 50\r\n"));
    assert!(out.contains("PD RV 50 1\r\n"));
    let doc2 = parse_document(&out).unwrap();
    assert_eq!(doc.project_settings(), doc2.project_settings());
    assert_eq!(doc.defaults, doc2.defaults);
}

#[test]
fn cn_lines_roundtrip_and_dedup() {
    let src = "[FIDOCAD]\nLD 0 0 0 1 Schema\nCN 045\nCN project.MYGND\nCN 045\nPS 5 5 5 5 1 1 1 25 0\nLI 0 0 10 10\n";
    let doc = parse_document(src).unwrap();
    assert_eq!(
        doc.common_node_groups,
        vec![vec!["045".to_string()], vec!["project.MYGND".to_string()]]
    );
    let out = serialize_document(&doc, None);
    assert!(out.contains("CN 045\r\n"), "{out}");
    assert!(out.contains("CN project.MYGND\r\n"), "{out}");
    let cn_at = out.find("CN ").expect("{out}");
    let ps_at = out.find("PS ").expect("{out}");
    assert!(cn_at < ps_at, "{out}");
    let doc2 = parse_document(&out).unwrap();
    assert_eq!(doc.common_node_groups, doc2.common_node_groups);
}

#[test]
fn cn_grouped_names_roundtrip() {
    let src = "[FIDOCAD]\nLD 0 0 0 1 Schema\nCN project.Rif70 | project.Rif601\nPS 5 5 5 5 1 1 1 25 0\nLI 0 0 10 10\n";
    let doc = parse_document(src).unwrap();
    assert_eq!(
        doc.common_node_groups,
        vec![vec![
            "project.Rif70".to_string(),
            "project.Rif601".to_string()
        ]]
    );
    let out = serialize_document(&doc, None);
    assert!(
        out.contains("CN project.Rif70 | project.Rif601\r\n"),
        "{out}"
    );
    let doc2 = parse_document(&out).unwrap();
    assert_eq!(doc.common_node_groups, doc2.common_node_groups);
}

#[test]
fn empty_common_nodes_omit_cn_lines() {
    let src = "[FIDOCAD]\nLD 0 0 0 1 Schema\nPS 5 5 5 5 1 1 1 25 0\nLI 0 0 10 10\n";
    let doc = parse_document(src).unwrap();
    assert!(doc.common_node_groups.is_empty());
    let out = serialize_document(&doc, None);
    assert!(!out.contains("CN "), "{out}");
}

#[test]
fn toggle_common_nodes_adds_and_removes_with_undo() {
    let mut ed = Editor::new(builtin_libraries());
    ed.doc_mut().insert(Primitive::Component(ComponentRef {
        pos: Point::new(10, 10),
        rotations: 0,
        mirrored: false,
        name: "045".into(),
        standard: true,
        layer: LayerId(0),
        use_component_layers: true,
        instance_name: String::new(),
    }));
    *ed.selected_mut() = vec![0];
    assert!(ed.can_common_node());
    assert!(!ed.common_node_on());
    assert!(ed.toggle_common_nodes_for_selection());
    assert_eq!(ed.doc().common_node_groups, vec![vec!["045".to_string()]]);
    assert!(ed.common_node_on());
    let out = serialize_document(ed.doc(), None);
    assert!(out.contains("CN 045\r\n"), "{out}");
    assert!(ed.toggle_common_nodes_for_selection());
    assert!(ed.doc().common_node_groups.is_empty());
    assert!(!ed.common_node_on());
    ed.undo();
    assert_eq!(ed.doc().common_node_groups, vec![vec!["045".to_string()]]);
    ed.undo();
    assert!(ed.doc().common_node_groups.is_empty());
}

fn insert_named_mc(ed: &mut Editor, name: &str, standard: bool) -> usize {
    ed.doc_mut().insert(Primitive::Component(ComponentRef {
        pos: Point::new(10, 10),
        rotations: 0,
        mirrored: false,
        name: name.into(),
        standard,
        layer: LayerId(0),
        use_component_layers: true,
        instance_name: String::new(),
    }))
}

#[test]
fn toggle_common_nodes_unites_different_keys() {
    let mut ed = Editor::new(builtin_libraries());
    let a = insert_named_mc(&mut ed, "project.Rif70", false);
    let b = insert_named_mc(&mut ed, "project.Rif601", false);
    *ed.selected_mut() = vec![a, b];
    assert!(!ed.common_node_on());
    assert!(ed.toggle_common_nodes_for_selection());
    assert_eq!(
        ed.doc().common_node_groups,
        vec![vec![
            "project.Rif70".to_string(),
            "project.Rif601".to_string()
        ]]
    );
    assert!(ed.common_node_on());
    let out = serialize_document(ed.doc(), None);
    assert!(
        out.contains("CN project.Rif70 | project.Rif601\r\n"),
        "{out}"
    );
    assert!(ed.toggle_common_nodes_for_selection());
    assert!(ed.doc().common_node_groups.is_empty());
    assert!(!ed.common_node_on());
}

#[test]
fn toggle_common_nodes_merges_into_existing_group() {
    let mut ed = Editor::new(builtin_libraries());
    let a = insert_named_mc(&mut ed, "project.Rif70", false);
    let b = insert_named_mc(&mut ed, "project.Rif601", false);
    *ed.selected_mut() = vec![a];
    assert!(ed.toggle_common_nodes_for_selection());
    *ed.selected_mut() = vec![a, b];
    assert!(!ed.common_node_on());
    assert!(ed.toggle_common_nodes_for_selection());
    assert_eq!(
        ed.doc().common_node_groups,
        vec![vec![
            "project.Rif70".to_string(),
            "project.Rif601".to_string()
        ]]
    );
    assert!(ed.common_node_on());
}

#[test]
fn common_node_menu_names_use_short_id() {
    let mut ed = Editor::new(builtin_libraries());
    let a = insert_named_mc(&mut ed, "project.Rif70", false);
    let b = insert_named_mc(&mut ed, "project.Rif601", false);
    *ed.selected_mut() = vec![a];
    assert_eq!(ed.selected_common_node_names(), vec!["Rif70".to_string()]);
    assert_eq!(ed.selected_component_count(), 1);
    *ed.selected_mut() = vec![a, b];
    assert_eq!(
        ed.selected_common_node_names(),
        vec!["Rif70".to_string(), "Rif601".to_string()]
    );
    assert_eq!(ed.selected_component_count(), 2);
}

#[test]
fn pd_lines_roundtrip_per_tool() {
    let src = "[FIDOCAD]\nLD 0 0 0 1 Schema\nPD LI 40\nPD BE 80\nPD RV 10 1\nPD EV 20 0\nPD PV 30 1\nPD TY 6 5 3 Custom++Font\nPD PL 7\nPD PA 12 14 4 1\nPS 5 5 5 5 1 1 1\nLI 0 0 10 10\n";
    let doc = parse_document(src).unwrap();
    assert_eq!(doc.defaults.line_stroke_hundredths, 40);
    assert_eq!(doc.defaults.bezier_stroke_hundredths, 80);
    assert_eq!(doc.defaults.rect.stroke_hundredths, 10);
    assert!(doc.defaults.rect.filled);
    assert_eq!(doc.defaults.ellipse.stroke_hundredths, 20);
    assert!(!doc.defaults.ellipse.filled);
    assert_eq!(doc.defaults.poly.stroke_hundredths, 30);
    assert!(doc.defaults.poly.filled);
    assert_eq!(doc.defaults.text.sy, 6);
    assert_eq!(doc.defaults.text.sx, 5);
    assert_eq!(doc.defaults.text.style, 3);
    assert_eq!(doc.defaults.text.font, "Custom Font");
    assert_eq!(doc.defaults.track_width, 7);
    assert_eq!(doc.defaults.pad.dx, 12);
    assert_eq!(doc.defaults.pad.dy, 14);
    assert_eq!(doc.defaults.pad.hole, 4);
    assert_eq!(doc.defaults.pad.style, PadStyle::Rectangular);
    let out = serialize_document(&doc, None);
    assert!(out.contains("PD LI 40\r\n"));
    assert!(out.contains("PD BE 80\r\n"));
    assert!(out.contains("PD RV 10 1\r\n"));
    assert!(out.contains("PD EV 20 0\r\n"));
    assert!(out.contains("PD PV 30 1\r\n"));
    assert!(out.contains("PD TY 6 5 3 Custom++Font\r\n"));
    assert!(out.contains("PD PL 7\r\n"));
    assert!(out.contains("PD PA 12 14 4 1\r\n"));
    assert!(out.contains("PS 5 5 5 5 1 1 1\r\n"));
    assert!(!out.contains("PS 5 5 5 5 1 1 1 25"));
    let doc2 = parse_document(&out).unwrap();
    assert_eq!(doc.defaults, doc2.defaults);
    assert!(out.contains("PD BV 25 0\r\n"));
}

#[test]
fn pcb_board_fcd_roundtrip() {
    let outline = parse_primitive_line("BV 2 3 20 30").unwrap();
    assert!(matches!(
        outline,
        Primitive::PcbBoard(PcbBoard {
            filled: false,
            layer: LayerId(0),
            ..
        })
    ));
    assert_eq!(serialize_primitive(&outline), "BV 2 3 20 30\r\n");
    let filled = parse_primitive_line("BP 2 3 20 30 4").unwrap();
    assert!(matches!(
        filled,
        Primitive::PcbBoard(PcbBoard {
            filled: true,
            layer: LayerId(4),
            ..
        })
    ));
    assert_eq!(serialize_primitive(&filled), "BP 2 3 20 30 4\r\n");
    let src = "[FIDOCAD]\nPD BV 12 1\nBP 0 0 10 8 2\n";
    let doc = parse_document(src).unwrap();
    assert_eq!(doc.defaults.board.stroke_hundredths, 12);
    assert!(doc.defaults.board.filled);
    assert!(matches!(
        &doc.primitives[0],
        Primitive::PcbBoard(PcbBoard {
            filled: true,
            layer: LayerId(2),
            ..
        })
    ));
    let out = serialize_document(&doc, None);
    assert!(out.contains("PD BV 12 1\r\n"));
    assert!(out.contains("BP 0 0 10 8 2\r\n"));
    let doc2 = parse_document(&out).unwrap();
    assert_eq!(doc.defaults, doc2.defaults);
    assert_eq!(doc.primitives, doc2.primitives);
}

#[test]
fn pd_overrides_legacy_ps_stroke_and_fill() {
    let src = "[FIDOCAD]\nPD LI 90\nPD RV 15 0\nPS 5 5 5 5 1 1 1 25 1\nLI 0 0 1 1\n";
    let doc = parse_document(src).unwrap();
    assert_eq!(doc.defaults.line_stroke_hundredths, 90);
    assert_eq!(doc.defaults.rect.stroke_hundredths, 15);
    assert!(!doc.defaults.rect.filled);
    assert_eq!(doc.defaults.bezier_stroke_hundredths, 25);
    assert!(!doc.defaults.ellipse.filled);
}

#[test]
fn missing_ps_keeps_defaults() {
    let doc = parse_document("[FIDOCAD]\nLI 0 0 10 10\n").unwrap();
    assert_eq!(
        doc.project_settings(),
        fidorust_core::ProjectSettings::default()
    );
}

#[test]
fn ps_trailing_fields_optional_and_last_wins() {
    let src = "[FIDOCAD]\nPS 10 10 5 5 1 1 1 25 0\nPS 8 8\nLI 0 0 1 1\n";
    let doc = parse_document(src).unwrap();
    assert_eq!(doc.grid, 8);
    assert_eq!(doc.grid_y, 8);
    assert_eq!(doc.snap, 5);
    assert!(doc.show_grid);
    assert_eq!(doc.defaults.line_stroke_hundredths, 25);
    assert!(!doc.defaults.rect.filled);
}

#[test]
fn delete_layer_remaps_and_can_move_objects() {
    let mut ed = Editor::new(builtin_libraries());
    ed.doc_mut().insert(Primitive::Line(Line {
        a: Point::new(0, 0),
        b: Point::new(10, 0),
        layer: LayerId(1),
    }));
    ed.doc_mut().insert(Primitive::Line(Line {
        a: Point::new(0, 5),
        b: Point::new(10, 5),
        layer: LayerId(2),
    }));
    assert!(ed.delete_layer(1, Some(0)));
    assert_eq!(ed.doc_mut().layers.len(), 3);
    match &ed.doc_mut().primitives[0] {
        Primitive::Line(Line { layer, .. }) => assert_eq!(layer.0, 0),
        _ => panic!(),
    }
    match &ed.doc_mut().primitives[1] {
        Primitive::Line(Line { layer, .. }) => assert_eq!(layer.0, 1),
        _ => panic!(),
    }
}

#[test]
fn delete_layer_drops_objects() {
    let mut ed = Editor::new(builtin_libraries());
    ed.doc_mut().insert(Primitive::Line(Line {
        a: Point::new(0, 0),
        b: Point::new(10, 0),
        layer: LayerId(1),
    }));
    ed.doc_mut().insert(Primitive::Line(Line {
        a: Point::new(0, 5),
        b: Point::new(10, 5),
        layer: LayerId(0),
    }));
    assert!(ed.delete_layer(1, None));
    assert_eq!(ed.doc_mut().primitives.len(), 1);
    match &ed.doc_mut().primitives[0] {
        Primitive::Line(Line { layer, .. }) => assert_eq!(layer.0, 0),
        _ => panic!(),
    }
}

#[test]
fn reorder_layer_remaps_primitive_ids() {
    let mut ed = Editor::new(builtin_libraries());
    ed.doc_mut().insert(Primitive::Line(Line {
        a: Point::new(0, 0),
        b: Point::new(10, 0),
        layer: LayerId(0),
    }));
    ed.doc_mut().insert(Primitive::Line(Line {
        a: Point::new(0, 5),
        b: Point::new(10, 5),
        layer: LayerId(2),
    }));
    let name0 = ed.doc_mut().layers.get(0).unwrap().name.clone();
    let name2 = ed.doc_mut().layers.get(2).unwrap().name.clone();
    assert!(ed.reorder_layer(2, 0));
    assert_eq!(ed.doc_mut().layers.get(0).unwrap().name, name2);
    assert_eq!(ed.doc_mut().layers.get(1).unwrap().name, name0);
    match &ed.doc_mut().primitives[0] {
        Primitive::Line(Line { layer, .. }) => assert_eq!(layer.0, 1),
        _ => panic!(),
    }
    match &ed.doc_mut().primitives[1] {
        Primitive::Line(Line { layer, .. }) => assert_eq!(layer.0, 0),
        _ => panic!(),
    }
}

#[test]
fn cannot_delete_last_layer() {
    let mut ed = Editor::new(builtin_libraries());
    while ed.doc_mut().layers.len() > 1 {
        assert!(ed.delete_layer(0, None));
    }
    assert!(!ed.delete_layer(0, None));
    assert_eq!(ed.doc_mut().layers.len(), 1);
}

#[test]
fn layer_color_drag_is_one_undo() {
    let mut ed = Editor::new(builtin_libraries());
    let original = ed.doc().layers.get(0).unwrap().color;
    assert!(ed.set_layer_color(0, [1, 2, 3, 128]));
    assert!(ed.set_layer_color(0, [4, 5, 6, 64]));
    assert_eq!(ed.doc().layers.get(0).unwrap().color, [4, 5, 6, 64]);
    ed.undo();
    assert_eq!(ed.doc().layers.get(0).unwrap().color, original);
    assert!(!ed.can_undo());
}

#[test]
fn empty_selection_move_is_undoable() {
    let mut ed = Editor::new(builtin_libraries());
    ed.doc_mut().snap = 1;
    ed.doc_mut().insert(Primitive::Line(Line {
        a: Point::new(0, 0),
        b: Point::new(10, 0),
        layer: LayerId(0),
    }));
    ed.set_tool(Tool::Select);
    ed.pointer_down(Point::new(5, 0), (20.0, 0.0), false, false);
    ed.pointer_move(Point::new(15, 0), (60.0, 0.0));
    ed.pointer_up(Point::new(15, 0));
    assert!(ed.can_undo());
    match &ed.doc().primitives[0] {
        Primitive::Line(Line { a, b, .. }) => {
            assert_eq!((*a, *b), (Point::new(10, 0), Point::new(20, 0)));
        }
        _ => panic!("expected line"),
    }
    ed.undo();
    match &ed.doc().primitives[0] {
        Primitive::Line(Line { a, b, .. }) => {
            assert_eq!((*a, *b), (Point::new(0, 0), Point::new(10, 0)));
        }
        _ => panic!("expected line"),
    }
    assert!(!ed.can_undo());
    assert!(ed.can_redo());
}

#[test]
fn select_click_without_move_is_not_undoable() {
    let mut ed = Editor::new(builtin_libraries());
    ed.doc_mut().snap = 1;
    ed.doc_mut().insert(Primitive::Line(Line {
        a: Point::new(0, 0),
        b: Point::new(10, 0),
        layer: LayerId(0),
    }));
    ed.set_tool(Tool::Select);
    ed.selected_mut().push(0);
    ed.pointer_down(Point::new(5, 0), (20.0, 0.0), false, false);
    ed.pointer_up(Point::new(5, 0));
    assert!(!ed.can_undo());
}

#[test]
fn apply_props_and_grid_are_undoable() {
    let mut ed = Editor::new(builtin_libraries());
    ed.doc_mut().insert(Primitive::Rect(Rect {
        a: Point::new(0, 0),
        b: Point::new(10, 10),
        filled: false,
        layer: LayerId(0),
    }));
    ed.selected_mut().push(0);
    let applied = ed
        .apply_selection_props_patch(&PropPatch {
            filled: Some(true),
            ..Default::default()
        })
        .unwrap();
    assert!(applied);
    assert!(ed.can_undo());
    match &ed.doc().primitives[0] {
        Primitive::Rect(Rect { filled, .. }) => assert!(filled),
        _ => panic!("expected rect"),
    }
    ed.undo();
    match &ed.doc().primitives[0] {
        Primitive::Rect(Rect { filled, .. }) => assert!(!filled),
        _ => panic!("expected rect"),
    }

    ed.set_grid(10, 8);
    assert!(ed.can_undo());
    assert_eq!(ed.doc().grid, 10);
    assert_eq!(ed.doc().grid_y, 8);
    ed.set_grid(10, 8);
    ed.undo();
    assert_eq!(ed.doc().grid, 5);
    assert_eq!(ed.doc().grid_y, 5);
    assert!(!ed.can_undo());

    ed.set_pcb_mode(true);
    assert!(ed.can_undo());
    assert!(ed.doc().pcb_mode);
    ed.set_pcb_mode(true);
    ed.undo();
    assert!(!ed.doc().pcb_mode);

    let custom = fidorust_core::ProjectSettings {
        grid: 12,
        stroke_hundredths: 80,
        default_filled: true,
        show_grid: false,
        ..Default::default()
    };
    ed.apply_project_settings(custom);
    assert!(ed.can_undo());
    assert_eq!(ed.doc().grid, 12);
    assert_eq!(ed.doc().defaults.line_stroke_hundredths, 80);
    assert!(ed.doc().defaults.rect.filled);
    assert!(!ed.doc().show_grid);
    ed.apply_project_settings(custom);
    ed.undo();
    assert_eq!(
        ed.doc().project_settings(),
        fidorust_core::ProjectSettings::default()
    );
}

#[test]
fn load_text_clears_history() {
    let mut ed = Editor::new(builtin_libraries());
    ed.doc_mut().insert(Primitive::Line(Line {
        a: Point::new(0, 0),
        b: Point::new(10, 0),
        layer: LayerId(0),
    }));
    ed.set_grid(10, 10);
    assert!(ed.can_undo());
    ed.load_text("[FIDOCAD]\nLI 1 2 3 4\n").unwrap();
    assert!(!ed.can_undo());
    assert!(!ed.can_redo());
    assert_eq!(ed.doc().primitives.len(), 1);
}

fn insert_h_line(ed: &mut Editor, a: Point, b: Point) {
    ed.doc_mut().snap = 1;
    ed.doc_mut().insert(Primitive::Line(Line {
        a,
        b,
        layer: LayerId(0),
    }));
}

#[test]
fn duplicate_selection_places_bbox_min_at_cursor() {
    let mut ed = Editor::new(builtin_libraries());
    insert_h_line(&mut ed, Point::new(0, 0), Point::new(10, 0));
    ed.set_selected(vec![0]);
    ed.set_hover(Some(Point::new(50, 20)));
    ed.duplicate_selection();
    assert_eq!(ed.doc().primitives.len(), 1);
    assert!(ed.duplicate_drag());
    assert!(!ed.duplicate_drag_preview().is_empty());
    match &ed.doc().primitives[0] {
        Primitive::Line(Line { a, b, .. }) => {
            assert_eq!((*a, *b), (Point::new(0, 0), Point::new(10, 0)));
        }
        _ => panic!("expected original line"),
    }
    ed.pointer_down(Point::new(50, 20), (50.0, 20.0), false, false);
    assert_eq!(ed.doc().primitives.len(), 2);
    match &ed.doc().primitives[0] {
        Primitive::Line(Line { a, b, .. }) => {
            assert_eq!((*a, *b), (Point::new(0, 0), Point::new(10, 0)));
        }
        _ => panic!("expected original line"),
    }
    match &ed.doc().primitives[1] {
        Primitive::Line(Line { a, b, .. }) => {
            assert_eq!((*a, *b), (Point::new(50, 20), Point::new(60, 20)));
        }
        _ => panic!("expected cloned line"),
    }
    assert_eq!(ed.selected(), &[1]);
    assert!(!ed.duplicate_drag());
}

#[test]
fn duplicate_selection_without_hover_starts_ghost() {
    let mut ed = Editor::new(builtin_libraries());
    insert_h_line(&mut ed, Point::new(0, 0), Point::new(10, 0));
    ed.set_selected(vec![0]);
    ed.duplicate_selection();
    assert_eq!(ed.doc().primitives.len(), 1);
    assert!(ed.duplicate_drag());
    ed.pointer_down(Point::new(50, 20), (50.0, 20.0), false, false);
    assert_eq!(ed.doc().primitives.len(), 2);
    match &ed.doc().primitives[1] {
        Primitive::Line(Line { a, b, .. }) => {
            assert_eq!((*a, *b), (Point::new(50, 20), Point::new(60, 20)));
        }
        _ => panic!("expected cloned line"),
    }
    assert_eq!(ed.selected(), &[1]);
}

#[test]
fn duplicate_selection_escape_cancels_ghost() {
    let mut ed = Editor::new(builtin_libraries());
    insert_h_line(&mut ed, Point::new(0, 0), Point::new(10, 0));
    ed.set_selected(vec![0]);
    ed.set_hover(Some(Point::new(50, 20)));
    ed.duplicate_selection();
    ed.cancel_draft();
    assert!(!ed.duplicate_drag());
    assert_eq!(ed.doc().primitives.len(), 1);
    assert_eq!(ed.selected(), &[0]);
}

#[test]
fn duplicate_selection_follows_pointer_then_places() {
    let mut ed = Editor::new(builtin_libraries());
    insert_h_line(&mut ed, Point::new(0, 0), Point::new(10, 0));
    ed.set_selected(vec![0]);
    ed.set_hover(Some(Point::new(50, 20)));
    ed.duplicate_selection();
    ed.pointer_move(Point::new(80, 40), (80.0, 40.0));
    assert_eq!(ed.doc().primitives.len(), 1);
    ed.pointer_down(Point::new(80, 40), (80.0, 40.0), false, false);
    match &ed.doc().primitives[1] {
        Primitive::Line(Line { a, b, .. }) => {
            assert_eq!((*a, *b), (Point::new(80, 40), Point::new(90, 40)));
        }
        _ => panic!("expected cloned line"),
    }
    assert_eq!(ed.selected(), &[1]);
}

#[test]
fn duplicate_selection_offset_stays_on_snap_lattice() {
    let mut ed = Editor::new(builtin_libraries());
    ed.doc_mut().insert(Primitive::PcbTrack(PcbTrack {
        a: Point::new(0, 0),
        b: Point::new(20, 0),
        width: 4,
        layer: LayerId(2),
    }));
    ed.set_selected(vec![0]);
    ed.set_hover(Some(Point::new(52, 23)));
    ed.duplicate_selection();
    ed.pointer_down(Point::new(52, 23), (52.0, 23.0), false, false);
    match &ed.doc().primitives[1] {
        Primitive::PcbTrack(PcbTrack { a, b, .. }) => {
            assert_eq!((*a, *b), (Point::new(50, 25), Point::new(70, 25)));
        }
        _ => panic!("expected cloned track"),
    }
}

#[test]
fn duplicate_drag_keeps_original_and_inserts_clone() {
    let mut ed = Editor::new(builtin_libraries());
    insert_h_line(&mut ed, Point::new(0, 0), Point::new(10, 0));
    ed.set_tool(Tool::Select);
    ed.pointer_down(Point::new(5, 0), (20.0, 0.0), false, false);
    ed.set_move_duplicate(true);
    ed.pointer_move(Point::new(15, 0), (60.0, 0.0));
    match &ed.doc().primitives[0] {
        Primitive::Line(Line { a, b, .. }) => {
            assert_eq!((*a, *b), (Point::new(0, 0), Point::new(10, 0)));
        }
        _ => panic!("expected original line"),
    }
    assert!(ed.duplicate_drag());
    assert!(!ed.duplicate_drag_preview().is_empty());
    ed.pointer_up(Point::new(15, 0));
    assert_eq!(ed.doc().primitives.len(), 2);
    match &ed.doc().primitives[0] {
        Primitive::Line(Line { a, b, .. }) => {
            assert_eq!((*a, *b), (Point::new(0, 0), Point::new(10, 0)));
        }
        _ => panic!("expected original line"),
    }
    match &ed.doc().primitives[1] {
        Primitive::Line(Line { a, b, .. }) => {
            assert_eq!((*a, *b), (Point::new(10, 0), Point::new(20, 0)));
        }
        _ => panic!("expected cloned line"),
    }
    assert_eq!(ed.selected(), &[1]);
    assert!(ed.can_undo());
}

#[test]
fn duplicate_drag_toggle_restores_then_moves() {
    let mut ed = Editor::new(builtin_libraries());
    insert_h_line(&mut ed, Point::new(0, 0), Point::new(10, 0));
    ed.set_tool(Tool::Select);
    ed.pointer_down(Point::new(5, 0), (20.0, 0.0), false, false);
    ed.pointer_move(Point::new(15, 0), (60.0, 0.0));
    match &ed.doc().primitives[0] {
        Primitive::Line(Line { a, b, .. }) => {
            assert_eq!((*a, *b), (Point::new(10, 0), Point::new(20, 0)));
        }
        _ => panic!("expected moved line"),
    }
    ed.set_move_duplicate(true);
    match &ed.doc().primitives[0] {
        Primitive::Line(Line { a, b, .. }) => {
            assert_eq!((*a, *b), (Point::new(0, 0), Point::new(10, 0)));
        }
        _ => panic!("expected restored line"),
    }
    assert!(ed.duplicate_drag());
    ed.set_move_duplicate(false);
    match &ed.doc().primitives[0] {
        Primitive::Line(Line { a, b, .. }) => {
            assert_eq!((*a, *b), (Point::new(10, 0), Point::new(20, 0)));
        }
        _ => panic!("expected line under cursor"),
    }
    assert!(!ed.duplicate_drag());
}

#[test]
fn duplicate_drag_zero_delta_does_not_clone() {
    let mut ed = Editor::new(builtin_libraries());
    insert_h_line(&mut ed, Point::new(0, 0), Point::new(10, 0));
    ed.set_tool(Tool::Select);
    ed.pointer_down(Point::new(5, 0), (20.0, 0.0), false, false);
    ed.set_move_duplicate(true);
    ed.pointer_up(Point::new(5, 0));
    assert_eq!(ed.doc().primitives.len(), 1);
    assert!(!ed.can_undo());
}

fn line_ends(p: &Primitive) -> (Point, Point) {
    match p {
        Primitive::Line(Line { a, b, .. }) => (*a, *b),
        _ => panic!("expected line"),
    }
}

#[test]
fn stamp_drag_copy_leaves_original_selected() {
    let mut ed = Editor::new(builtin_libraries());
    insert_h_line(&mut ed, Point::new(0, 0), Point::new(10, 0));
    ed.set_tool(Tool::Select);
    ed.pointer_down(Point::new(5, 0), (20.0, 0.0), false, false);
    ed.pointer_move(Point::new(15, 0), (60.0, 0.0));
    assert!(ed.stamp_drag_copy());
    assert_eq!(ed.doc().primitives.len(), 2);
    assert_eq!(ed.selected(), &[0]);
    assert_eq!(
        line_ends(&ed.doc().primitives[0]),
        (Point::new(10, 0), Point::new(20, 0))
    );
    assert_eq!(
        line_ends(&ed.doc().primitives[1]),
        (Point::new(10, 0), Point::new(20, 0))
    );
    ed.pointer_move(Point::new(25, 0), (100.0, 0.0));
    assert_eq!(
        line_ends(&ed.doc().primitives[0]),
        (Point::new(20, 0), Point::new(30, 0))
    );
    assert_eq!(
        line_ends(&ed.doc().primitives[1]),
        (Point::new(10, 0), Point::new(20, 0))
    );
    ed.pointer_up(Point::new(25, 0));
    assert_eq!(ed.doc().primitives.len(), 2);
    assert_eq!(ed.selected(), &[0]);
}

#[test]
fn stamp_drag_copy_can_drop_several() {
    let mut ed = Editor::new(builtin_libraries());
    insert_h_line(&mut ed, Point::new(0, 0), Point::new(10, 0));
    ed.set_tool(Tool::Select);
    ed.pointer_down(Point::new(5, 0), (20.0, 0.0), false, false);
    ed.pointer_move(Point::new(15, 0), (60.0, 0.0));
    assert!(ed.stamp_drag_copy());
    ed.pointer_move(Point::new(25, 0), (100.0, 0.0));
    assert!(ed.stamp_drag_copy());
    ed.pointer_up(Point::new(25, 0));
    assert_eq!(ed.doc().primitives.len(), 3);
    assert_eq!(ed.selected(), &[0]);
    assert_eq!(
        line_ends(&ed.doc().primitives[0]),
        (Point::new(20, 0), Point::new(30, 0))
    );
    assert_eq!(
        line_ends(&ed.doc().primitives[1]),
        (Point::new(10, 0), Point::new(20, 0))
    );
    assert_eq!(
        line_ends(&ed.doc().primitives[2]),
        (Point::new(20, 0), Point::new(30, 0))
    );
}

#[test]
fn stamp_drag_copy_in_duplicate_mode_uses_ghost_offset() {
    let mut ed = Editor::new(builtin_libraries());
    insert_h_line(&mut ed, Point::new(0, 0), Point::new(10, 0));
    ed.set_tool(Tool::Select);
    ed.pointer_down(Point::new(5, 0), (20.0, 0.0), false, false);
    ed.set_move_duplicate(true);
    ed.pointer_move(Point::new(15, 0), (60.0, 0.0));
    assert!(ed.stamp_drag_copy());
    assert_eq!(ed.doc().primitives.len(), 2);
    assert_eq!(ed.selected(), &[0]);
    assert_eq!(
        line_ends(&ed.doc().primitives[0]),
        (Point::new(0, 0), Point::new(10, 0))
    );
    assert_eq!(
        line_ends(&ed.doc().primitives[1]),
        (Point::new(10, 0), Point::new(20, 0))
    );
}

#[test]
fn stamp_drag_copy_without_move_drag_is_noop() {
    let mut ed = Editor::new(builtin_libraries());
    insert_h_line(&mut ed, Point::new(0, 0), Point::new(10, 0));
    ed.set_selected(vec![0]);
    assert!(!ed.stamp_drag_copy());
    assert_eq!(ed.doc().primitives.len(), 1);
}

#[test]
fn ruler_drag_is_not_serialized() {
    let mut ed = Editor::new(builtin_libraries());
    ed.set_tool(Tool::Ruler);
    ed.doc_mut().snap = 1;
    ed.pointer_down(Point::new(10, 10), (0.0, 0.0), false, false);
    ed.pointer_move(Point::new(30, 10), (20.0, 0.0));
    ed.pointer_up(Point::new(30, 10));
    assert_eq!(
        ed.ruler_segments(),
        &[(Point::new(10, 10), Point::new(30, 10))]
    );
    assert!(ed.doc().primitives.is_empty());
    let fcd = serialize_document(ed.doc(), None);
    assert!(!fcd.contains("\nLI ") && !fcd.contains("\r\nLI "), "{fcd}");
}

#[test]
fn ruler_click_click_commits_on_second_click() {
    let mut ed = Editor::new(builtin_libraries());
    ed.set_tool(Tool::Ruler);
    ed.doc_mut().snap = 1;
    ed.pointer_down(Point::new(0, 0), (0.0, 0.0), false, false);
    ed.pointer_up(Point::new(0, 0));
    assert!(ed.ruler_segments().is_empty());
    assert_eq!(ed.draft_tool(), Some(Tool::Ruler));
    ed.pointer_move(Point::new(40, 0), (40.0, 0.0));
    ed.pointer_down(Point::new(40, 0), (40.0, 0.0), false, false);
    ed.pointer_up(Point::new(40, 0));
    assert_eq!(
        ed.ruler_segments(),
        &[(Point::new(0, 0), Point::new(40, 0))]
    );
    assert!(ed.doc().primitives.is_empty());
    assert_eq!(ed.draft_tool(), None);
}

#[test]
fn ruler_rejects_zero_length() {
    let mut ed = Editor::new(builtin_libraries());
    ed.set_tool(Tool::Ruler);
    ed.doc_mut().snap = 1;
    let p = Point::new(10, 10);
    ed.pointer_down(p, (0.0, 0.0), false, false);
    ed.pointer_move(p, (0.0, 0.0));
    ed.pointer_up(p);
    assert!(ed.ruler_segments().is_empty());
    assert_eq!(ed.draft_tool(), Some(Tool::Ruler));
}

#[test]
fn ruler_right_click_clears_segments() {
    let mut ed = Editor::new(builtin_libraries());
    ed.set_tool(Tool::Ruler);
    ed.doc_mut().snap = 1;
    ed.pointer_down(Point::new(0, 0), (0.0, 0.0), false, false);
    ed.pointer_move(Point::new(20, 0), (20.0, 0.0));
    ed.pointer_up(Point::new(20, 0));
    assert_eq!(ed.ruler_segments().len(), 1);
    assert!(ed.right_click(Point::new(5, 5)));
    assert!(ed.ruler_segments().is_empty());
    assert_eq!(ed.draft_tool(), None);
}

#[test]
fn ruler_survives_tool_switch_and_clears_on_load() {
    let mut ed = Editor::new(builtin_libraries());
    ed.set_tool(Tool::Ruler);
    ed.doc_mut().snap = 1;
    ed.pointer_down(Point::new(0, 0), (0.0, 0.0), false, false);
    ed.pointer_move(Point::new(20, 0), (20.0, 0.0));
    ed.pointer_up(Point::new(20, 0));
    ed.set_tool(Tool::Select);
    assert_eq!(ed.ruler_segments().len(), 1);
    ed.load_text("[FIDOCAD]\n").unwrap();
    assert!(ed.ruler_segments().is_empty());
}

#[test]
fn legacy_file_is_single_sheet_without_fidosheet() {
    let src = "[FIDOCAD]\nLD 0 0 0 1 Schema\nPS 10 10 5 5 1 1 1 25 0\nLI 0 0 10 10\n";
    let doc = parse_document(src).unwrap();
    assert_eq!(doc.sheets.len(), 1);
    assert_eq!(doc.sheets[0].name, "Foglio 1");
    assert_eq!(doc.primitives.len(), 1);
    let out = serialize_document(&doc, None);
    assert!(!out.contains("FIDOSHEET"), "{out}");
    assert!(out.contains("PS 10 10 5 5 1 1 1\r\n"));
    assert!(out.contains("PD LI 25\r\n"));
}

#[test]
fn fidosheet_headers_roundtrip() {
    let src = "[FIDOCAD Amp]\nLD 0 0 0 1 Schema\n[FIDOSHEET Foglio 1]\nPS 5 5 5 5 1 1 1 25 0\nLI 0 0 10 10\n[FIDOSHEET Schema]\nPS 10 8 4 2 0 0 1 25 0\nLI 20 20 30 30\n";
    let doc = parse_document(src).unwrap();
    assert_eq!(doc.sheets.len(), 2);
    assert_eq!(doc.sheets[0].name, "Foglio 1");
    assert_eq!(doc.sheets[1].name, "Schema");
    assert_eq!(doc.sheets[0].primitives.len(), 1);
    assert_eq!(doc.sheets[1].primitives.len(), 1);
    assert_eq!(doc.sheets[0].grid, 5);
    assert_eq!(doc.sheets[1].grid, 10);
    assert_eq!(doc.hide_component_origin, true);
    assert_eq!(doc.defaults.line_stroke_hundredths, 25);
    let out = serialize_document(&doc, None);
    assert!(out.contains("[FIDOSHEET Foglio 1]"), "{out}");
    assert!(out.contains("[FIDOSHEET Schema]"), "{out}");
    let doc2 = parse_document(&out).unwrap();
    assert_eq!(doc.sheets.len(), doc2.sheets.len());
    assert_eq!(doc.sheets[1].name, doc2.sheets[1].name);
    assert_eq!(doc.sheets[1].grid, doc2.sheets[1].grid);
}

#[test]
fn sheet_undo_does_not_revert_other_sheet() {
    let mut ed = Editor::new(builtin_libraries());
    ed.load_text("[FIDOCAD]\n[FIDOSHEET A]\nLI 0 0 1 1\n[FIDOSHEET B]\nLI 2 2 3 3\n")
        .unwrap();
    assert_eq!(ed.sheet_count(), 2);
    ed.set_pane_sheet(0, 0);
    ed.select_all();
    ed.delete_selected();
    assert!(ed.doc().sheets[0].primitives.is_empty());
    assert_eq!(ed.doc().sheets[1].primitives.len(), 1);
    ed.undo();
    assert_eq!(ed.doc().sheets[0].primitives.len(), 1);
    assert_eq!(ed.doc().sheets[1].primitives.len(), 1);
}

#[test]
fn sheet_add_dup_rename_reorder_and_unique_names() {
    let mut ed = Editor::new(builtin_libraries());
    ed.set_locale("en");
    assert_eq!(ed.sheet_names()[0], "Sheet 1");
    let second = ed.add_sheet();
    assert_eq!(ed.sheet_names()[second], "Sheet 2");
    assert!(!ed.rename_sheet(second, "Sheet 1"));
    assert!(ed.rename_sheet(second, "PCB"));
    let copy = ed.duplicate_sheet(0).unwrap();
    assert!(ed.sheet_names()[copy].contains("copy"));
    assert_eq!(ed.sheet_count(), 3);
    assert!(ed.reorder_sheets(2, 0));
    assert!(ed.sheet_names()[0].contains("copy"));
    assert!(ed.delete_sheet(0));
    assert_eq!(ed.sheet_count(), 2);
    assert!(ed.delete_sheet(0));
    assert_eq!(ed.sheet_count(), 1);
    assert!(!ed.delete_sheet(0));
}

#[test]
fn both_panes_can_show_the_same_sheet() {
    let mut ed = Editor::new(builtin_libraries());
    ed.load_text("[FIDOCAD]\n[FIDOSHEET A]\nLI 0 0 1 1\n[FIDOSHEET B]\nLI 2 2 3 3\n")
        .unwrap();
    ed.set_split(true);
    ed.set_pane_sheet(0, 0);
    ed.set_pane_sheet(1, 0);
    assert_eq!(ed.pane_sheet_index(0), 0);
    assert_eq!(ed.pane_sheet_index(1), 0);
    ed.set_active_pane(0);
    ed.select_all();
    assert_eq!(ed.selected().len(), 1);
    ed.set_active_pane(1);
    assert!(ed.selected().is_empty());
    ed.select_all();
    assert_eq!(ed.selected().len(), 1);
    ed.set_active_pane(0);
    assert_eq!(ed.selected().len(), 1);
}

#[test]
fn split_opens_the_other_sheet() {
    let mut ed = Editor::new(builtin_libraries());
    ed.set_split(true);
    assert_eq!(ed.active_pane(), 0);
    assert_eq!(ed.pane_sheet_index(0), 0);
    assert_eq!(ed.pane_sheet_index(1), 0);

    ed.load_text("[FIDOCAD]\n[FIDOSHEET A]\nLI 0 0 1 1\n[FIDOSHEET B]\nLI 2 2 3 3\n")
        .unwrap();
    ed.set_split(true);
    assert_eq!(ed.active_pane(), 0);
    assert_eq!(ed.pane_sheet_index(0), 0);
    assert_eq!(ed.pane_sheet_index(1), 1);

    ed.set_split(false);
    ed.set_pane_sheet(0, 1);
    ed.set_split(true);
    assert_eq!(ed.active_pane(), 0);
    assert_eq!(ed.pane_sheet_index(0), 1);
    assert_eq!(ed.pane_sheet_index(1), 0);

    ed.load_text("[FIDOCAD]\n[FIDOSHEET A]\nLI 0 0 1 1\n[FIDOSHEET B]\nLI 2 2 3 3\n[FIDOSHEET C]\nLI 4 4 5 5\n")
        .unwrap();
    ed.set_pane_sheet(0, 1);
    ed.set_split(true);
    assert_eq!(ed.active_pane(), 0);
    assert_eq!(ed.pane_sheet_index(0), 1);
    assert_eq!(ed.pane_sheet_index(1), 2);

    ed.set_split(false);
    ed.set_pane_sheet(0, 2);
    ed.set_split(true);
    assert_eq!(ed.active_pane(), 0);
    assert_eq!(ed.pane_sheet_index(0), 2);
    assert_eq!(ed.pane_sheet_index(1), 1);
}

#[test]
fn split_fit_keeps_the_pane_you_were_on() {
    let mut ed = Editor::new(builtin_libraries());
    ed.load_text("[FIDOCAD]\n[FIDOSHEET A]\nLI 0 0 10 10\n[FIDOSHEET B]\nLI 0 0 1000 800\n")
        .unwrap();
    ed.set_split(true);
    assert_eq!(ed.active_pane(), 0);
    assert_eq!(ed.pane_sheet_index(1), 1);
    let zoom0 = ed.pane_zoom(0);
    ed.fit_pane_view(1, 200.0, 120.0);
    assert_eq!(ed.active_pane(), 0);
    assert_eq!(ed.pane_sheet_index(0), 0);
    assert_eq!(ed.pane_zoom(0), zoom0);
    assert!(ed.pane_zoom(1) < zoom0);
    assert_eq!(ed.pane_sheet_index(1), 1);
}

#[test]
fn zoom_at_keeps_the_point_under_the_pointer_and_clamps() {
    let mut ed = Editor::new(builtin_libraries());
    ed.set_view(4.0, (40.0, 40.0));
    let at = (300.0, 170.0);
    let before = ed.screen_to_world_xy(at.0, at.1);
    ed.zoom_at(at, 1.07);
    let after = ed.screen_to_world_xy(at.0, at.1);
    assert!((ed.zoom() - 4.28).abs() < 1e-4);
    assert!((before.0 - after.0).abs() < 1e-3 && (before.1 - after.1).abs() < 1e-3);

    ed.zoom_at(at, 1000.0);
    let (zoom, pan) = (ed.zoom(), ed.pan());
    ed.zoom_at(at, 1.5);
    ed.zoom_at(at, 0.0);
    ed.zoom_at(at, f32::NAN);
    assert_eq!((ed.zoom(), ed.pan()), (zoom, pan));
}

#[test]
fn pan_by_moves_only_the_active_pane() {
    let mut ed = Editor::new(builtin_libraries());
    ed.set_split(true);
    let (zoom, pan, other) = (ed.zoom(), ed.pan(), ed.pane_pan(1));
    ed.pan_by((-12.5, 30.0));
    assert_eq!(ed.pan(), (pan.0 - 12.5, pan.1 + 30.0));
    assert_eq!(ed.zoom(), zoom);
    assert_eq!(ed.pane_pan(1), other);
    ed.set_active_pane(1);
    assert_eq!(ed.pane_pan(0), (pan.0 - 12.5, pan.1 + 30.0));
}

#[test]
fn pan_by_keeps_a_marquee_anchored_to_the_sheet() {
    let mut ed = Editor::new(builtin_libraries());
    ed.load_text("[FIDOCAD]\nLI 10 10 20 10\nLI 100 10 110 10\n")
        .unwrap();
    ed.set_view(4.0, (0.0, 0.0));
    ed.begin_marquee((20.0, 20.0), false);
    // Scroll 80 LU to the right: the second line comes under a pointer that never moved far.
    ed.pan_by((-320.0, 0.0));
    let screen = (140.0, 80.0);
    ed.pointer_move(ed.screen_to_world(screen.0, screen.1), screen);
    assert_eq!(ed.selected(), &[0, 1]);
}

#[test]
fn pan_by_during_a_pan_drag_is_not_undone_by_the_next_move() {
    let mut ed = Editor::new(builtin_libraries());
    ed.set_view(4.0, (40.0, 40.0));
    ed.pointer_down(Point::new(0, 0), (100.0, 100.0), false, true);
    ed.pan_by((25.0, -10.0));
    ed.pointer_move(Point::new(0, 0), (110.0, 100.0));
    assert_eq!(ed.pan(), (75.0, 30.0));
}
