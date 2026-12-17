// =============================================================================
// MODULES
// =============================================================================

// -----------------------------------------------------------------------------
mod as_typed_ident;
pub mod chunk;
mod error;
pub mod fmt;
pub mod fragment;
mod ident;
mod identifier;
pub(crate) mod pattern;
mod segment;
pub(crate) mod slice_index;
#[cfg(feature = "unicode")]
pub mod str;
#[cfg(feature = "proc-macro")]
mod to_proc_ident;
pub(crate) mod type_erased;
mod typed_ident;

// =============================================================================
// Common Helper Definition
// =============================================================================

/// A borrowed, type-erased representation of a [`Segment`].
pub type StrSegment<'a> = Segment<char, &'a str>;

// =============================================================================
// RE-EXPORTS
// =============================================================================

// -----------------------------------------------------------------------------
pub use as_typed_ident::*;
#[doc(inline)]
pub use chunk::Chunk;
pub use error::*;
#[doc(inline)]
pub use fragment::Fragment;
pub use ident::*;
pub use identifier::*;
pub use segment::*;
#[cfg(feature = "proc-macro")]
pub use to_proc_ident::*;
pub use typed_ident::*;
