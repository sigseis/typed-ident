// =============================================================================
// USES
// =============================================================================

// -----------------------------------------------------------------------------
use crate::syntax::{Boundary, CasedProfile, Delimiter};
use crate::{Error, Fragment, Ident, Identifier};
use core::fmt::{Debug, Display};
use core::ops::Deref;

// =============================================================================
// TRAITS
// =============================================================================

// -----------------------------------------------------------------------------
mod sealed {
    use super::*;

    #[cfg(feature = "alloc")]
    pub trait Sealed:
        crate::convert::ToLowerCamel
        + crate::convert::ToLowerHybrid
        + crate::convert::ToLowerKebab
        + crate::convert::ToLowerSnake
        + crate::convert::ToUpperCamel
        + crate::convert::ToUpperHybrid
        + crate::convert::ToUpperKebab
        + crate::convert::ToUpperSnake
    {
    }

    #[cfg(not(feature = "alloc"))]
    pub trait Sealed {}

    impl<B: Boundary, D: Delimiter, P: CasedProfile> Sealed for Ident<B, D, P> {}
}

/// A trait generically naming a typed-ident.
///
/// Sometimes it can be a bit annoying to be specific about the exact syntax
/// rules for an identifier. Because of that, this trait exists so that you can
/// just generically say that you want something that is a typed-ident.
///
/// You can either use this to cast and work with an [`Ident`] type directly, or
/// you can use it to construct a new `Ident` type.
///
/// # Examples
///
/// Basic Usage (Construction):
///
/// ```
/// # use typed_ident::{Error, TypedIdent};
/// # use typed_ident::presets::unicode::*;
/// fn print_segments<I: TypedIdent + ?Sized>(ident: &str) -> Result<(), Error> {
///     let ident = I::new(ident)?;
///     let ident = ident.as_ident();
///     println!("segments:");
///     for s in ident.segments() {
///         println!("- {s:?}");
///     }
///     Ok(())
/// }
///
/// print_segments::<LowerSnakeIdent>("lower_snake")?;
/// print_segments::<UpperCamelIdent>("UpperCamel")?;
/// # Ok::<(), typed_ident::Error>(())
/// ```
///
/// Basic Usage (Casting):
///
/// ```
/// # use typed_ident::{Error, TypedIdent};
/// # use typed_ident::presets::unicode::*;
/// fn print_segments<I: TypedIdent + ?Sized>(ident: &I) -> Result<(), Error> {
///     let ident = ident.as_ident();
///     println!("segments:");
///     for s in ident.segments() {
///         println!("- {s:?}");
///     }
///     Ok(())
/// }
///
/// print_segments(LowerSnakeIdent::new("lower_snake")?);
/// print_segments(UpperCamelIdent::new("UpperCamel")?);
/// # Ok::<(), typed_ident::Error>(())
/// ```
#[allow(clippy::type_complexity)]
pub trait TypedIdent:
    AsRef<Ident<Self::Boundary, Self::Delimiter, Self::Profile>>
    + crate::fmt::AsLowerCamel
    + crate::fmt::AsLowerHybrid
    + crate::fmt::AsLowerKebab
    + crate::fmt::AsLowerSnake
    + crate::fmt::AsUpperCamel
    + crate::fmt::AsUpperHybrid
    + crate::fmt::AsUpperKebab
    + crate::fmt::AsUpperSnake
    + Debug
    + Deref<Target = Fragment<Self::Boundary, Self::Delimiter, Self::Profile>>
    + Display
    + Identifier
    + sealed::Sealed
{
    /// Cast a reference to self to a strongly-typed form.
    ///
    /// This is how you can access member functions on a generic identifier.
    #[must_use]
    #[inline(always)]
    fn as_ident(&self) -> &Ident<Self::Boundary, Self::Delimiter, Self::Profile> {
        self.as_ref()
    }

    /// Converts a string slice to an identifier.
    ///
    /// See the [`Ident::new`] documentation for details.
    fn new<S>(s: &S) -> Result<&Ident<Self::Boundary, Self::Delimiter, Self::Profile>, Error>
    where
        S: AsRef<str> + ?Sized,
    {
        Ident::new(s)
    }

    /// Converts an allocated string to a boxed identifier.
    ///
    /// See the [`Ident::new_boxed`] documentation for details.
    #[cfg(feature = "alloc")]
    fn new_boxed<S>(
        s: S,
    ) -> Result<std_alloc::boxed::Box<Ident<Self::Boundary, Self::Delimiter, Self::Profile>>, Error>
    where
        S: Into<std_alloc::string::String>,
    {
        Ident::new_boxed(s)
    }

    /// Converts an allocated string to a spanned identifier.
    ///
    /// See the [`Ident::new_spanned`] documentation for details.
    #[cfg(feature = "proc-macro")]
    fn new_spanned<S>(
        s: S,
        span: proc_macro2::Span,
    ) -> Result<crate::Spanned<Ident<Self::Boundary, Self::Delimiter, Self::Profile>>, Error>
    where
        S: Into<std_alloc::string::String>,
    {
        Ident::new_spanned(s, span)
    }

    /// Converts an allocated string to a spanned raw identifier.
    ///
    /// See the [`Ident::new_spanned_raw`] documentation for details.
    #[cfg(feature = "proc-macro")]
    fn new_spanned_raw<S>(
        s: S,
        span: proc_macro2::Span,
    ) -> Result<crate::Spanned<Ident<Self::Boundary, Self::Delimiter, Self::Profile>>, Error>
    where
        S: Into<std_alloc::string::String>,
    {
        Ident::new_spanned_raw(s, span)
    }

    /// Constructs a new ident buffer for this type.
    ///
    /// See the [`FragmentBuf`] documentation for details.
    ///
    /// [`FragmentBuf`]: crate::FragmentBuf
    #[cfg(feature = "alloc")]
    #[inline]
    fn new_fragment_buffer() -> crate::FragmentBuf<Self::Boundary, Self::Delimiter, Self::Profile> {
        crate::FragmentBuf::new()
    }
}

// =============================================================================
// TRAIT IMPLS
// =============================================================================

// -----------------------------------------------------------------------------
impl<B: Boundary, D: Delimiter, P: CasedProfile> TypedIdent for Ident<B, D, P> {}
