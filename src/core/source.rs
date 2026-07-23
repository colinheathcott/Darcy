use crate::arena::{Arena, Handle};
use std::{
    borrow::Cow, debug_assert, fs, io, ops::{Index, Range}, path::{Path, PathBuf},
};

////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////
// MARK: Span
////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
/// A byte span of some source. Internally holds an a half open range with an inclusive lower bound `lo` and an
/// exclusive upper bound `hi`. Also stores a handle to it's source to prevent accessing bytes from the wrong file.
///
/// Stores offsets internally as `u32`. To access the bounds, either convert to range with `::as_range` or use the
/// `::hi` and `::lo` getters, which return the internal bounds as `usize` instead of `u32`.
///
/// **You should not need to access the bounds directly.** Use `::get_bytes` or `::as_range`.
pub struct Span {
    src: Handle<Source>,
    hi: u32,
    lo: u32,
}

impl Span {
    /// Creates a new span from a byte start and byte end.
    pub fn new(src: Handle<Source>, lo: usize, hi: usize) -> Self {
        Self {
            src,
            hi: hi as u32,
            lo: lo as u32,
        }
    }

    /// Creates a new span from a starting offset and byte length.
    pub fn from_len(src: Handle<Source>, lo: usize, len: usize) -> Self {
        let hi = lo + len;
        Self {
            src,
            hi: hi as u32,
            lo: lo as u32,
        }
    }

    /// Returns the length (in bytes) of this span.
    pub fn len(&self) -> usize {
        (self.hi as usize) - (self.lo as usize)
    }

    /// Returns this span as a half open range of `usize` (i.e.) `lo..hi`.
    pub fn as_range(&self) -> Range<usize> {
        (self.lo as usize)..(self.hi as usize)
    }

    /// Returns inclusive lower bound `lo` as `usize`.
    pub fn lo(&self) -> usize {
        self.lo as usize
    }

    /// Returns exclusive upper bound `hi` as `usize`.
    pub fn hi(&self) -> usize {
        self.hi as usize
    }

    /// Gets the bytes pointed to be this span. Will fail if the span is out of bounds. Requires `Sources` so that the
    /// spans internal `src` handle can access the actual `Source` object.
    pub fn bytes<'a>(&self, sources: &'a Sources) -> Option<&'a [u8]> {
        let source = &sources[self.src];
        if self.hi as usize > source.bytes.len() {
            return None;
        }
        Some(&source.bytes[self.as_range()])
    }

    /// Consumes two spans and returns the union of the two spans, using the smallest of the two start indexes, and the
    /// largest of the two end indexes.
    /// 
    /// Spans must be from the same file, but union does not exact any ordinal requirements on span.
    /// It simply uses the min/max or lo/hi.
    pub fn union(self, other: Span) -> Self {
        // Disallow unioning spans from different sources.
        debug_assert!(self.src == other.src);

        let lo = std::cmp::min(self.lo(), other.lo());
        let hi = std::cmp::max(self.hi(), other.hi());

        Span::new(self.src, lo, hi)
    }
}

/// Any object that has a `Span` should implement the `Spanning` trait. Allows the user to easily get the span regardless
/// of field visibility or object type.
pub trait Spanning {
    /// Returns the `Span` of the object.
    fn span(&self) -> Span;
}

impl Spanning for Span {
    fn span(&self) -> Span {
        *self
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////
// MARK: Source
////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////

/// Stores the data for a single translation unit, including it's file path and bytes. `Source`s are created by the
/// `Sources` struct only.
pub struct Source {
    bytes: Box<[u8]>,
    path: PathBuf,
}

impl Source {
    /// Creates a new source by reading the file at `file_path` into the sources's data.
    /// Errors if `fs::read_to_string` fails (e.g. file not found).
    fn from_file(file_path: &Path) -> io::Result<Self> {
        let file_data = fs::read_to_string(&file_path)?;
 
        let bytes = file_data.into_boxed_str().into_boxed_bytes();
        let path = file_path.to_path_buf();

        if bytes.contains(&0) {
            todo!("fatal: source contains stray 0x00")
        }

        Ok(Self { bytes, path })
    }

    /// Creates a new source using a string and a path. Does not read from a file.
    fn from_data(str: &'static str, path: &'static Path) -> Self {
        let bytes = str.to_string().into_boxed_str().into_boxed_bytes();
        let path = path.to_path_buf();
        Self { bytes, path }
    }

    /// Returns the source's bytes as a reference to the boxed byte slice `Box<[u8]>`.
    pub fn bytes(&self) -> &[u8] {
        &self.bytes
    }

    /// Returns the path of the source as a `Cow<'_, str>`. To obtain the string from inside, use `.as_ref()` to get a
    /// `&str` or `into_owned()` to get a `String`. We leave it to the caller to decide whether or not to allocate.
    pub fn path(&self) -> Cow<'_, str> {
        self.path.to_string_lossy()
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////
// MARK: Sources
////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////

#[derive(Default)]
/// Manages `Source` objects by creating them and passing out handles to the objects in the internal arena.
///
/// Retrieve `Source`s by indexing into this struct.
pub struct Sources {
    sources: Arena<Source>,
}

impl Sources {
    /// Creates a new source by reading the file into a string, then add the source to the map. Returns a handle to the
    /// source. Will error if `Source::from_file` fails, (e.g. file not found).
    pub fn new_source_from_file(&mut self, file_path: &str) -> io::Result<Handle<Source>> {
        let source = Source::from_file(Path::new(file_path))?;
        Ok(self.sources.push(source))
    }

    /// Creates a new source using a string and a path. Returns a handle to the source.
    pub fn new_source_from_data(
        &mut self,
        str: &'static str,
        path: &'static Path,
    ) -> Handle<Source> {
        let source = Source::from_data(str, path);
        self.sources.push(source)
    }
}

impl Index<Handle<Source>> for Sources {
    type Output = Source;
    fn index(&self, index: Handle<Source>) -> &Self::Output {
        &self.sources[index]
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////
// MARK: Tests
////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////

/// A set of regression and unit tests to ensure these types behave as expected.
#[cfg(test)]
mod tests {
    use super::*;
    use std::{assert_eq, path::Path};

    #[test]
    /// Tests `Sources::new_source_from_file` and ensures that it
    ///     1. reads a file into memory
    ///     2. returns a valid handle into the source arena
    fn sources_from_file_path() {
        let mut sources = Sources::default();

        let file_path = "TestFile.txt";
        let src = sources.new_source_from_file(file_path);

        assert!(src.is_ok());
        let src = src.unwrap();

        assert_eq!(src.index_as_usize(), 0);

        if cfg!(target_os = "windows") {
            assert_eq!(sources[src].bytes(), b"Hello, world!\r\n");
        } else {
            assert_eq!(sources[src].bytes(), b"Hello, world!\n");
        }

        assert_eq!(sources[src].path().as_ref(), file_path);
    }

    #[test]
    /// Tests `Sources::new_source_from_file` returns an error when the file
    /// does not exist.
    fn sources_from_file_missing() {
        let mut sources = Sources::default();

        let src = sources.new_source_from_file("DefinitelyDoesNotExist.txt");

        assert!(src.is_err());
    }

    #[test]
    /// Tests `Sources::new_source_from_data` stores the supplied bytes and path.
    fn sources_from_data() {
        let mut sources = Sources::default();

        let src = sources.new_source_from_data("abcdef", Path::new("MemorySource.txt"));

        assert_eq!(src.index_as_usize(), 0);
        assert_eq!(sources[src].bytes(), b"abcdef");
        assert_eq!(sources[src].path().as_ref(), "MemorySource.txt");
    }

    #[test]
    /// Tests that multiple inserted sources receive unique handles.
    fn sources_multiple() {
        let mut sources = Sources::default();

        let a = sources.new_source_from_data("a", Path::new("a"));
        let b = sources.new_source_from_data("b", Path::new("b"));
        let c = sources.new_source_from_data("c", Path::new("c"));

        assert_eq!(a.index_as_usize(), 0);
        assert_eq!(b.index_as_usize(), 1);
        assert_eq!(c.index_as_usize(), 2);

        assert_eq!(sources[a].bytes(), b"a");
        assert_eq!(sources[b].bytes(), b"b");
        assert_eq!(sources[c].bytes(), b"c");
    }

    #[test]
    /// Tests construction of a span using explicit bounds.
    fn span_new() {
        let mut sources = Sources::default();
        let src = sources.new_source_from_data("", Path::new("test"));

        let span = Span::new(src, 3, 8);

        assert_eq!(span.lo(), 3);
        assert_eq!(span.hi(), 8);
        assert_eq!(span.len(), 5);
        assert_eq!(span.as_range(), 3..8);
    }

    #[test]
    /// Tests construction of a span using a starting offset and length.
    fn span_from_len() {
        let mut sources = Sources::default();
        let src = sources.new_source_from_data("", Path::new("test"));

        let span = Span::from_len(src, 10, 7);

        assert_eq!(span.lo(), 10);
        assert_eq!(span.hi(), 17);
        assert_eq!(span.len(), 7);
        assert_eq!(span.as_range(), 10..17);
    }

    #[test]
    /// Tests zero-length spans.
    fn span_zero_length() {
        let mut sources = Sources::default();
        let src = sources.new_source_from_data("", Path::new("test"));

        let span = Span::new(src, 5, 5);

        assert_eq!(span.len(), 0);
        assert_eq!(span.as_range(), 5..5);
    }

    #[test]
    /// Tests extracting bytes from the middle of a source.
    fn span_bytes() {
        let mut sources = Sources::default();
        let src = sources.new_source_from_data("abcdef", Path::new("test"));

        let span = Span::new(src, 2, 5);

        assert_eq!(span.bytes(&sources), Some(&b"cde"[..]));
    }

    #[test]
    /// Tests that out-of-bounds spans return `None`.
    fn span_bytes_out_of_bounds() {
        let mut sources = Sources::default();
        let src = sources.new_source_from_data("abc", Path::new("test"));

        let span = Span::new(src, 0, 4);

        assert_eq!(span.bytes(&sources), None);
    }

    #[test]
    /// Regression test for spans ending exactly at the end of the source.
    ///
    /// This should return the entire slice, not `None`.
    fn span_bytes_end_of_source() {
        let mut sources = Sources::default();
        let src = sources.new_source_from_data("abc", Path::new("test"));

        let span = Span::new(src, 0, 3);

        assert_eq!(span.bytes(&sources), Some(&b"abc"[..]));
    }

    #[test]
    /// Tests that `Span` correctly implements `Spanning`.
    fn spanning_trait() {
        let mut sources = Sources::default();
        let src = sources.new_source_from_data("", Path::new("test"));

        let span = Span::new(src, 1, 4);

        assert_eq!(span.span(), span);
    }
}
