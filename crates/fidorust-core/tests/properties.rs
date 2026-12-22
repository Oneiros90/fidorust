//! Property dialog tests.

use fidorust_core::geom::Point;
use fidorust_core::layers::LayerId;
use fidorust_core::primitive::{Line, PadAccess, PadStyle, PcbPad, Primitive, Rect};
use fidorust_core::properties::{
    apply_selection_props, selection_props_form, PropField, PropPatch,
};

#[test]
fn integration_mixed_selection_layer_only() {
    let r = Primitive::Rect(Rect {
        a: Point::new(0, 0),
        b: Point::new(10, 10),
        filled: true,
        layer: LayerId(1),
    });
    let l = Primitive::Line(Line {
        a: Point::new(0, 0),
        b: Point::new(5, 5),
        layer: LayerId(1),
    });
    let form = selection_props_form(&[&r, &l]);
    assert_eq!(form.len(), 1);
    assert_eq!(form[0].id, PropField::Layer);
}

#[test]
fn integration_apply_filled() {
    let mut r = Primitive::Rect(Rect {
        a: Point::new(0, 0),
        b: Point::new(10, 10),
        filled: false,
        layer: LayerId(0),
    });
    let patch = PropPatch {
        filled: Some(true),
        ..Default::default()
    };
    apply_selection_props(std::slice::from_mut(&mut r), &patch);
    assert!(matches!(r, Primitive::Rect(Rect { filled: true, .. })));
}

#[test]
fn pads_can_shrink_to_one_unit_and_have_no_hole() {
    let mut p = Primitive::PcbPad(PcbPad {
        pos: Point::new(10, 10),
        dx: 18,
        dy: 18,
        hole: 8,
        style: PadStyle::Oval,
        layer: LayerId(1),
        access: PadAccess::Both,
        instance_name: String::new(),
    });
    let mut apply = |size, hole| {
        let patch = PropPatch {
            size_x: Some(size),
            size_y: Some(size),
            int_diam: Some(hole),
            ..Default::default()
        };
        apply_selection_props(std::slice::from_mut(&mut p), &patch);
        match &p {
            Primitive::PcbPad(pad) => (pad.dx, pad.dy, pad.hole),
            _ => unreachable!(),
        }
    };
    assert_eq!(apply(1, 0), (1, 1, 0));
    assert_eq!(apply(0, -1), (1, 1, 0), "below the minimum");

    let bb = p.aabb();
    assert!(bb.width() >= 1 && bb.height() >= 1, "{bb:?}");
}
