//! The heap of an app (specs/14, "The heap"). A UI makes and drops small blocks by the
//! thousand (a row of a list is some hundred), and what they cost is less the instructions of
//! an allocator than where its blocks are: so a block comes from a page of 64 KB that holds
//! one size only, a page is filled before the next is begun, and a block that is freed is
//! the next one its page hands out. What is made together is then together in memory, and
//! what is dropped together gives whole pages back. Larger blocks are the system's.

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::UnsafeCell;
use std::ptr::null_mut;
use std::sync::atomic::{AtomicBool, Ordering};

use windows::Win32::System::Memory::{
    MEM_COMMIT, MEM_RELEASE, MEM_RESERVE, PAGE_READWRITE, VirtualAlloc, VirtualFree,
};
use windows::Win32::System::SystemInformation::GetTickCount64;

/// Blocks above this size, or aligned above `ALIGN`, are the system's.
const LARGEST: usize = 4096;
const ALIGN: usize = 16;
/// Sixteen bytes apart up to 128, then four classes a doubling.
const CLASSES: usize = 28;
/// The system gives memory at addresses that are multiples of this: the page of a block is
/// the block's address without its low bits.
const PAGE: usize = 1 << 16;
const HEADER: u32 = 64;
/// Empty pages are kept for the next blocks: these many for good, the others for this long
/// after they emptied (what a UI drops it often makes again at once: a filter set and
/// cleared, a page left and come back to). Then they are the system's again.
const SPARE: usize = 16;
const KEPT_MS: u64 = 4000;

/// The global allocator of a Quadra app: `#[global_allocator] static HEAP: Heap = Heap;`.
pub struct Heap;

/// The head of a page. A page with room is in its class's list; a full one is in none.
#[repr(C)]
struct Page {
    next: *mut Page,
    prev: *mut Page,
    /// The blocks of the page that were freed, each holding the next.
    free: *mut u8,
    /// Where the part no block was cut from begins.
    bump: u32,
    used: u32,
    class: u32,
    listed: bool,
    /// When it emptied, a spare page: the system's count of milliseconds.
    emptied: u64,
}

struct State {
    room: [*mut Page; CLASSES],
    /// The empty pages, the one that emptied last first, and the last of them.
    spare: *mut Page,
    oldest: *mut Page,
    spares: usize,
    gives: usize,
}

struct Shared {
    locked: AtomicBool,
    state: UnsafeCell<State>,
}

// SAFETY: `state` is reached only through `with`, which holds `locked`.
unsafe impl Sync for Shared {}

static SHARED: Shared = Shared {
    locked: AtomicBool::new(false),
    state: UnsafeCell::new(State {
        room: [null_mut(); CLASSES],
        spare: null_mut(),
        oldest: null_mut(),
        spares: 0,
        gives: 0,
    }),
};

/// The class of a size and the size of its blocks.
fn class(size: usize) -> (usize, usize) {
    if size <= 128 {
        let steps = size.max(1).div_ceil(16);
        return (steps - 1, steps * 16);
    }
    let last = size - 1;
    let top = (usize::BITS - 1 - last.leading_zeros()) as usize;
    let shift = top - 2;
    let quarter = (last >> shift) + 1; // 5 to 8 quarters of two to the `top`
    (8 + (top - 7) * 4 + quarter - 5, quarter << shift)
}

fn small(size: usize, align: usize) -> bool {
    size <= LARGEST && align <= ALIGN
}

fn with<R>(run: impl FnOnce(&mut State) -> R) -> R {
    // ponytail: one lock for every thread, held for a few instructions; a cache a thread
    // if an app's other threads ever allocate as much as its window's does.
    let mut spins = 0u32;
    while SHARED.locked.swap(true, Ordering::Acquire) {
        spins += 1;
        if spins.is_multiple_of(64) {
            std::thread::yield_now();
        }
        std::hint::spin_loop();
    }
    // SAFETY: the lock is held, so this is the only reference to the state.
    let out = run(unsafe { &mut *SHARED.state.get() });
    SHARED.locked.store(false, Ordering::Release);
    out
}

impl State {
    /// A block of the class, from the first of its pages with room.
    fn take(&mut self, index: usize, size: usize) -> *mut u8 {
        // SAFETY: every page in a list is a live page of `PAGE` bytes this heap got from
        // the system, with its header at its start; the lock is held.
        unsafe {
            let mut page = self.room[index];
            if page.is_null() {
                page = self.spare;
                if page.is_null() {
                    page = VirtualAlloc(None, PAGE, MEM_RESERVE | MEM_COMMIT, PAGE_READWRITE).cast();
                    if page.is_null() {
                        return null_mut();
                    }
                } else {
                    self.unspare(page);
                }
                let (class, none) = (index as u32, null_mut());
                page.write(Page {
                    next: none,
                    prev: none,
                    free: null_mut(),
                    bump: HEADER,
                    used: 0,
                    class,
                    listed: true,
                    emptied: 0,
                });
                self.room[index] = page;
            }
            let p = &mut *page;
            let block = if p.free.is_null() {
                p.bump += size as u32;
                page.cast::<u8>().add(p.bump as usize - size)
            } else {
                let block = p.free;
                p.free = block.cast::<*mut u8>().read();
                // The list runs through blocks freed a while ago, out of the cache: the next
                // one is asked for now, to be there when it is wanted. A prefetch reads
                // nothing and faults on no address.
                #[cfg(target_arch = "x86_64")]
                std::arch::x86_64::_mm_prefetch::<{ std::arch::x86_64::_MM_HINT_T0 }>(p.free.cast());
                block
            };
            p.used += 1;
            if p.free.is_null() && p.bump as usize + size > PAGE {
                // Full, and the first of the list: it leaves it.
                self.room[index] = p.next;
                if !p.next.is_null() {
                    (*p.next).prev = null_mut();
                }
                (p.next, p.listed) = (null_mut(), false);
            }
            block
        }
    }

    /// Gives a block back to its page; a page with no block left, when its class has
    /// another with room, is spare.
    fn give(&mut self, block: *mut u8) {
        // SAFETY: the block is one `take` gave and nobody uses, so the 64 KB it is in begin
        // with its page's header; the lock is held.
        unsafe {
            let page = (block as usize & !(PAGE - 1)) as *mut Page;
            let p = &mut *page;
            block.cast::<*mut u8>().write(p.free);
            (p.free, p.used) = (block, p.used - 1);
            let index = p.class as usize;
            self.gives += 1;
            if self.gives.is_multiple_of(1024) {
                self.trim(GetTickCount64());
            }
            if !p.listed {
                // It was full. First in the list: what was just freed is used next.
                let head = self.room[index];
                (p.next, p.prev, p.listed) = (head, null_mut(), true);
                if !head.is_null() {
                    (*head).prev = page;
                }
                self.room[index] = page;
            }
            if p.used > 0 || (p.next.is_null() && p.prev.is_null()) {
                return;
            }
            if p.prev.is_null() {
                self.room[index] = p.next;
            } else {
                (*p.prev).next = p.next;
            }
            if !p.next.is_null() {
                (*p.next).prev = p.prev;
            }
            let now = GetTickCount64();
            (p.next, p.prev, p.emptied) = (self.spare, null_mut(), now);
            if self.spare.is_null() {
                self.oldest = page;
            } else {
                (*self.spare).prev = page;
            }
            (self.spare, self.spares) = (page, self.spares + 1);
            self.trim(now);
        }
    }

    /// Takes a page out of the spare ones.
    fn unspare(&mut self, page: *mut Page) {
        // SAFETY: as `take`; the page is in the list of spare pages.
        unsafe {
            let (next, prev) = ((*page).next, (*page).prev);
            *(if prev.is_null() { &mut self.spare } else { &mut (*prev).next }) = next;
            *(if next.is_null() { &mut self.oldest } else { &mut (*next).prev }) = prev;
            self.spares -= 1;
        }
    }

    /// Gives the system the spare pages that emptied long ago.
    // ponytail: looked at when a page empties and every 1024th block freed, so an app that
    // frees nothing at all keeps its spare pages; a timer of the app's loop, if that is seen.
    fn trim(&mut self, now: u64) {
        while self.spares > SPARE {
            let page = self.oldest;
            // SAFETY: as `take`; with spare pages there is an oldest, and nothing is in it.
            unsafe {
                if now.saturating_sub((*page).emptied) < KEPT_MS {
                    break;
                }
                self.unspare(page);
                // Nothing to do if the system refuses: the page is lost to this heap.
                _ = VirtualFree(page.cast(), 0, MEM_RELEASE);
            }
        }
    }
}

// SAFETY: a block is handed out once until it is freed: it comes off its page's list of
// freed blocks, or from the part of the page no block was cut from. A page's blocks are all
// of its class's size, a multiple of 16 at an address that is one, and at least the size
// asked for. Blocks that are not small go to the system's allocator both ways, told apart by
// the layout the caller gives back.
unsafe impl GlobalAlloc for Heap {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        if !small(layout.size(), layout.align()) {
            // SAFETY: the caller's layout, passed on.
            return unsafe { System.alloc(layout) };
        }
        let (index, size) = class(layout.size());
        with(|state| state.take(index, size))
    }

    unsafe fn dealloc(&self, block: *mut u8, layout: Layout) {
        if !small(layout.size(), layout.align()) {
            // SAFETY: it came from the system's allocator with this layout.
            return unsafe { System.dealloc(block, layout) };
        }
        with(|state| state.give(block));
    }

    unsafe fn realloc(&self, block: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        let (was, will) = (small(layout.size(), layout.align()), small(new_size, layout.align()));
        if !was && !will {
            // SAFETY: the system's block, with the caller's layout.
            return unsafe { System.realloc(block, layout, new_size) };
        }
        if was && will && class(layout.size()).1 == class(new_size).1 {
            return block;
        }
        // SAFETY: a new block of the new size, the bytes both hold copied, the old one freed.
        unsafe {
            let new = self.alloc(Layout::from_size_align_unchecked(new_size, layout.align()));
            if !new.is_null() {
                std::ptr::copy_nonoverlapping(block, new, layout.size().min(new_size));
                self.dealloc(block, layout);
            }
            new
        }
    }
}

#[cfg(test)]
mod tests;
