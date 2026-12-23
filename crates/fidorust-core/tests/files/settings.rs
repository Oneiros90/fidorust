//! `PS`, `PD` and `CN` lines.

use fidorust_core::{GridSettings, PadStyle};

use crate::{assert_roundtrip, read, write};

#[test]
fn files_without_settings_have_the_standard_ones() {
    let doc = read("LI 0 0 10 10\n");
    assert_eq!(doc.grid_settings(), GridSettings::default());
    let text = write(&doc);
    assert!(text.contains("PD LI 25\n"), "{text}");
    assert!(text.contains("PS 5 5 5 5 1 1 1\n"), "{text}");
}

#[test]
fn the_grid_of_a_sheet() {
    let doc = read("PS 10 8 4 2 0 0 0\n");
    assert_eq!(
        doc.grid_settings(),
        GridSettings {
            grid: 10,
            grid_y: 8,
            snap: 4,
            snap_y: 2,
            show_grid: false,
            snap_enable: false,
        }
    );
    assert!(!doc.hide_component_origin);
    assert!(assert_roundtrip(&doc).contains("PS 10 8 4 2 0 0 0\n"));
}

#[test]
fn missing_fields_keep_their_default_and_the_last_line_counts() {
    let doc = read("PS 10 10 2 2 0 0 0\nPS 8 99\n");
    let expected = GridSettings {
        grid: 8,
        grid_y: 40, // the widest there is
        ..GridSettings::default()
    };
    assert_eq!(doc.grid_settings(), expected);
}

#[test]
fn older_files_have_one_stroke_and_fill_for_every_shape() {
    let doc = read("PD LI 90\nPD RV 15 0\nPS 5 5 5 5 1 1 1 50 1\n");
    let defaults = &doc.defaults;
    assert_eq!(defaults.line_stroke_hundredths, 90, "PD counts more");
    assert_eq!(
        (defaults.rect.stroke_hundredths, defaults.rect.filled),
        (15, false)
    );

    let doc = read("PS 5 5 5 5 1 1 1 50 1\n");
    let text = assert_roundtrip(&doc);
    for line in [
        "PD LI 50",
        "PD BE 50",
        "PD RV 50 1",
        "PD BV 50 1",
        "PD EV 50 1",
        "PD PV 50 1",
    ] {
        assert!(text.contains(&format!("{line}\n")), "{line} in {text}");
    }
    assert!(text.contains("PS 5 5 5 5 1 1 1\n"), "{text}");
}

#[test]
fn defaults_of_each_tool() {
    let lines = "PD LI 40\nPD BE 80\nPD RV 10 1\nPD BV 12 1\nPD EV 20 0\nPD PV 30 1\n\
                 PD TY 6 5 3 Custom++Font\nPD PL 7\nPD PA 12 14 4 1\n";
    let doc = read(lines);
    assert!(assert_roundtrip(&doc).contains(lines));
    let defaults = &doc.defaults;
    assert_eq!(defaults.text.font, "Custom Font");
    assert_eq!(defaults.pad.style, PadStyle::Rectangular);
    assert!(defaults.board.filled && !defaults.ellipse.filled);
}

#[test]
fn unknown_tools_and_values_out_of_range_do_no_harm() {
    let doc = read("PD ZZ 1 2 3\nPD PL 0\nPD PA 0 -2 -1\nPD LI 9999\nPD\n");
    let defaults = &doc.defaults;
    assert_eq!(
        (defaults.track_width, defaults.line_stroke_hundredths),
        (1, 2000)
    );
    assert_eq!(
        (defaults.pad.dx, defaults.pad.dy, defaults.pad.hole),
        (1, 1, 0)
    );
}

#[test]
fn common_nodes() {
    let doc = read("CN 045\nCN project.PE |project.GND| project.PE\nCN 045\n");
    assert_eq!(
        doc.common_node_groups,
        [vec!["045"], vec!["project.PE", "project.GND"]]
    );
    let text = assert_roundtrip(&doc);
    let lines = "CN 045\nCN project.PE | project.GND\n";
    assert!(text.contains(lines), "{text}");
    assert!(!write(&read("LI 0 0 1 1\n")).contains("CN"));
}
