// =============================================================================
// USES
// =============================================================================

// -----------------------------------------------------------------------------
use crate::Ident;
use crate::str::segmented::Segmented;
use crate::syntax::boundary::options::NoBoundaries;
use crate::syntax::boundary::{Boundary, Standard};
use crate::syntax::delimiter::AsciiFlatLine;
use crate::syntax::profile::{Mixed, Unicode};
use crate::syntax::segmentation::Grapheme;
use crate::syntax::{Delimiter, Profile};

// =============================================================================
// TYPE ALIASES
// =============================================================================

/// An iterator over the chunks and delimiters of a string-based identifier and
/// their positions.
///
/// This struct is created by calling [`chunked_segment_indices`] from the
/// [`str`] module.
///
/// [`str`]: crate::str
/// [`chunked_segment_indices`]: crate::str::chunked_segment_indices
pub type ChunkedSegmentIndices<'a> = crate::fragment::StrSegmentIndices<
    'a,
    Segmented<Standard<NoBoundaries>>,
    AsciiFlatLine,
    Grapheme,
>;

/// An iterator over the chunks and delimiters of a string-based identifier.
///
/// This struct is created by calling [`chunked_segments`] from the [`str`]
/// module.
///
/// [`str`]: crate::str
/// [`chunked_segments`]: crate::str::chunked_segments
pub type ChunkedSegments<'a> =
    crate::fragment::StrSegments<'a, Segmented<Standard<NoBoundaries>>, AsciiFlatLine, Grapheme>;

/// An iterator over the words and delimiters of a string-based identifier and
/// their positions.
///
/// This struct is created by calling [`segment_indices`] from the [`str`]
/// module.
///
/// [`str`]: crate::str
/// [`segment_indices`]: crate::str::segment_indices
pub type SegmentIndices<'a, B> =
    crate::fragment::StrSegmentIndices<'a, Segmented<B>, AsciiFlatLine, Grapheme>;

/// An iterator over the words and delimiters of a string-based identifier.
///
/// This struct is created by calling [`segments`] from the [`str`]
/// type.
///
/// [`str`]: crate::str
/// [`segments`]: crate::str::segments
pub type Segments<'a, B> = crate::fragment::StrSegments<'a, Segmented<B>, AsciiFlatLine, Grapheme>;

/// An iterator over the words of a string-based identifier and their positions.
///
/// This struct is created with the [`word_indices`] method from the [`str`]
/// module. See
///
/// Unlike other similar iterators, this one does not have the ability to access
/// the remaining underlying string data. Not because this is not possible, but
/// since the iterator skips sections of the underlying string it can be hard to
/// reason about these values.
///
/// [`word_indices`]: crate::str::word_indices
pub type WordIndices<'a, B> =
    crate::fragment::StrWordIndices<'a, Segmented<B>, AsciiFlatLine, Grapheme>;

/// An iterator over the words of a string-based identifier.
///
/// This struct is created with the [`words`] method from the [`str`] module.
///
/// Unlike other similar iterators, this one does not have the ability to access
/// the remaining underlying string data. Not because this is not possible, but
/// since the iterator skips sections of the underlying string it can be hard to
/// reason about these values.
///
/// [`words`]: crate::str::words
pub type Words<'a, B> = crate::fragment::StrWords<'a, Segmented<B>, AsciiFlatLine, Grapheme>;

// =============================================================================
// FUNCTIONS
// =============================================================================

// -----------------------------------------------------------------------------
#[inline]
pub(crate) fn is_valid_char(c: char) -> bool {
    Unicode::is_chunk_char(c) || AsciiFlatLine::is_chunk_delim(c)
}

// -----------------------------------------------------------------------------
#[inline(always)]
pub(crate) fn cast_as_ident(s: &str) -> &Ident<Standard, AsciiFlatLine, Mixed<Unicode>> {
    Ident::new_unchecked(s)
}

// -----------------------------------------------------------------------------
#[inline(always)]
pub(crate) fn cast_as_ident_with<B: Boundary>(s: &str) -> &Ident<B, AsciiFlatLine, Mixed<Unicode>> {
    Ident::new_unchecked(s)
}

/// Produces an iterator over the [`Segment`]s (chunks and delimiters) of a
/// string-based identifier, and their positions.
///
/// - The `Delimiter` variant is of type `char`.
/// - The `Chunk` variant is of type `&str`.
///
/// Usually, when breaking into segments, you want to also break chunk
/// boundaries. However, this iterator *will not* do that. It simply breaks
/// into broad segments and chunks.
///
/// If you want chunk boundaries to be broken, you should instead use the
/// [`segment_indices`] function.
///
/// [`Segment`]: crate::Segment
/// [`segment_indices`]: crate::str::segment_indices
///
/// # Examples
///
/// Basic Usage:
///
/// ```
/// # use typed_ident::Segment;
/// let mut segments = typed_ident::str::chunked_segment_indices("HelloWorld_GoodbyeWorld");
/// assert_eq!(segments.next(), Some((0, Segment::Chunk("HelloWorld"))));
/// assert_eq!(segments.next(), Some((10, Segment::Delim('_'))));
/// assert_eq!(segments.next(), Some((11, Segment::Chunk("GoodbyeWorld"))));
/// assert_eq!(segments.next(), None);
/// ```
///
/// This also works in reverse:
///
/// ```
/// # use typed_ident::Segment;
/// let mut segments = typed_ident::str::chunked_segment_indices("HelloWorld_GoodbyeWorld");
/// assert_eq!(segments.next_back(), Some((11, Segment::Chunk("GoodbyeWorld"))));
/// assert_eq!(segments.next_back(), Some((10, Segment::Delim('_'))));
/// assert_eq!(segments.next_back(), Some((0, Segment::Chunk("HelloWorld"))));
/// assert_eq!(segments.next_back(), None);
/// ```
#[must_use]
#[inline(always)]
pub fn chunked_segment_indices(s: &str) -> ChunkedSegmentIndices<'_> {
    ChunkedSegmentIndices::new(s)
}

/// Produces an iterator over the [`Segment`]s (chunks and delimiters) of a
/// string-based identifier.
///
/// - The `Delimiter` variant is of type `char`.
/// - The `Chunk` variant is of type `&str`.
///
/// Usually, when breaking into segments, you want to also break chunks into
/// words. However, this iterator *will not* do that. It simply breaks into
/// broad segments and chunks.
///
/// If you want chunk boundaries to be broken, you should instead use the
/// [`segments`] function.
///
/// [`Segment`]: crate::Segment
/// [`segments`]: crate::str::segments
///
/// # Examples
///
/// Basic Usage:
///
/// ```
/// # use typed_ident::Segment;
/// let mut segments = typed_ident::str::chunked_segments("HelloWorld_GoodbyeWorld");
/// assert_eq!(segments.next(), Some(Segment::Chunk("HelloWorld")));
/// assert_eq!(segments.next(), Some(Segment::Delim('_')));
/// assert_eq!(segments.next(), Some(Segment::Chunk("GoodbyeWorld")));
/// assert_eq!(segments.next(), None);
/// ```
///
/// This also works in reverse:
///
/// ```
/// # use typed_ident::Segment;
/// let mut segments = typed_ident::str::chunked_segments("HelloWorld_GoodbyeWorld");
/// assert_eq!(segments.next_back(), Some(Segment::Chunk("GoodbyeWorld")));
/// assert_eq!(segments.next_back(), Some(Segment::Delim('_')));
/// assert_eq!(segments.next_back(), Some(Segment::Chunk("HelloWorld")));
/// assert_eq!(segments.next_back(), None);
/// ```
#[must_use]
#[inline(always)]
pub fn chunked_segments(s: &str) -> ChunkedSegments<'_> {
    ChunkedSegments::new(s)
}

/// Returns `true` if the string-based identifier has a leading delimiter,
/// `false` otherwise.
///
/// # Examples
///
/// ```
/// assert!(typed_ident::str::has_leading_delim("__LeadingDelim"));
/// assert!(!typed_ident::str::has_leading_delim("NoLeadingDelim"));
/// ```
#[must_use]
#[inline(always)]
pub fn has_leading_delim(s: &str) -> bool {
    cast_as_ident(s).has_leading_delim()
}

/// Returns `true` if the string-based identifier has a trailing delimiter,
/// `false` otherwise.
///
/// # Examples
///
/// ```
/// assert!(typed_ident::str::has_trailing_delim("TrailingDelim__"));
/// assert!(!typed_ident::str::has_trailing_delim("NoTrailingDelim"));
/// ```
#[must_use]
#[inline(always)]
pub fn has_trailing_delim(s: &str) -> bool {
    cast_as_ident(s).has_trailing_delim()
}

/// Returns `true` if the string-based identifier is comprised solely of
/// delimiters, `false` otherwise.
///
/// # Examples
///
/// ```
/// assert!(!typed_ident::str::is_anonymous("__NotAnonymous__"));
/// assert!(typed_ident::str::is_anonymous("___"));
/// ```
#[must_use]
#[inline(always)]
pub fn is_anonymous(s: &str) -> bool {
    cast_as_ident(s).is_anonymous()
}

/// Produces an iterator over the [`Segment`]s (chunks and delimiters) of a
/// string-based identifier, with each chunk further sub-divided into words,
/// and their positions.
///
/// This is similar to [`chunked_segment_indices`], except that it will also
/// break chunks based on the configured [`Boundary`] type parameter.
/// Meaning, it returns "identifier words" instead of chunks.
///
/// [`Segment`]: crate::Segment
/// [`chunked_segment_indices`]: crate::str::chunked_segment_indices
/// [`Boundary`]: crate::syntax::boundary::Boundary
///
/// # Examples
///
/// Basic Usage:
///
/// ```
/// # use typed_ident::Segment;
/// let mut segments = typed_ident::str::segment_indices("HelloWorld_GoodbyeWorld");
/// assert_eq!(segments.next(), Some((0, Segment::Chunk("Hello"))));
/// assert_eq!(segments.next(), Some((5, Segment::Chunk("World"))));
/// assert_eq!(segments.next(), Some((10, Segment::Delim('_'))));
/// assert_eq!(segments.next(), Some((11, Segment::Chunk("Goodbye"))));
/// assert_eq!(segments.next(), Some((18, Segment::Chunk("World"))));
/// assert_eq!(segments.next(), None);
/// ```
///
/// These work in reverse as well:
///
/// ```
/// # use typed_ident::Segment;
/// let mut segments = typed_ident::str::segment_indices("HelloWorld_GoodbyeWorld");
/// assert_eq!(segments.next_back(), Some((18, Segment::Chunk("World"))));
/// assert_eq!(segments.next_back(), Some((11, Segment::Chunk("Goodbye"))));
/// assert_eq!(segments.next_back(), Some((10, Segment::Delim('_'))));
/// assert_eq!(segments.next_back(), Some((5, Segment::Chunk("World"))));
/// assert_eq!(segments.next_back(), Some((0, Segment::Chunk("Hello"))));
/// assert_eq!(segments.next_back(), None);
/// ```
#[must_use]
#[inline(always)]
pub fn segment_indices(s: &str) -> SegmentIndices<'_, Standard> {
    SegmentIndices::new(s)
}

/// Produces an iterator over the [`Segment`]s (chunks and delimiters) of a
/// string-based identifier, with each chunk further sub-divided into words,
/// and their positions, with an alternate boundary.
///
/// If you plan on using the default [`Standard`] boundary, use
/// [`segment_indices`] instead.
///
/// [`Segment`]: crate::Segment
#[must_use]
#[inline(always)]
pub fn segment_indices_with<B: Boundary>(s: &str) -> SegmentIndices<'_, B> {
    SegmentIndices::new(s)
}

/// Produces an iterator over the [`Segment`]s (chunks and delimiters) of a
/// string-based identifier, with each chunk further sub-divided into words.
///
/// - The `Delimiter` variant is of type `char`.
/// - The `Chunk` variant is of type `&str`.
///
/// This is similar to [`chunked_segments`], except that it will also break
/// chunks based on the configured [`Boundary`] type parameter. Meaning, it
/// returns "identifier words" instead of chunks.
///
/// [`Segment`]: crate::Segment
/// [`chunked_segments`]: crate::str::chunked_segments
/// [`Boundary`]: crate::syntax::boundary::Boundary
///
/// # Examples
///
/// Basic Usage:
///
/// ```
/// # use typed_ident::Segment;
/// let mut segments = typed_ident::str::segments("HelloWorld_GoodbyeWorld");
/// assert_eq!(segments.next(), Some(Segment::Chunk("Hello")));
/// assert_eq!(segments.next(), Some(Segment::Chunk("World")));
/// assert_eq!(segments.next(), Some(Segment::Delim('_')));
/// assert_eq!(segments.next(), Some(Segment::Chunk("Goodbye")));
/// assert_eq!(segments.next(), Some(Segment::Chunk("World")));
/// assert_eq!(segments.next(), None);
/// ```
///
/// These work in reverse as well:
///
/// ```
/// # use typed_ident::Segment;
/// let mut segments = typed_ident::str::segments("HelloWorld_GoodbyeWorld");
/// assert_eq!(segments.next_back(), Some(Segment::Chunk("World")));
/// assert_eq!(segments.next_back(), Some(Segment::Chunk("Goodbye")));
/// assert_eq!(segments.next_back(), Some(Segment::Delim('_')));
/// assert_eq!(segments.next_back(), Some(Segment::Chunk("World")));
/// assert_eq!(segments.next_back(), Some(Segment::Chunk("Hello")));
/// assert_eq!(segments.next_back(), None);
/// ```
#[must_use]
#[inline(always)]
pub fn segments(s: &str) -> Segments<'_, Standard> {
    Segments::new(s)
}

/// Produces an iterator over the [`Segment`]s (chunks and delimiters) of a
/// string-based identifier, with each chunk further sub-divided into words,
/// with an alternate boundary.
///
/// If you plan on using the default [`Standard`] boundary, use
/// [`segments`] instead.
///
/// [`Segment`]: crate::Segment
#[must_use]
#[inline(always)]
pub fn segments_with<B: Boundary>(s: &str) -> Segments<'_, B> {
    Segments::new(s)
}

/// Trims any decorative delimiters from the string-based identifier.
///
/// This function ***cannot*** leave you with an invalid identifier, it
/// explicitly only trims delimiters that it considers to be non-essential,
/// or decorative.
///
/// If there's multiple kinds of delimiters, the right-most delimiter will
/// be preserved. This is essentially the same as calling
/// [`trim_leading_decorative_delims`] followed by
/// [`trim_trailing_decorative_delims`].
///
/// If you want all delimiters to be trimmed regardless of whether or not it
/// will leave you with a valid identifier, you can instead call the
/// [`trim_delims`] method.
///
/// [`trim_delims`]: crate::str::trim_delims
/// [`trim_leading_decorative_delims`]: crate::str::trim_leading_decorative_delims
/// [`trim_trailing_decorative_delims`]: crate::str::trim_trailing_decorative_delims
///
/// # Examples
///
/// Basic Usage:
///
/// ```
/// assert_eq!(
///     typed_ident::str::trim_decorative_delims("__DecoratedIdent__"),
///     "DecoratedIdent",
/// );
/// ```
///
/// Delimiters will be preserved if the following character is not valid at
/// ident-start:
///
/// ```
/// assert_eq!(
///     typed_ident::str::trim_decorative_delims("__2DecoratedIdent__"),
///     "_2DecoratedIdent",
/// );
/// ```
///
/// A delimiter-only identifier becomes a single-character identifier:
///
/// ```
/// assert_eq!(
///     typed_ident::str::trim_decorative_delims("____"),
///     "_",
/// );
/// ```
///
/// If there's multiple allowed delimiters, the right-most is preserved:
///
/// ```
/// assert_eq!(
///     typed_ident::str::trim_decorative_delims("--__"),
///     "_",
/// );
/// assert_eq!(
///     typed_ident::str::trim_decorative_delims("__--"),
///     "-",
/// );
/// ```
#[must_use = "this returns the remaining sub-fragment as a new fragment, without modifying the original"]
#[inline(always)]
pub fn trim_decorative_delims(s: &str) -> &str {
    cast_as_ident(s).trim_decorative_delims().as_str()
}

/// Trims the leading and trailing delimiters from a string-based
/// identifier.
///
/// # Examples
///
/// ```
/// assert_eq!(
///     typed_ident::str::trim_delims("__SurroundingDelim__"),
///     "SurroundingDelim",
/// );
/// ```
#[must_use = "this returns the remaining sub-fragment as a new fragment, without modifying the original"]
#[inline(always)]
pub fn trim_delims(s: &str) -> &str {
    cast_as_ident(s).trim_delims().as_str()
}

/// Trims any leading decorative delimiters from the string-based
/// identifier.
///
/// This function ***cannot*** leave you with an invalid identifier, it
/// explicitly only trims delimiters that it considers to be non-essential,
/// or decorative.
///
/// If there's multiple kinds of delimiters, the right-most delimiter will
/// be preserved (e.g. the trimming happens from left-to-right).
///
/// If you want all leading delimiters to be trimmed regardless of whether
/// or not it will leave you with a valid identifier, you can instead call
/// the [`trim_leading_delims`] method.
///
/// [`trim_leading_delims`]: crate::str::trim_leading_delims
///
/// # Examples
///
/// Basic Usage:
///
/// ```
/// assert_eq!(
///     typed_ident::str::trim_leading_decorative_delims("__DecoratedIdent__"),
///     "DecoratedIdent__",
/// );
/// ```
///
/// Delimiters will be preserved if the following character is not valid at
/// ident-start:
///
/// ```
/// assert_eq!(
///     typed_ident::str::trim_leading_decorative_delims("__2DecoratedIdent__"),
///     "_2DecoratedIdent__",
/// );
/// ```
///
/// A delimiter-only identifier becomes a single-character identifier:
///
/// ```
/// assert_eq!(
///     typed_ident::str::trim_leading_decorative_delims("____"),
///     "_",
/// );
/// ```
///
/// If there's multiple allowed delimiters, the right-most is preserved:
///
/// ```
/// assert_eq!(
///     typed_ident::str::trim_leading_decorative_delims("--__"),
///     "_",
/// );
/// assert_eq!(
///     typed_ident::str::trim_leading_decorative_delims("__--"),
///     "-",
/// );
/// ```
#[must_use = "this returns the remaining sub-fragment as a new fragment, without modifying the original"]
#[inline(always)]
pub fn trim_leading_decorative_delims(s: &str) -> &str {
    cast_as_ident(s).trim_leading_decorative_delims().as_str()
}

/// Trims the leading delimiters from a string-based identifier.
///
/// # Examples
///
/// ```
/// assert_eq!(
///     typed_ident::str::trim_leading_delims("__SurroundingDelim__"),
///     "SurroundingDelim__",
/// );
///
/// // Note that this can leave you with an empty fragment.
/// assert_eq!(typed_ident::str::trim_leading_delims("____"), "");
/// ```
#[must_use = "this returns the remaining sub-fragment as a new fragment, without modifying the original"]
#[inline(always)]
pub fn trim_leading_delims(s: &str) -> &str {
    cast_as_ident(s).trim_leading_delims().as_str()
}

/// Trims any trailing decorative delimiters from the string-based
/// identifier.
///
/// This function ***cannot*** leave you with an invalid identifier, it
/// explicitly only trims delimiters that it considers to be non-essential,
/// or decorative.
///
/// If there's multiple kinds of delimiters, the left-most delimiter will
/// be preserved (e.g. the trimming happens from right-to-left).
///
/// If you want all trailing delimiters to be trimmed regardless of whether
/// or not it will leave you with a valid identifier, you can instead call
/// the [`trim_trailing_delims`] method.
///
/// [`trim_trailing_delims`]: crate::str::trim_trailing_delims
///
/// # Examples
///
/// Basic Usage:
///
/// ```
/// assert_eq!(
///     typed_ident::str::trim_trailing_decorative_delims("__DecoratedIdent__"),
///     "__DecoratedIdent",
/// );
/// assert_eq!(
///     typed_ident::str::trim_trailing_decorative_delims("__2DecoratedIdent__"),
///     "__2DecoratedIdent",
/// );
/// ```
///
/// A delimiter-only identifier becomes a single-character identifier:
///
/// ```
/// assert_eq!(
///     typed_ident::str::trim_trailing_decorative_delims("____"),
///     "_",
/// );
/// ```
///
/// If there's multiple allowed delimiters, the right-most is preserved:
///
/// ```
/// assert_eq!(
///     typed_ident::str::trim_trailing_decorative_delims("--__"),
///     "-",
/// );
/// assert_eq!(
///     typed_ident::str::trim_trailing_decorative_delims("__--"),
///     "_",
/// );
/// ```
#[must_use = "this returns the remaining sub-fragment as a new fragment, without modifying the original"]
#[inline(always)]
pub fn trim_trailing_decorative_delims(s: &str) -> &str {
    cast_as_ident(s).trim_trailing_decorative_delims().as_str()
}

/// Trims the trailing delimiters from a string-based identifier.
///
/// # Examples
///
/// ```
/// assert_eq!(
///     typed_ident::str::trim_trailing_delims("__SurroundingDelim__"),
///     "__SurroundingDelim",
/// );
///
/// // Note that this can leave you with an empty fragment.
/// assert_eq!(typed_ident::str::trim_trailing_delims("____"), "");
/// ```
#[must_use = "this returns the remaining sub-fragment as a new fragment, without modifying the original"]
#[inline(always)]
pub fn trim_trailing_delims(s: &str) -> &str {
    cast_as_ident(s).trim_trailing_delims().as_str()
}

/// Produces an iterator over the words of a string-based identifier, and
/// their positions.
///
/// This is not a word in a linguistic sense, rather this is an *identifier
/// word*. An identifier word is a chunk of an identifier which contains no
/// boundaries (no natural split points).
///
/// This is effectively the same as filter-mapping a [`segment_indices`]
/// iterator to only produce the word-delimited chunks of the fragment. As
/// such, this will skip any delimiter segments.
///
/// [`segment_indices`]: crate::str::segment_indices
///
/// # Examples
///
/// Basic Usage:
///
/// ```
/// let mut words = typed_ident::str::word_indices("__Upper_CamelFragment__");
/// assert_eq!(words.next(), Some((2, "Upper")));
/// assert_eq!(words.next(), Some((8, "Camel")));
/// assert_eq!(words.next(), Some((13, "Fragment")));
/// assert_eq!(words.next(), None);
/// ```
#[inline(always)]
pub fn word_indices(s: &str) -> WordIndices<'_, Standard> {
    WordIndices::new(s)
}

/// Produces an iterator over the words of a string-based identifier, and
/// their positions, with an alternate boundary.
///
/// If you plan on using the default [`Standard`] boundary, use
/// [`word_indices`] instead.
#[inline(always)]
pub fn word_indices_with<B: Boundary>(s: &str) -> WordIndices<'_, B> {
    WordIndices::new(s)
}

/// Produces an iterator over the words of a string-based identifier.
///
/// This is not a word in a linguistic sense, rather this is an *identifier
/// word*. An identifier word is a chunk of an identifier which contains no
/// boundaries (no natural split points).
///
/// This is effectively the same as filter-mapping a [`segments`] iterator
/// to only produce the word-delimited chunks of the fragment. As such, this
/// will skip any delimiter segments.
///
/// [`segments`]: crate::str::segments
///
/// # Examples
///
/// Basic Usage:
///
/// ```
/// let mut words = typed_ident::str::words("__Upper_CamelFragment__");
/// assert_eq!(words.next(), Some("Upper"));
/// assert_eq!(words.next(), Some("Camel"));
/// assert_eq!(words.next(), Some("Fragment"));
/// assert_eq!(words.next(), None);
/// ```
#[inline(always)]
pub fn words(s: &str) -> Words<'_, Standard> {
    Words::new(s)
}

/// Produces an iterator over the words of a string-based identifier, with an
/// alternate boundary.
///
/// If you plan on using the default [`Standard`] boundary, use
/// [`words`] instead.
#[inline(always)]
pub fn words_with<B: Boundary>(s: &str) -> Words<'_, B> {
    Words::new(s)
}
