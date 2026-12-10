// =============================================================================
// USES
// =============================================================================

// -----------------------------------------------------------------------------
use crate::{Ident, Identifier};

// =============================================================================
// TRAITS
// =============================================================================

/// Casts an identifier-like type to a typed-ident reference.
///
/// Not all identifier-like types can trivially cast to a typed-ident. The types
/// provided by typed-ident can because of how they're constructed (such as
/// the [`Ident`] type).
///
/// # Examples
///
/// Basic Usage:
///
/// ```
/// # use typed_ident::{AsTypedIdent, Error};
/// # use typed_ident::presets::unicode::*;
/// fn print_segments<I: AsTypedIdent + ?Sized>(ident: &I) -> Result<(), Error> {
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
pub trait AsTypedIdent: Identifier {
    /// Casts an identifier-like type to a typed-ident reference.
    fn as_typed_ident(&self) -> &Ident<Self::Boundary, Self::Delimiter, Self::Profile>;
}
