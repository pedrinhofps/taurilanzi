//! Every dock model the app drives.

use std::sync::LazyLock;

use super::model::DeviceModel;
use super::ulanzi;

static MODELS: LazyLock<Vec<DeviceModel>> =
    LazyLock::new(|| vec![ulanzi::models::d200(), ulanzi::models::d200x()]);

/// The model every configuration had before the app knew of others.
pub const FIRST_MODEL: &str = "ulanzi.d200";
pub const D200X_MODEL: &str = "ulanzi.d200x";

pub fn models() -> &'static [DeviceModel] {
    &MODELS
}

pub fn model(id: &str) -> Option<&'static DeviceModel> {
    MODELS.iter().find(|m| m.id == id)
}

/// The model a USB device is, by the exact identity of one of its variants.
pub fn matching(vendor_id: u16, product_id: u16, interface: i32) -> Option<&'static DeviceModel> {
    MODELS
        .iter()
        .find(|m| m.matches(vendor_id, product_id, interface))
}

/// Both layouts can belong to the same physical unit.
pub fn identity_model(id: &str) -> &str {
    if id == D200X_MODEL { FIRST_MODEL } else { id }
}

pub(super) fn reported_model(default: &'static DeviceModel, label: &str) -> &'static DeviceModel {
    if default.id == FIRST_MODEL
        && (label.trim().eq_ignore_ascii_case("D200X")
            || label.trim().eq_ignore_ascii_case("Ulanzi D200X"))
    {
        return model(D200X_MODEL).expect("D200X model");
    }
    default
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;

    #[test]
    fn ids_and_usb_identities_are_unique() {
        let mut ids = HashSet::new();
        let mut usb = HashSet::new();
        for model in models() {
            assert!(ids.insert(model.id), "{} twice", model.id);
            for variant in &model.variants {
                let at = (
                    variant.usb.vendor_id,
                    variant.usb.product_id,
                    variant.usb.interface,
                );
                if model.id == "ulanzi.d200" {
                    assert!(usb.insert(at), "{at:?} duplicates default match");
                }
            }
        }
        assert!(model(FIRST_MODEL).is_some());
        assert_eq!(matching(0x2207, 0x0019, 0).unwrap().id, "ulanzi.d200");
    }

    #[test]
    fn shared_usb_id_and_a_generic_label_leave_the_model_ambiguous() {
        let initial = matching(0x2207, 0x0019, 0).unwrap();
        for label in ["D200", "ulanzi", "SSD210V100", ""] {
            assert_eq!(reported_model(initial, label).id, FIRST_MODEL);
        }
        assert_eq!(reported_model(initial, "D200X").id, D200X_MODEL);
        assert_eq!(reported_model(initial, "Ulanzi D200X").id, D200X_MODEL);
        assert!(matching(0x18d1, 0xd002, 0).is_none());
    }

    #[test]
    fn controls_fit_their_panel_and_grid() {
        for model in models() {
            let mut indexes = HashSet::new();
            for control in &model.controls {
                assert!(indexes.insert(control.index), "{}: index twice", model.id);
                let b = control.bounds;
                assert!(b.x + b.width <= model.panel.width, "{}: {b:?}", model.id);
                assert!(b.y + b.height <= model.panel.height, "{}: {b:?}", model.id);
                let c = control.cell;
                assert!(
                    c.column + c.column_span <= model.columns,
                    "{}: {c:?}",
                    model.id
                );
                assert!(c.row + c.row_span <= model.rows, "{}: {c:?}", model.id);
            }
        }
    }
}
