//! Object properties dialog: common attributes across a multi-selection (FidoCAD 0.96).

use crate::consts::{Limits, FONT_SIZE, PAD_SIZE, TEXT_ANGLE, TRACK_WIDTH};
use crate::layers::LayerId;
use crate::primitive::Primitive;
use serde::{Deserialize, Serialize};

/// Editable property identifiers (FidoCAD internal names).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum PropField {
    /// What the label of the object says. Read-only; see [`crate::Editor::selection_props_form`].
    Name,
    UseComponentLayers,
    Filled,
    Layer,
    Thickness,
    SizeX,
    SizeY,
    IntDiam,
    PadStyle,
    PadReach,
    Text,
    FontFace,
    FontHeight,
    FontWidth,
    RotationAngle,
    Bold,
    Italic,
    Mirrored,
    Underlined,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum PropFieldKind {
    Bool,
    Int { min: i32, max: i32 },
    String,
    Layer,
    PadStyle,
    PadReach,
    Choice { options: Vec<String> },
}

impl From<Limits> for PropFieldKind {
    fn from(Limits { min, max }: Limits) -> Self {
        Self::Int { min, max }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(tag = "state", rename_all = "camelCase")]
pub enum PropFieldValue {
    /// The selected objects differ.
    Unset,
    Bool {
        value: bool,
    },
    Int {
        value: i32,
    },
    String {
        value: String,
    },
    Layer {
        value: i32,
    },
    PadStyle {
        value: String,
    },
    PadReach {
        value: String,
    },
}

impl From<bool> for PropFieldValue {
    fn from(value: bool) -> Self {
        Self::Bool { value }
    }
}

impl From<i32> for PropFieldValue {
    fn from(value: i32) -> Self {
        Self::Int { value }
    }
}

impl From<&str> for PropFieldValue {
    fn from(value: &str) -> Self {
        Self::String {
            value: value.into(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PropFormField {
    pub id: PropField,
    pub kind: PropFieldKind,
    pub value: PropFieldValue,
    /// When true the field is shown but cannot be applied.
    pub read_only: bool,
}

/// Properties to change; what is `None` stays as it is.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct PropPatch {
    pub use_component_layers: Option<bool>,
    pub filled: Option<bool>,
    pub layer: Option<i32>,
    pub thickness: Option<i32>,
    pub size_x: Option<i32>,
    pub size_y: Option<i32>,
    pub int_diam: Option<i32>,
    pub pad_style: Option<String>,
    pub pad_reach: Option<String>,
    pub text: Option<String>,
    pub font_face: Option<String>,
    pub font_height: Option<i32>,
    pub font_width: Option<i32>,
    pub rotation_angle: Option<i32>,
    pub bold: Option<bool>,
    pub italic: Option<bool>,
    pub mirrored: Option<bool>,
    pub underlined: Option<bool>,
}

impl PropPatch {
    /// The fields to change. `UseComponentLayers` goes first: it decides whether a component
    /// takes the layer.
    fn fields(&self) -> Vec<(PropField, PropFieldValue)> {
        let bool = |value: Option<bool>| value.map(PropFieldValue::from);
        let int = |value: Option<i32>| value.map(PropFieldValue::from);
        let string = |value: &Option<String>| value.as_deref().map(PropFieldValue::from);
        let layer = self.layer.map(|value| PropFieldValue::Layer { value });
        let pad_style = self.pad_style.clone();
        let pad_reach = self.pad_reach.clone();
        [
            (
                PropField::UseComponentLayers,
                bool(self.use_component_layers),
            ),
            (PropField::Filled, bool(self.filled)),
            (PropField::Layer, layer),
            (PropField::Thickness, int(self.thickness)),
            (PropField::SizeX, int(self.size_x)),
            (PropField::SizeY, int(self.size_y)),
            (PropField::IntDiam, int(self.int_diam)),
            (
                PropField::PadStyle,
                pad_style.map(|value| PropFieldValue::PadStyle { value }),
            ),
            (
                PropField::PadReach,
                pad_reach.map(|value| PropFieldValue::PadReach { value }),
            ),
            (PropField::Text, string(&self.text)),
            (PropField::FontFace, string(&self.font_face)),
            (PropField::FontHeight, int(self.font_height)),
            (PropField::FontWidth, int(self.font_width)),
            (PropField::RotationAngle, int(self.rotation_angle)),
            (PropField::Bold, bool(self.bold)),
            (PropField::Italic, bool(self.italic)),
            (PropField::Mirrored, bool(self.mirrored)),
            (PropField::Underlined, bool(self.underlined)),
        ]
        .into_iter()
        .filter_map(|(field, value)| Some((field, value?)))
        .collect()
    }
}

fn field_kind(field: PropField) -> PropFieldKind {
    match field {
        PropField::UseComponentLayers
        | PropField::Filled
        | PropField::Bold
        | PropField::Italic
        | PropField::Mirrored
        | PropField::Underlined => PropFieldKind::Bool,
        PropField::Thickness => TRACK_WIDTH.into(),
        PropField::SizeX | PropField::SizeY | PropField::IntDiam => PAD_SIZE.into(),
        PropField::FontHeight | PropField::FontWidth => FONT_SIZE.into(),
        PropField::RotationAngle => TEXT_ANGLE.into(),
        PropField::Name | PropField::Text | PropField::FontFace => PropFieldKind::String,
        PropField::Layer => PropFieldKind::Layer,
        PropField::PadStyle => PropFieldKind::PadStyle,
        PropField::PadReach => PropFieldKind::PadReach,
    }
}

fn read_field(p: &Primitive, field: PropField) -> Option<PropFieldValue> {
    match field {
        PropField::Layer => Some(PropFieldValue::Layer {
            value: i32::from(p.layer().0),
        }),
        _ => p.read_prop(field),
    }
}

fn apply_field(p: &mut Primitive, field: PropField, value: &PropFieldValue) -> bool {
    match (field, value) {
        (PropField::Layer, PropFieldValue::Layer { value }) => match u8::try_from(*value) {
            Ok(layer) if !p.uses_component_layers() => {
                p.set_layer(LayerId(layer));
                true
            }
            _ => false,
        },
        _ => p.apply_prop(field, value),
    }
}

/// The value `primitives` have in common: `Unset` when they differ, `None` when one of them
/// has no such field.
fn common_value(primitives: &[&Primitive], field: PropField) -> Option<PropFieldValue> {
    let mut values = primitives.iter().map(|p| read_field(p, field));
    let mut common = values.next()??;
    for value in values {
        if common != value? {
            common = PropFieldValue::Unset;
        }
    }
    Some(common)
}

/// Build the properties form for the given selection (FidoCAD intersection rules).
pub fn selection_props_form(primitives: &[&Primitive]) -> Vec<PropFormField> {
    let Some(first) = primitives.first() else {
        return Vec::new();
    };
    // Every primitive has a layer: it goes last.
    let fields = first.prop_fields().iter().chain(&[PropField::Layer]);
    let layer_read_only = primitives.iter().all(|p| p.uses_component_layers());
    fields
        .filter_map(|&id| {
            Some(PropFormField {
                id,
                kind: field_kind(id),
                value: common_value(primitives, id)?,
                read_only: id == PropField::Layer && layer_read_only,
            })
        })
        .collect()
}

/// Apply a partial property patch to the given primitives (only set fields).
pub fn apply_selection_props(primitives: &mut [Primitive], patch: &PropPatch) -> bool {
    let fields = patch.fields();
    let mut changed = false;
    for p in primitives {
        for (field, value) in &fields {
            changed |= apply_field(p, *field, value);
        }
    }
    changed
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geom::Point;
    use crate::primitive::{ComponentRef, Rect};

    fn rect(filled: bool, layer: u8) -> Primitive {
        Primitive::rect(Point::new(0, 0), Point::new(9, 9), filled, LayerId(layer))
    }

    fn line(layer: u8) -> Primitive {
        Primitive::line(Point::new(0, 0), Point::new(5, 5), LayerId(layer))
    }

    fn component(use_component_layers: bool) -> Primitive {
        Primitive::Component(ComponentRef {
            use_component_layers,
            ..ComponentRef::new("080", Point::new(0, 0))
        })
    }

    fn ids(form: &[PropFormField]) -> Vec<PropField> {
        form.iter().map(|f| f.id).collect()
    }

    #[test]
    fn homogeneous_rects_show_filled_and_layer() {
        let r = rect(true, 1);
        let form = selection_props_form(&[&r, &r, &r]);
        assert_eq!(ids(&form), [PropField::Filled, PropField::Layer]);
        assert_eq!(form[0].value, true.into());
        assert_eq!(form[1].value, PropFieldValue::Layer { value: 1 });
    }

    #[test]
    fn mixed_rect_line_only_layer() {
        let form = selection_props_form(&[&rect(false, 0), &line(0)]);
        assert_eq!(ids(&form), [PropField::Layer]);
        assert!(selection_props_form(&[]).is_empty());
    }

    #[test]
    fn different_values_are_unset() {
        let form = selection_props_form(&[&rect(true, 0), &rect(false, 2), &rect(true, 0)]);
        assert_eq!(form[0].value, PropFieldValue::Unset);
        assert_eq!(form[1].value, PropFieldValue::Unset);
    }

    #[test]
    fn layer_is_read_only_when_no_component_takes_it() {
        let read_only = |prims: &[&Primitive]| selection_props_form(prims).pop().unwrap().read_only;
        assert!(read_only(&[&component(true)]));
        assert!(!read_only(&[&component(true), &component(false)]));
        assert!(!read_only(&[&line(0)]));
    }

    #[test]
    fn apply_partial_layer_only() {
        let mut prims = [rect(true, 0), rect(false, 0)];
        let patch = PropPatch {
            layer: Some(3),
            ..Default::default()
        };
        assert!(apply_selection_props(&mut prims, &patch));
        assert_eq!(prims, [rect(true, 3), rect(false, 3)]);
        assert!(!apply_selection_props(&mut prims, &PropPatch::default()));
        let patch = PropPatch {
            layer: Some(256),
            ..Default::default()
        };
        assert!(!apply_selection_props(&mut prims, &patch), "no such layer");
    }

    #[test]
    fn component_takes_the_layer_once_it_has_one() {
        let mut prims = [component(true)];
        let mut patch = PropPatch {
            layer: Some(3),
            ..Default::default()
        };
        assert!(!apply_selection_props(&mut prims, &patch));
        assert_eq!(prims[0].layer(), LayerId(0));
        patch.use_component_layers = Some(false);
        assert!(apply_selection_props(&mut prims, &patch));
        assert_eq!(prims[0].layer(), LayerId(3));
    }

    #[test]
    fn numbers_are_clamped_and_unknown_names_refused() {
        let pad = "PA 10 10 20 20 8 0 1";
        let mut prims = vec![crate::fcd::parse_primitive_line(pad).unwrap()];
        let patch: PropPatch =
            serde_json::from_str(r#"{"sizeX":1,"sizeY":500,"padReach":"Solder"}"#).unwrap();
        assert!(apply_selection_props(&mut prims, &patch));
        let form = selection_props_form(&[&prims[0]]);
        let value = |id| form.iter().find(|f| f.id == id).unwrap().value.clone();
        assert_eq!(value(PropField::SizeX), PAD_SIZE.min.into());
        assert_eq!(value(PropField::SizeY), PAD_SIZE.max.into());
        let solder = PropFieldValue::PadReach {
            value: "Solder".into(),
        };
        assert_eq!(value(PropField::PadReach), solder);
        let patch = PropPatch {
            pad_style: Some("Triangle".into()),
            ..Default::default()
        };
        assert!(!apply_selection_props(&mut prims, &patch));
    }

    #[test]
    fn only_shapes_with_a_fill_take_it() {
        let mut prims = [line(0), rect(false, 0)];
        let patch = PropPatch {
            filled: Some(true),
            ..Default::default()
        };
        assert!(apply_selection_props(&mut prims, &patch));
        assert!(matches!(
            prims[1],
            Primitive::Rect(Rect { filled: true, .. })
        ));
        assert!(!apply_selection_props(&mut prims[..1], &patch));
    }
}
