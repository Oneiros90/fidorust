//! Pin: a small dot that marks a named point.

use serde::{Deserialize, Serialize};

use crate::geom::{Aabb, Point};
use crate::layers::LayerId;

use super::instance_name::set_instance_name;
use super::traits::{set_pos, Geometry, HitTest};
use crate::properties::{apply_layer, read_layer, PropField, PropFieldValue, PropSource};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Pin {
    pub pos: Point,
    pub layer: LayerId,
    /// Name the user gave this pin (`NM` line). Empty when it has none.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub instance_name: String,
}

impl Geometry for Pin {
    fn layer(&self) -> LayerId {
        self.layer
    }
    fn set_layer(&mut self, layer: LayerId) {
        self.layer = layer;
    }
    fn aabb(&self) -> Aabb {
        Aabb {
            min: Point::new(self.pos.x - 1, self.pos.y - 1),
            max: Point::new(self.pos.x + 1, self.pos.y + 1),
        }
    }
    fn control_points(&self) -> Vec<Point> {
        vec![self.pos]
    }
    fn set_control_point(&mut self, index: usize, p: Point) {
        set_pos(&mut self.pos, index, p);
    }
    fn transform_points(&mut self, f: impl Fn(Point) -> Point) {
        self.pos = f(self.pos);
    }
}

impl HitTest for Pin {
    fn body_hit(&self, x: f64, y: f64, tol2: f64) -> bool {
        let r = crate::consts::PIN_RADIUS + tol2.sqrt();
        self.pos.dist_sq_xy(x, y) <= r * r
    }

    fn opaque_at(&self, x: f64, y: f64, _stroke_w: f64) -> bool {
        self.body_hit(x, y, 0.0)
    }

    fn paint_order(&self) -> u8 {
        2
    }
}

impl PropSource for Pin {
    fn fields() -> &'static [PropField] {
        &[PropField::InstanceName]
    }
    fn read(&self, field: PropField) -> Option<PropFieldValue> {
        match field {
            PropField::InstanceName => Some(PropFieldValue::String {
                value: self.instance_name.clone(),
            }),
            _ => read_layer(self.layer, field),
        }
    }
    fn apply(&mut self, field: PropField, value: &PropFieldValue) -> bool {
        match (field, value) {
            (PropField::InstanceName, PropFieldValue::String { value: v }) => {
                set_instance_name(&mut self.instance_name, v)
            }
            _ => apply_layer(&mut self.layer, field, value),
        }
    }
}
