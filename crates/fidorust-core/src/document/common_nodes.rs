//! Groups of component names that are one electrical node.

use super::Document;

impl Document {
    /// Index of the group that contains every name in `keys`, if they already share one node.
    pub fn common_node_group_of(&self, keys: &[String]) -> Option<usize> {
        let first = keys.first()?;
        let index = self
            .common_node_groups
            .iter()
            .position(|group| group.contains(first))?;
        let group = &self.common_node_groups[index];
        keys.iter().all(|key| group.contains(key)).then_some(index)
    }

    /// Make one node of `names` and of every group that has one of them.
    pub fn merge_common_node_keys(&mut self, names: &[String]) {
        let is_hit = |group: &Vec<String>| group.iter().any(|key| names.contains(key));
        let at = self.common_node_groups.iter().position(is_hit);
        let mut merged: Vec<String> = Vec::new();
        let mut add = |key: String| {
            if !key.is_empty() && !merged.contains(&key) {
                merged.push(key);
            }
        };
        let (hit, others): (Vec<_>, Vec<_>) = std::mem::take(&mut self.common_node_groups)
            .into_iter()
            .partition(is_hit);
        // The first group grows by the others from the last one, then by the new names.
        let mut hit = hit.into_iter();
        let first = hit.next().into_iter();
        first.chain(hit.rev()).flatten().for_each(&mut add);
        names.iter().cloned().for_each(&mut add);
        self.common_node_groups = others;
        if !merged.is_empty() {
            let at = at.unwrap_or(self.common_node_groups.len());
            self.common_node_groups.insert(at, merged);
        }
    }

    /// `new_name` tells the names that change.
    pub(super) fn rename_common_node_keys<'a>(
        &mut self,
        new_name: impl Fn(&str) -> Option<&'a str>,
    ) {
        for mut group in std::mem::take(&mut self.common_node_groups) {
            for key in &mut group {
                if let Some(name) = new_name(key) {
                    *key = name.to_string();
                }
            }
            self.merge_common_node_keys(&group);
        }
    }

    pub fn remove_common_node_keys(&mut self, names: &[String]) {
        let is_removed = |key: &String| names.iter().any(|name| name.eq_ignore_ascii_case(key));
        for group in &mut self.common_node_groups {
            group.retain(|key| !is_removed(key));
        }
        self.common_node_groups.retain(|group| !group.is_empty());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn keys(names: &str) -> Vec<String> {
        names.split_whitespace().map(str::to_string).collect()
    }

    fn doc(groups: &[&str]) -> Document {
        Document {
            common_node_groups: groups.iter().map(|g| keys(g)).collect(),
            ..Document::default()
        }
    }

    #[test]
    fn merge_joins_every_overlapping_group() {
        let mut d = doc(&["z", "a b", "y", "c d", "e"]);
        d.merge_common_node_keys(&keys("b x c e x"));
        assert_eq!(
            d.common_node_groups,
            doc(&["z", "a b e c d x", "y"]).common_node_groups
        );
        d.merge_common_node_keys(&keys("n m"));
        assert_eq!(d.common_node_groups[3], keys("n m"));
        d.merge_common_node_keys(&[String::new()]);
        assert_eq!(d.common_node_groups.len(), 4);
    }

    #[test]
    fn group_must_have_every_key() {
        let d = doc(&["a b", "c"]);
        assert_eq!(d.common_node_group_of(&keys("b a")), Some(0));
        assert_eq!(d.common_node_group_of(&keys("a c")), None);
        assert_eq!(d.common_node_group_of(&keys("q")), None);
        assert_eq!(d.common_node_group_of(&[]), None);
    }

    #[test]
    fn renamed_keys_keep_their_node() {
        let mut d = doc(&["a b", "c", "z"]);
        d.rename_common_node_keys(|key| (key == "b" || key == "c").then_some("x"));
        assert_eq!(d.common_node_groups, doc(&["a x", "z"]).common_node_groups);
    }

    #[test]
    fn removing_the_last_name_removes_the_group() {
        let mut d = doc(&["a b", "c"]);
        d.remove_common_node_keys(&keys("a c"));
        assert_eq!(d.common_node_groups, doc(&["b"]).common_node_groups);
    }
}
