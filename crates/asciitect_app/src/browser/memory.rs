//! An allocator that tells when a request is refused, whichever allocator does the work. The
//! browser build puts it in front of the system allocator (see `web_browser.rs`): a refusal is
//! the one sign that the page ran out of memory, and the page is told at once.
//!
//! A refusal is not always fatal. Code that asks with `try_reserve` handles it and goes on,
//! while code that does not ends in the standard library's allocation-error handler, which
//! aborts. The allocator therefore only notes the refusal; it is a trap of the program that
//! decides what the person sees. Compiled everywhere so that the desktop tests can try it.

use std::alloc::{GlobalAlloc, Layout};

/// An allocator that hands every request to `inner` and calls `on_refusal` whenever `inner`
/// refuses one, that is to say returns a null pointer. The refusal itself is passed on as it
/// is.
///
/// `on_refusal` runs inside the allocator, possibly while memory is already short: it must not
/// allocate, nor take a lock that an allocation can hold, or the refusal that calls it would
/// never end.
pub struct Announcing<A> {
    inner: A,
    on_refusal: fn(),
}

impl<A> Announcing<A> {
    /// Wraps `inner`; `on_refusal` is called after each request that `inner` refused.
    pub const fn new(inner: A, on_refusal: fn()) -> Self {
        Self { inner, on_refusal }
    }

    /// Passes a result through, announcing it first when it is a refusal.
    fn announce_if_refused(&self, pointer: *mut u8) -> *mut u8 {
        if pointer.is_null() {
            (self.on_refusal)();
        }
        pointer
    }
}

// SAFETY: every method hands its arguments, unchanged, to the same method of `inner`, and
// returns what `inner` returned; the contract of `GlobalAlloc` is therefore the one of `inner`.
// The only addition is the call to `on_refusal` after a null result, which touches neither the
// block nor the layout.
unsafe impl<A: GlobalAlloc> GlobalAlloc for Announcing<A> {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        // SAFETY: the caller upholds the contract of `GlobalAlloc::alloc` for `layout`.
        self.announce_if_refused(unsafe { self.inner.alloc(layout) })
    }

    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        // SAFETY: the caller upholds the contract of `GlobalAlloc::alloc_zeroed` for `layout`.
        self.announce_if_refused(unsafe { self.inner.alloc_zeroed(layout) })
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        // SAFETY: the caller upholds the contract of `GlobalAlloc::dealloc`: `ptr` was
        // allocated by this allocator, so by `inner`, with `layout`.
        unsafe { self.inner.dealloc(ptr, layout) }
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        // SAFETY: the caller upholds the contract of `GlobalAlloc::realloc`: `ptr` was allocated
        // by this allocator, so by `inner`, with `layout`, and `new_size` is valid for it.
        self.announce_if_refused(unsafe { self.inner.realloc(ptr, layout, new_size) })
    }
}

#[cfg(test)]
mod tests {
    use std::alloc::{GlobalAlloc, Layout, System};
    use std::ptr::null_mut;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::{Mutex, MutexGuard, PoisonError};

    use super::Announcing;

    /// The biggest request the stand-in allocator grants, in bytes.
    const CAP: usize = 1024 * 1024;
    const TWO_MIB: usize = 2 * CAP;

    /// An allocator that refuses a request above `CAP` and serves the rest by `System`.
    struct Capped;

    // SAFETY: every granted request is served by `System` with the layout it was given, and a
    // refusal returns null without touching anything, as `GlobalAlloc` allows.
    unsafe impl GlobalAlloc for Capped {
        unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
            if layout.size() > CAP {
                return null_mut();
            }
            // SAFETY: the caller upholds the contract of `GlobalAlloc::alloc`.
            unsafe { System.alloc(layout) }
        }

        unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
            // SAFETY: the caller upholds the contract of `GlobalAlloc::dealloc`, and the block
            // came from `System` (see `alloc`).
            unsafe { System.dealloc(ptr, layout) }
        }
    }

    /// How many times the announcement was made. `on_refusal` is a plain function, so the count is
    /// shared by the tests, which therefore run one at a time (see `one_at_a_time`).
    static REFUSALS: AtomicUsize = AtomicUsize::new(0);
    static ONE_AT_A_TIME: Mutex<()> = Mutex::new(());

    fn note_refusal() {
        REFUSALS.fetch_add(1, Ordering::SeqCst);
    }

    fn refusals() -> usize {
        REFUSALS.load(Ordering::SeqCst)
    }

    fn one_at_a_time() -> MutexGuard<'static, ()> {
        ONE_AT_A_TIME.lock().unwrap_or_else(PoisonError::into_inner)
    }

    static ALLOCATOR: Announcing<Capped> = Announcing::new(Capped, note_refusal);

    fn layout(size: usize) -> Layout {
        Layout::from_size_align(size, 8).unwrap()
    }

    #[test]
    fn a_refused_allocation_is_announced_and_stays_null() {
        let _alone = one_at_a_time();
        let before = refusals();
        // SAFETY: the layout has a non-zero size; the null result is not dereferenced.
        let block = unsafe { ALLOCATOR.alloc(layout(TWO_MIB)) };
        assert!(block.is_null(), "the refusal is passed on as it is");
        assert_eq!(refusals(), before + 1);
    }

    #[test]
    fn a_granted_allocation_announces_nothing() {
        let _alone = one_at_a_time();
        let before = refusals();
        // SAFETY: the layout has a non-zero size; the block is written inside its 64 bytes, then
        // handed back with the layout it was allocated with.
        unsafe {
            let block = ALLOCATOR.alloc(layout(64));
            assert!(!block.is_null());
            block.write_bytes(0xAB, 64);
            ALLOCATOR.dealloc(block, layout(64));
        }
        assert_eq!(refusals(), before);
    }

    #[test]
    fn a_refused_growth_is_announced() {
        let _alone = one_at_a_time();
        let before = refusals();
        // SAFETY: the block is allocated with `layout(64)`, written and read inside its 64 bytes,
        // grown with that same layout, and handed back with it since the growth is refused
        // (a refused `realloc` leaves the old block valid).
        unsafe {
            let block = ALLOCATOR.alloc(layout(64));
            assert!(!block.is_null());
            block.write_bytes(0xAB, 64);
            let grown = ALLOCATOR.realloc(block, layout(64), TWO_MIB);
            assert!(grown.is_null(), "the refusal is passed on as it is");
            assert_eq!(refusals(), before + 1);
            assert_eq!(*block.add(63), 0xAB, "the old block is still valid");
            ALLOCATOR.dealloc(block, layout(64));
        }
    }

    #[test]
    fn a_granted_growth_announces_nothing_and_keeps_the_content() {
        let _alone = one_at_a_time();
        let before = refusals();
        // SAFETY: the block is allocated with `layout(64)`, grown with that layout, read inside
        // its first 64 bytes, and handed back with the layout of its new size.
        unsafe {
            let block = ALLOCATOR.alloc(layout(64));
            assert!(!block.is_null());
            block.write_bytes(0xAB, 64);
            let grown = ALLOCATOR.realloc(block, layout(64), 4096);
            assert!(!grown.is_null());
            assert_eq!(*grown.add(63), 0xAB);
            ALLOCATOR.dealloc(grown, layout(4096));
        }
        assert_eq!(refusals(), before);
    }

    #[test]
    fn a_refused_zeroed_allocation_is_announced() {
        let _alone = one_at_a_time();
        let before = refusals();
        // SAFETY: the layout has a non-zero size; the null result is not dereferenced.
        let block = unsafe { ALLOCATOR.alloc_zeroed(layout(TWO_MIB)) };
        assert!(block.is_null(), "the refusal is passed on as it is");
        assert_eq!(refusals(), before + 1);
    }

    #[test]
    fn a_granted_zeroed_allocation_is_zeroed_and_announces_nothing() {
        let _alone = one_at_a_time();
        let before = refusals();
        // SAFETY: the layout has a non-zero size; the block is read inside its 64 bytes, then
        // handed back with the layout it was allocated with.
        unsafe {
            let block = ALLOCATOR.alloc_zeroed(layout(64));
            assert!(!block.is_null());
            assert!((0..64).all(|offset| *block.add(offset) == 0));
            ALLOCATOR.dealloc(block, layout(64));
        }
        assert_eq!(refusals(), before);
    }
}
