//! What the arrays of nodes share (the tree's and the layout's): which free slot the next
//! node takes, and how an array grows.

/// The last of `free`, which is put in falling order first when `loose` of its slots came
/// free since it last was: the lowest slots are then taken first, and the nodes made next
/// are side by side in the order they are made, whatever order the ones before them left in:
/// a pass that walks them reads memory in order. An eighth of the free slots at least (and
/// 256) must have come free, so the sorting is a few steps a slot freed, and a few nodes
/// that come and go every frame sort nothing.
pub fn take_low(free: &mut Vec<u32>, loose: &mut usize) -> Option<u32> {
    if *loose >= (free.len() / 8).max(256) {
        free.sort_unstable_by(|a, b| b.cmp(a));
        *loose = 0;
    }
    free.pop()
}

/// Pushes onto an array that grows by a quarter once it is large, where a `Vec` doubles: the
/// nodes of an app are a few hundred bytes each, and 45,000 of them then keep room for
/// 48,000, not for 65,000.
pub fn push_close<T>(items: &mut Vec<T>, item: T) {
    if items.len() == items.capacity() && items.len() >= 1024 {
        items.reserve_exact(items.len() / 4);
    }
    items.push(item);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_lowest_slots_are_taken_first_once_many_came_free() {
        let (mut free, mut loose) = ((0..1000u32).map(|n| n * 7 % 1000).collect::<Vec<_>>(), 1000);
        let taken: Vec<u32> = (0..5).filter_map(|_| take_low(&mut free, &mut loose)).collect();
        assert_eq!((taken, loose), (vec![0, 1, 2, 3, 4], 0));
        free.push(2); // a few that come free are taken as they come
        loose += 1;
        assert_eq!(take_low(&mut free, &mut loose), Some(2));
    }

    #[test]
    fn a_large_array_grows_by_a_quarter() {
        let mut items = Vec::new();
        (0..5000u32).for_each(|n| push_close(&mut items, n));
        assert!(items.capacity() <= 5000 * 5 / 4, "{}", items.capacity());
        assert_eq!(items.iter().sum::<u32>(), 4999 * 5000 / 2);
    }
}
