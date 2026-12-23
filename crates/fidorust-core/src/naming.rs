//! Names that must not repeat.

/// `base`, or the first of `base 2`, `base 3`, … that is not taken.
pub(crate) fn unique_name(base: &str, taken: impl Fn(&str) -> bool) -> String {
    if !taken(base) {
        return base.to_string();
    }
    (2u32..)
        .map(|n| format!("{base} {n}"))
        .find(|name| !taken(name))
        .expect("fewer things than names")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_start_from_two() {
        let taken = |used: &'static [&str]| move |name: &str| used.contains(&name);
        assert_eq!(unique_name("a", taken(&[])), "a");
        assert_eq!(unique_name("a", taken(&["a"])), "a 2");
        assert_eq!(unique_name("a", taken(&["a", "a 2", "a 4"])), "a 3");
    }
}
