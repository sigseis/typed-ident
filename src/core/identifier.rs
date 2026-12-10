// =============================================================================
// USES
// =============================================================================

// -----------------------------------------------------------------------------
use crate::syntax::{Boundary, CasedProfile, Delimiter};

// =============================================================================
// TRAITS
// =============================================================================

/// Denotes that the type is identifier-like, and over which parameters.
///
/// Not all identifiers are typed-identifiers. Some of them are other kinds of
/// identifiers. As such, we need a generic trait which can encompass all of
/// these types.
///
/// # Examples
///
/// You don't tend to use this trait directly. Usually you use some other trait
/// which has this trait as a supertrait.
///
/// - Use [`AsTypedIdent`] if you want to accept all types which can trivially
///   be casted to a typed-ident.
/// - Use [`ToTypedIdent`] if you want to accept all types which can trivially
///   be converted to a typed-ident (may allocate).
/// - Use [`TypedIdent`] if you want to work generically with [`Ident`] types,
///   and be able to construct them from strings.
///
/// [`AsTypedIdent`]: crate::AsTypedIdent
/// [`ToTypedIdent`]: crate::ToTypedIdent
/// [`TypedIdent`]: crate::TypedIdent
/// [`Ident`]: crate::Ident
pub trait Identifier {
    /// The boundary configuration in-use by this identifier.
    type Boundary: Boundary;

    /// The valid delimiters that are allowed by this identifier.
    type Delimiter: Delimiter;

    /// The character profile that is allowed by this identifier.
    type Profile: CasedProfile;
}
