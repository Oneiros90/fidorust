//! Moving or removing one item of a list, and what becomes of the indices into it.

/// Move the item at `from` so that it ends up at `to`.
pub(crate) fn move_item<T>(items: &mut Vec<T>, from: usize, to: usize) {
    let item = items.remove(from);
    items.insert(to, item);
}

/// Where the item at `index` is after [`move_item`].
pub(crate) fn index_after_move(index: usize, from: usize, to: usize) -> usize {
    if index == from {
        to
    } else if from < index && index <= to {
        index - 1
    } else if to <= index && index < from {
        index + 1
    } else {
        index
    }
}

/// Where the item at `index` is after the one at `removed` is gone. The removed one gives way to
/// what comes after it.
pub(crate) fn index_after_remove(index: usize, removed: usize) -> usize {
    if index > removed {
        index - 1
    } else {
        index
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn indices_follow_the_moved_items() {
        const N: usize = 5;
        for from in 0..N {
            for to in 0..N {
                let mut items: Vec<usize> = (0..N).collect();
                move_item(&mut items, from, to);
                for old in 0..N {
                    assert_eq!(items[index_after_move(old, from, to)], old, "{from}→{to}");
                }
            }
        }
    }

    #[test]
    fn indices_follow_the_items_left() {
        for removed in 0..4 {
            let mut items = vec![0, 1, 2, 3];
            items.remove(removed);
            for old in (0..4).filter(|&i| i != removed) {
                assert_eq!(items[index_after_remove(old, removed)], old);
            }
        }
        assert_eq!(index_after_remove(2, 2), 2);
    }
}
