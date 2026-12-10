// =============================================================================
// USES
// =============================================================================

// -----------------------------------------------------------------------------
use crate::{AsTypedIdent, Ident, Identifier};
use std_alloc::borrow::Cow;

// =============================================================================
// TRAITS
// =============================================================================

/// Convert an identifier-like type to a typed-ident instance.
///
/// If the type is not already a typed-ident format, then a typed-ident instance
/// will be allocated and returned. However, if the format is already a
/// typed-ident, then we can simply return a borrowed version of it.
///
/// If your type can implement [`AsTypedIdent`], you should prefer that.
/// Implementing `AsTypedIdent` will automatically implement `ToTypedIdent`.
///
/// # Examples
///
/// Basic Usage:
///
/// ```
/// # use typed_ident::{Error, ToTypedIdent};
/// # use typed_ident::presets::unicode::*;
/// fn print_segments<I: ToTypedIdent + ?Sized>(ident: &I) -> Result<(), Error> {
///     let ident = ident.to_typed_ident();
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
pub trait ToTypedIdent: Identifier {
    /// Convert an identifier-like type to a typed-ident instance.
    fn to_typed_ident(&self) -> Cow<'_, Ident<Self::Boundary, Self::Delimiter, Self::Profile>>;
}

// =============================================================================
// TRAIT IMPLS
// =============================================================================

// -----------------------------------------------------------------------------
impl<T: AsTypedIdent + ?Sized> ToTypedIdent for T {
    #[inline]
    fn to_typed_ident(&self) -> Cow<'_, Ident<Self::Boundary, Self::Delimiter, Self::Profile>> {
        Cow::Borrowed(self.as_typed_ident())
    }
}
