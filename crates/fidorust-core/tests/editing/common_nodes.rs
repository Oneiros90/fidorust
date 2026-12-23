//! Components whose pins are one node, as every ground symbol of a drawing.

use fidorust_core::Editor;

use crate::support::open;

const INSTANCES: &str = "MC 0 0 0 0 project.GND\nMC 9 0 0 0 project.PE\nMC 9 9 0 0 045\nPN 0 0";

fn groups(ed: &Editor) -> Vec<String> {
    let groups = ed.doc().common_node_groups.iter();
    groups.map(|names| names.join(" ")).collect()
}

fn toggle(ed: &mut Editor, selected: &[usize]) {
    ed.set_selected(selected.to_vec());
    assert!(ed.can_common_node());
    assert!(ed.toggle_common_nodes_for_selection());
}

#[test]
fn toggling_adds_and_removes() {
    let mut ed = open(INSTANCES);
    ed.set_selected(vec![2]);
    assert!(!ed.common_node_on());
    toggle(&mut ed, &[2]);
    assert!(ed.common_node_on());
    assert_eq!(groups(&ed), ["045"]);
    toggle(&mut ed, &[2]);
    assert!(!ed.common_node_on());
    assert!(groups(&ed).is_empty());
    ed.undo();
    assert_eq!(groups(&ed), ["045"]);
    ed.undo();
    assert!(groups(&ed).is_empty());
}

#[test]
fn different_components_are_joined_in_one_node() {
    let mut ed = open(INSTANCES);
    toggle(&mut ed, &[0]);
    ed.set_selected(vec![0, 1]);
    assert!(!ed.common_node_on(), "only one of them is in a group");
    toggle(&mut ed, &[0, 1]);
    assert!(ed.common_node_on());
    assert_eq!(groups(&ed), ["project.GND project.PE"]);
    toggle(&mut ed, &[0, 1]);
    assert!(groups(&ed).is_empty());
}

#[test]
fn only_components_have_common_nodes() {
    let mut ed = open(INSTANCES);
    ed.set_selected(vec![3]);
    assert!(!ed.can_common_node());
    assert!(!ed.toggle_common_nodes_for_selection());
    assert!(!ed.can_undo());
}

#[test]
fn the_menu_shows_short_names() {
    let mut ed = open(INSTANCES);
    ed.select_all();
    assert_eq!(ed.selected_common_node_names(), ["GND", "PE", "045"]);
    assert_eq!(ed.selected_component_count(), 3);
}

#[test]
fn renamed_components_stay_in_their_node() {
    let mut ed = open(
        "CN 045 | project.C01\nMC 0 0 0 0 project.C01\n[FIDOLIB project]\n[C01 A]\nLI 0 0 1 1\n",
    );
    assert!(ed.rename_component_key("project", "C01", "GND"));
    assert_eq!(groups(&ed), ["045 project.GND"]);
}
