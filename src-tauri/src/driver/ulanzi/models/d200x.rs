use crate::driver::model::{Cell, Control, ControlKind, Rect};

use super::d200;

/// D200X shares the D200 USB identity. Select it explicitly when the physical dial base is used.
/// LCD geometry is inherited provisionally from D200; no D200X panel dimensions are asserted.
pub fn d200x() -> crate::driver::model::DeviceModel {
    let mut model = d200();
    model.id = "ulanzi.d200x";
    model.name = "Ulanzi D200X";
    model.variants[0].name = "D200X";
    model.plugins.ulanzi_model = Some("D200X");
    // Non-LCD controls are represented in the model but have no image area.
    for (index, kind) in (15..=16)
        .map(|i| (i, ControlKind::Button))
        .chain((17..=19).map(|i| (i, ControlKind::Encoder)))
    {
        model.controls.push(Control {
            index,
            kind,
            cell: Cell {
                row: 0,
                column: 0,
                row_span: 1,
                column_span: 1,
            },
            bounds: Rect {
                x: 0,
                y: 0,
                width: 0,
                height: 0,
            },
        });
    }
    model
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::driver::model::ControlKind;

    #[test]
    fn d200x_adds_only_non_lcd_physical_controls() {
        let model = d200x();
        assert_eq!(model.id, "ulanzi.d200x");
        for index in 0..=13 {
            assert!(matches!(
                model.control(index).unwrap().kind,
                ControlKind::Key { .. }
            ));
            assert!(model.image_size(index).is_some());
        }
        for index in 15..=16 {
            assert_eq!(model.control(index).unwrap().kind, ControlKind::Button);
            assert_eq!(model.image_size(index), None);
        }
        for index in 17..=19 {
            assert_eq!(model.control(index).unwrap().kind, ControlKind::Encoder);
            assert_eq!(model.image_size(index), None);
        }
        assert!(model.control(14).is_none());
    }

    #[test]
    fn d200_lcd_model_is_unchanged() {
        let d200 = super::super::d200();
        assert_eq!(d200.id, "ulanzi.d200");
        assert_eq!(d200.controls.len(), 14);
        assert!(
            d200.controls
                .iter()
                .all(|control| matches!(control.kind, ControlKind::Key { .. }))
        );
    }
}
