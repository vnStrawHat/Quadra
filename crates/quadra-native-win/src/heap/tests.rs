//! The heap's blocks: their classes, and that no block is two owners' at once.

use super::*;

#[test]
fn a_class_holds_its_sizes_and_wastes_under_a_quarter() {
    let mut last = (0, 0);
    for size in 1..=LARGEST {
        let (index, block) = class(size);
        assert!(index < CLASSES && block >= size && block % 16 == 0, "{size}: {index}, {block}");
        assert!(size <= 16 || block - size < size / 4 + 16, "{size} in {block}");
        assert!(index == last.0 && block == last.1 || index == last.0 + 1 && block > last.1 || size == 1);
        last = (index, block);
    }
    assert_eq!(last, (CLASSES - 1, LARGEST));
}

/// Threads that allocate, grow, check what they wrote and free, some holding thousands of
/// blocks and dropping them all (pages fill, empty, are spare and are given back): no
/// block is two owners' at once.
#[test]
fn blocks_keep_what_was_written_across_threads() {
    let threads: Vec<_> = (0..4u8)
        .map(|mark| {
            std::thread::spawn(move || {
                let mut held: Vec<(*mut u8, Layout)> = Vec::new();
                let keep = if mark % 2 == 0 { 64 } else { 6000 };
                for round in 0..40_000usize {
                    let size = 1 + (round * 37 + mark as usize * 101) % 6000;
                    let layout = Layout::from_size_align(size, 1 << (round % 6)).unwrap();
                    // SAFETY: blocks of this heap, used within their sizes and freed once.
                    unsafe {
                        let mut block = Heap.alloc(layout);
                        block.write_bytes(mark, size);
                        let grown = size + round % 300;
                        block = Heap.realloc(block, layout, grown);
                        assert!((0..size).all(|at| block.add(at).read() == mark));
                        block.write_bytes(mark, grown);
                        held.push((block, Layout::from_size_align(grown, layout.align()).unwrap()));
                        let drop_all = held.len() > keep && round % 7 == 0 && keep > 64;
                        while held.len() > keep || (drop_all && !held.is_empty()) {
                            let (old, layout) = held.swap_remove(round % held.len());
                            assert!((0..layout.size()).all(|at| old.add(at).read() == mark));
                            Heap.dealloc(old, layout);
                        }
                    }
                }
                for (block, layout) in held {
                    // SAFETY: as above.
                    unsafe { Heap.dealloc(block, layout) };
                }
            })
        })
        .collect();
    threads.into_iter().for_each(|thread| thread.join().unwrap());
    with(|state| {
        state.trim(u64::MAX);
        assert!(state.spares <= SPARE, "the pages that emptied long ago are the system's again");
    });
}
