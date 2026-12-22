//! User-given names of component instances, pads and pins.

/// One trimmed line: the `.fcd` stores the name as the rest of an `NM` line.
pub fn clean_instance_name(raw: &str) -> String {
    raw.split(|c: char| c.is_whitespace() || c.is_control())
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

/// Returns whether the name changed.
pub(super) fn set_instance_name(slot: &mut String, raw: &str) -> bool {
    let name = clean_instance_name(raw);
    if *slot == name {
        return false;
    }
    *slot = name;
    true
}
