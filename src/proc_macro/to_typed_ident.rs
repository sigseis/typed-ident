// =============================================================================
// USES
// =============================================================================

// -----------------------------------------------------------------------------
use crate::{Ident, Identifier, Spanned};

// =============================================================================
// TRAITS
// =============================================================================

/// Convert a procedural identifier to a spanned typed-ident.
///
/// Since `Into` needs a type parameter, it can be nice to have a trait to allow
/// easy conversion to a spanned typed-ident from a procedural identifier.
///
/// # Examples
///
/// Basic Usage:
///
/// ```
/// # use proc_macro2::Span;
/// use typed_ident::ToTypedIdent;
/// let proc_ident = proc_macro2::Ident::new("Example", Span::call_site());
/// let typed_ident = proc_ident.to_typed_ident();
/// ```
pub trait ToTypedIdent: Identifier {
    /// Convert a procedural identifier to a spanned typed-ident.
    fn to_typed_ident(&self) -> Spanned<Ident<Self::Boundary, Self::Delimiter, Self::Profile>>;
}
