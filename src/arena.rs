use std::{
    fmt::Debug,
    marker::PhantomData,
    num::NonZeroU32,
    ops::{Index, IndexMut},
    write,
};

////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////
// MARK: Arena
////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////

#[derive(Debug)]
/// An arena for allocating items of type `T`. Indexed by `Handle<T>`.
/// These arenas are the only thing capable of producing `Handle<T>` values.
///
/// This arena guarantees that all handles are valid for the lifetime of the arena, since this arena is append only.
pub struct Arena<T> {
    items: Vec<T>,
}

impl<T> Arena<T> {
    /// Creates a new `Arena` with the given initial capacity.
    pub fn with_capacity(capacity: usize) -> Self {
        Self {
            items: Vec::with_capacity(capacity),
        }
    }

    /// Allocates a new item in the arena and returns a handle to it.
    pub fn push(&mut self, value: T) -> Handle<T> {
        let handle = Handle::new(self.items.len());
        self.items.push(value);
        handle
    }
}

impl<T> Default for Arena<T> {
    fn default() -> Self {
        Self { items: Vec::new() }
    }
}

impl<T> Index<Handle<T>> for Arena<T> {
    type Output = T;
    fn index(&self, h: Handle<T>) -> &T {
        &self.items[h.index()]
    }
}

impl<T> IndexMut<Handle<T>> for Arena<T> {
    fn index_mut(&mut self, h: Handle<T>) -> &mut T {
        &mut self.items[h.index()]
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////
// MARK: Handle
////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////

/// Used to point to some element of `T` in an arena while maintaining type safety.
/// Preferred to lugging around `usize` or semantically unsafe `usize` aliases.
///
/// Handle also implements a "store short, index long" strategy for efficient memory usage --
/// the index is stored in a `NonZeroU32` and uses `+1` and `-1` internally to convert to/from indexes.
pub struct Handle<T> {
    /// index of the item in the arena.
    idx: NonZeroU32,
    _pd: PhantomData<fn() -> T>,
}

impl<T> Handle<T> {
    /// Creates a new handle from the specified index.
    fn new(idx: usize) -> Self {
        let idx: u32 = idx.try_into().expect("arena index exceeds u32::MAX");
        Self {
            idx: NonZeroU32::new(idx + 1).expect("arena index too large"),
            _pd: PhantomData,
        }
    }

    #[cfg(test)]
    pub fn test_new(idx: usize) -> Self {
        Self::new(idx)
    }

    fn index(&self) -> usize {
        (self.idx.get() - 1) as usize
    }
}

// Simplifies the debugged layout of handle to fit on one line and remove the phantom data from being printed.
impl<T> Debug for Handle<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Handle({})", self.idx)
    }
}

// Simplifies the equality operation to only match the index instead of the index and phantom data.
// Comparing handles of the same type T is already guaranteed through generics.
impl<T> PartialEq for Handle<T> {
    fn eq(&self, other: &Self) -> bool {
        self.idx == other.idx
    }
}

// Allows handles to be hashed.
impl<T> std::hash::Hash for Handle<T> {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.idx.hash(state);
    }
}

// These have to be manually derived, otherwise the compiler will expect the underlying type T to
// implement these as well (which most of the time they can't, and more importantly, don't need to).

impl<T> Eq for Handle<T> {}
impl<T> Copy for Handle<T> {}

impl<T> Clone for Handle<T> {
    fn clone(&self) -> Self {
        *self
    }
}

#[cfg(test)]
impl<T> Handle<T> {
    /// **Test Only**
    ///
    /// Returns the handle's index as `usize`.
    pub fn index_as_usize(&self) -> usize {
        (self.idx.get() - 1) as usize
    }

    /// **Test Only**
    ///
    /// Returns the handle's index as `u32`.
    pub fn index_as_u32(&self) -> u32 {
        (self.idx.get() - 1) as u32
    }
}
