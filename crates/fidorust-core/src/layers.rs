//! Drawing layers stored in the document (`.fcd` `LD` lines).

use std::collections::HashSet;

use crate::library::{max_used_layer_index, LibrarySet};
use crate::primitive::Primitive;
use crate::reorder;
use serde::{Deserialize, Serialize};

/// Maximum number of layers (`LayerId` is `u8`).
pub const MAX_LAYERS: usize = 256;

/// Position of a layer in the [`LayerSet`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct LayerId(pub u8);

impl LayerId {
    /// The first layer stands in for a number that cannot be one.
    pub fn from_i32(v: i32) -> Self {
        Self(u8::try_from(v).unwrap_or(0))
    }

    pub fn index(self) -> usize {
        usize::from(self.0)
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct LayerInfo {
    pub name: String,
    /// RGBA.
    pub color: [u8; 4],
    pub show: bool,
}

impl LayerInfo {
    pub fn new(name: impl Into<String>, color: [u8; 4], show: bool) -> Self {
        Self {
            name: name.into(),
            color,
            show,
        }
    }

    fn standard(index: usize) -> Self {
        Self::new(standard_layer_name(index), palette_color(index), true)
    }
}

/// Classic FidoCAD layers, then repeating palette colours for the others.
fn palette_color(index: usize) -> [u8; 4] {
    const PALETTE: [[u8; 3]; 8] = [
        [0, 0, 0],
        [0, 0, 192],
        [0, 192, 0],
        [0, 150, 150],
        [192, 0, 0],
        [160, 0, 160],
        [192, 128, 0],
        [80, 80, 80],
    ];
    let [r, g, b] = PALETTE[index % PALETTE.len()];
    [r, g, b, 255]
}

/// Number of classic FidoCAD layers, used for new documents and files without `LD`.
const FALLBACK_LAYER_COUNT: usize = 4;

/// Stable English names stored in the document / `.fcd`. The UI localizes them.
pub(crate) fn standard_layer_name(index: usize) -> String {
    match index {
        0 => "Schematic".into(),
        1 => "PCB copper side".into(),
        2 => "PCB component side".into(),
        3 => "Silkscreen".into(),
        _ => format!("Layer {}", index + 1),
    }
}

/// What a file export changes about one layer.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
pub struct ExportLayerOverlay {
    pub show: bool,
    #[serde(default)]
    pub invert: bool,
    pub color: Option<[u8; 4]>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct LayerSet {
    layers: Vec<LayerInfo>,
}

impl Default for LayerSet {
    fn default() -> Self {
        Self {
            layers: (0..FALLBACK_LAYER_COUNT).map(LayerInfo::standard).collect(),
        }
    }
}

impl LayerSet {
    pub(crate) fn from_vec(layers: Vec<LayerInfo>) -> Self {
        Self { layers }
    }

    pub fn len(&self) -> usize {
        self.layers.len()
    }

    pub fn is_empty(&self) -> bool {
        self.layers.is_empty()
    }

    pub fn iter(&self) -> impl Iterator<Item = &LayerInfo> {
        self.layers.iter()
    }

    pub fn get(&self, index: usize) -> Option<&LayerInfo> {
        self.layers.get(index)
    }

    pub fn get_mut(&mut self, index: usize) -> Option<&mut LayerInfo> {
        self.layers.get_mut(index)
    }

    pub(crate) fn remove(&mut self, index: usize) {
        self.layers.remove(index);
    }

    pub(crate) fn move_item(&mut self, from: usize, to: usize) {
        reorder::move_item(&mut self.layers, from, to);
    }

    /// Unknown layers are visible, and black.
    pub fn visible(&self, id: LayerId) -> bool {
        self.get(id.index()).is_none_or(|l| l.show)
    }

    pub fn color(&self, id: LayerId) -> [u8; 4] {
        self.get(id.index()).map_or([0, 0, 0, 255], |l| l.color)
    }

    /// Colours and visibility for a file export. `bw` paints everything black and keeps the
    /// transparency; without `overlays` it applies to the visible layers.
    pub fn apply_export_overlay(&mut self, bw: bool, overlays: &[ExportLayerOverlay]) {
        if overlays.is_empty() && bw {
            for layer in self.layers.iter_mut().filter(|l| l.show) {
                layer.color = [0, 0, 0, layer.color[3]];
            }
        }
        for (layer, overlay) in self.layers.iter_mut().zip(overlays) {
            layer.show = overlay.show;
            let color = overlay.color.unwrap_or(layer.color);
            let [r, g, b, a] = color;
            layer.color = if bw {
                [0, 0, 0, a]
            } else if overlay.invert && overlay.color.is_none() {
                [255 - r, 255 - g, 255 - b, a]
            } else {
                color
            };
        }
    }

    /// Add generic layers until there are `n`.
    pub(crate) fn ensure_len(&mut self, n: usize) {
        for i in self.layers.len()..n.clamp(1, MAX_LAYERS) {
            self.layers.push(LayerInfo::standard(i));
        }
    }

    /// Add generic layers until every layer that `prims` are drawn on exists.
    pub(crate) fn cover_used(&mut self, prims: &[Primitive], libs: &LibrarySet) {
        self.ensure_len(max_used_layer_index(prims, libs) + 1);
    }

    /// Take in the layers of `other` that are `used`, unless one with the same name is already
    /// here. Returns where each layer of `other` is now.
    pub(crate) fn merge(&mut self, other: &LayerSet, used: &HashSet<LayerId>) -> Vec<LayerId> {
        let mut free: Vec<usize> = (0..self.len()).collect();
        let mut places = Vec::with_capacity(other.len());
        for (i, layer) in other.iter().enumerate() {
            let is_same = |at: &usize| self.layers[*at].name.eq_ignore_ascii_case(&layer.name);
            // Names can repeat: the same position comes first.
            let here = free.contains(&i) && is_same(&i);
            let same = here
                .then_some(i)
                .or_else(|| free.iter().copied().find(is_same));
            let place = if let Some(at) = same {
                free.retain(|&other| other != at);
                at
            } else if used.contains(&LayerId(i as u8)) && self.len() < MAX_LAYERS {
                self.layers.push(layer.clone());
                self.len() - 1
            } else {
                0
            };
            places.push(LayerId(place as u8));
        }
        places
    }

    pub(crate) fn add(&mut self) -> Option<LayerId> {
        let i = self.layers.len();
        if i >= MAX_LAYERS {
            return None;
        }
        self.layers.push(LayerInfo::standard(i));
        Some(LayerId(i as u8))
    }

    pub fn last_id(&self) -> LayerId {
        LayerId(self.layers.len().saturating_sub(1) as u8)
    }

    /// `id`, or the first layer when there is no such one.
    pub fn clamp_id(&self, id: LayerId) -> LayerId {
        if id.index() < self.layers.len() {
            id
        } else {
            LayerId(0)
        }
    }
}

/// Move every primitive from layer `i` to layer `f(i)`.
pub(crate) fn remap_layers(prims: &mut [Primitive], f: impl Fn(usize) -> usize) {
    for p in prims {
        p.set_layer(LayerId(f(p.layer().index()) as u8));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_documents_have_the_classic_layers() {
        let layers = LayerSet::default();
        let names: Vec<&str> = layers.iter().map(|l| l.name.as_str()).collect();
        assert_eq!(
            names,
            [
                "Schematic",
                "PCB copper side",
                "PCB component side",
                "Silkscreen"
            ]
        );
        assert_eq!(layers.color(LayerId(3)), [0, 150, 150, 255]);
    }

    #[test]
    fn extra_layers_are_numbered_and_repeat_the_palette() {
        let mut layers = LayerSet::default();
        layers.ensure_len(9);
        assert_eq!(layers.len(), 9);
        assert_eq!(layers.get(4).unwrap().name, "Layer 5");
        assert_eq!(layers.color(LayerId(4)), [192, 0, 0, 255]);
        assert_eq!(layers.color(LayerId(8)), layers.color(LayerId(0)));
        layers.ensure_len(2);
        assert_eq!(layers.len(), 9, "never shrinks");
    }

    #[test]
    fn there_is_a_last_layer() {
        let mut layers = LayerSet::default();
        layers.ensure_len(MAX_LAYERS + 5);
        assert_eq!(layers.last_id(), LayerId(255));
        assert_eq!(layers.add(), None);
    }

    #[test]
    fn merged_layers_are_matched_by_name() {
        let set = |names: &[&str]| {
            let layers = names.iter().map(|&name| LayerInfo::new(name, [9; 4], true));
            LayerSet::from_vec(layers.collect())
        };
        let merge = |ours: &[&str], theirs: &[&str], used: &[u8]| {
            let mut layers = set(ours);
            let used = used.iter().map(|&i| LayerId(i)).collect();
            let places = layers.merge(&set(theirs), &used);
            let names: Vec<String> = layers.iter().map(|l| l.name.clone()).collect();
            (
                places.iter().map(|id| id.0).collect::<Vec<_>>(),
                names.join(" "),
            )
        };
        assert_eq!(
            merge(&["a", "b"], &["B", "c", "d", "a"], &[0, 1]),
            (vec![1, 2, 0, 0], "a b c".into()),
            "the unused ones stay out"
        );
        assert_eq!(
            merge(&["a", "x", "x"], &["a", "x", "x", "x"], &[1, 2, 3]),
            (vec![0, 1, 2, 3], "a x x x".into())
        );
        let full = vec!["a"; MAX_LAYERS];
        assert_eq!(merge(&full, &["b"], &[0]).0, [0]);
    }

    #[test]
    fn unknown_layers() {
        let layers = LayerSet::default();
        assert!(layers.visible(LayerId(9)));
        assert_eq!(layers.color(LayerId(9)), [0, 0, 0, 255]);
        assert_eq!(layers.clamp_id(LayerId(9)), LayerId(0));
        assert_eq!(layers.clamp_id(LayerId(3)), LayerId(3));
        assert_eq!(LayerId::from_i32(256), LayerId(0));
        assert_eq!(LayerId::from_i32(-1), LayerId(0));
    }

    #[test]
    fn export_overlay() {
        let overlay = |show, invert, color| ExportLayerOverlay {
            show,
            invert,
            color,
        };
        let overlays = [
            overlay(true, true, None),
            overlay(false, true, Some([1, 2, 3, 4])),
        ];
        let export = |bw, overlays: &[ExportLayerOverlay]| {
            let mut layers = LayerSet::default();
            layers.get_mut(1).unwrap().color[3] = 80;
            layers.get_mut(2).unwrap().show = false;
            layers.apply_export_overlay(bw, overlays);
            let colors = [0, 1, 2].map(|i| layers.color(LayerId(i)));
            (colors, layers.visible(LayerId(1)))
        };
        let green = [0, 192, 0, 255];
        assert_eq!(
            export(false, &overlays),
            ([[255, 255, 255, 255], [1, 2, 3, 4], green], false)
        );
        assert_eq!(
            export(true, &overlays),
            ([[0, 0, 0, 255], [0, 0, 0, 4], green], false)
        );
        assert_eq!(
            export(true, &[]),
            ([[0, 0, 0, 255], [0, 0, 0, 80], green], true)
        );
    }
}
