// =============================================================================
// USES
// =============================================================================

// -----------------------------------------------------------------------------
use crate::{AsTypedIdent, Error, Fragment, Ident};

// =============================================================================
// TRAITS
// =============================================================================

// -----------------------------------------------------------------------------
mod sealed {
    use crate::Ident;
    use crate::syntax::{Boundary, CasedProfile, Delimiter};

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
/// # `TypedIdent` vs `AsTypedIdent` and `ToTypedIdent`
///
/// It says something slightly different to have a trait bounds over
/// `TypedIdent` instead of over `AsTypedIdent` or `ToTypedIdent`.
///
/// `TypedIdent` says that the type must literally be an [`Ident`].
///
/// [`AsTypedIdent`] and [`ToTypedIdent`] say that the type can be any type, but
/// that type must be able to either cast (`AsTypedIdent`) or convert
/// (`ToTypedIdent`) into an `Ident`.
///
/// Be sure to use the right trait depending on what you actually want.
///
/// [`ToTypedIdent`]: crate::ToTypedIdent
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
///     let ident = ident.as_typed_ident();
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
pub trait TypedIdent: AsTypedIdent + sealed::Sealed {
    /// Converts a fragment to an identifier.
    ///
    /// See the [`Ident::from_fragment`] documentation for details.
    #[inline]
    fn from_fragment(
        fragment: &Fragment<Self::Boundary, Self::Delimiter, Self::Profile>,
    ) -> Result<&Ident<Self::Boundary, Self::Delimiter, Self::Profile>, Error> {
        Ident::from_fragment(fragment)
    }

    /// Converts a string slice to an identifier.
    ///
    /// See the [`Ident::new`] documentation for details.
    #[inline]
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
    #[inline]
    fn new_boxed<S>(
        s: S,
    ) -> Result<std_alloc::boxed::Box<Ident<Self::Boundary, Self::Delimiter, Self::Profile>>, Error>
    where
        S: Into<std_alloc::string::String>,
    {
        Ident::new_boxed(s)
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
impl<T: AsTypedIdent + sealed::Sealed + ?Sized> TypedIdent for T {}
