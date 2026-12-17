// =============================================================================
// MODULES
// =============================================================================

// -----------------------------------------------------------------------------
#[cfg(test)]
#[path = "to_proc_ident.tests.rs"]
mod tests;

// =============================================================================
// USES
// =============================================================================

// -----------------------------------------------------------------------------
use crate::intermediate::FromIntermediate;
use crate::syntax::{Boundary, CasedProfile, Delimiter, SubsetOf, boundary, delimiter, profile};
use crate::{Error, Ident, Identifier, ToTypedIdent};
use proc_macro2::{Span, TokenTree};
use std_alloc::borrow::Cow;
use std_alloc::boxed::Box;
use std_alloc::string::{String, ToString};

// =============================================================================
// CONSTANTS
// =============================================================================

// -----------------------------------------------------------------------------
// TODO: We should automate grabbing these from somewhere and bake them into one
//       table instead of two (we can also probably do some efficient hashing).
//       (https://raw.githubusercontent.com/rust-lang/reference/master/src/keywords.md)
// -----------------------------------------------------------------------------
const RESERVED_IDENTIFIERS: &[&str] = &[
    "abstract", "become", "box", "do", "final", "gen", "macro", "override", "priv", "try",
    "typeof", "unsized", "virtual", "yield",
];

// -----------------------------------------------------------------------------
const STRICT_IDENTIFIERS: &[&str] = &[
    "Self", "_", "as", "async", "await", "break", "const", "continue", "crate", "dyn", "else",
    "enum", "extern", "false", "fn", "for", "if", "impl", "in", "let", "loop", "match", "mod",
    "move", "mut", "pub", "ref", "return", "self", "static", "struct", "super", "trait", "true",
    "type", "unsafe", "use", "where", "while",
];

// =============================================================================
// TRAIT
// =============================================================================

/// Converts from a `typed_ident::Ident` to a `proc_macro2::Ident`.
///
/// This can be useful when operating on identifiers and then wanting to convert
/// them back to something usable for `proc-macro` crates. Use this option when
/// you want to explicitly convert between types.
///
/// # `Into<proc_macro2::Ident>` Support
///
/// If you don't want to explicitly control conversion, you can perform `From` /
/// `Into` conversion from a `typed_ident::Ident` to a `proc_macro2::Ident`.
/// This is equivalent to `ident.to_proc_ident(Span::call_site())`.
///
/// You only need explicit `ToProcIdent` calls if you want to specify a span.
///
/// ```
/// # use typed_ident::presets::unicode::*;
/// # use proc_macro2::Span;
/// let typed_ident = UpperCamelIdent::new("TestIdent")?;
/// let proc_ident: proc_macro2::Ident = typed_ident.into();
///
/// // Let's show that this produces what we expect...
/// assert_eq!(proc_ident, proc_macro2::Ident::new("TestIdent", Span::call_site()));
/// # Ok::<(), typed_ident::Error>(())
/// ```
///
/// # `quote` Support
///
/// If your plan is to convert so that you can `quote!`, and you don't care to
/// set an explicit `Span`, you can just enable the `quote` feature instead.
///
/// When this is enabled, you can `quote!` typed-ident `Ident`s as expected.
///
/// ```
/// # use typed_ident::presets::unicode::*;
/// # use proc_macro2::{Span, TokenTree};
/// # use quote::quote;
/// # use std::assert_matches;
/// let typed_ident = UpperCamelIdent::new("TestIdent")?;
/// let quoted = quote!(#typed_ident);
///
/// // Let's show that this produces what we expect...
/// let mut iter = quoted.into_iter();
/// let Some(TokenTree::Ident(proc_ident)) = iter.next() else {
///     panic!("Unexpected TokenTree variant");
/// };
/// assert_eq!(proc_ident, proc_macro2::Ident::new("TestIdent", Span::call_site()));
/// assert_matches!(iter.next(), None);
/// # Ok::<(), typed_ident::Error>(())
/// ```
///
/// # Examples
///
/// Basic Usage for explicit conversion:
///
/// ```
/// # use proc_macro2::{Ident, Span};
/// # use std::string::ToString;
/// # use typed_ident::{ToProcIdent, ToTypedIdent};
/// # fn parse_some_input() -> proc_macro2::Ident { proc_macro2::Ident::new("InitialIdent", Span::call_site()) }
/// // We often get `proc_macro2::Ident` from some parsed input...
/// let initial_ident: proc_macro2::Ident = parse_some_input();
///
/// // Convert to typed-ident representation...
/// let typed_ident = initial_ident.to_typed_ident().into_owned();
/// assert_eq!(typed_ident, "InitialIdent");
///
/// // Do manipulations in typed-ident space, then convert back...
/// let modified_ident = typed_ident
///     .with_circumfix("__", "__")?
///     .to_proc_ident(Span::call_site());
/// assert_eq!(modified_ident, "__InitialIdent__");
/// # Ok::<(), typed_ident::Error>(())
/// ```
pub trait ToProcIdent {
    /// Converts to a proc-macro2 non-keyword identifier or a raw identifier
    /// (depending on the value stored in the ident).
    ///
    /// # Panics
    ///
    /// This operation will panic if the identifier is a
    /// [reserved raw](https://doc.rust-lang.org/reference/identifiers.html#railroad-RESERVED_RAW_IDENTIFIER)
    /// identifier.
    fn to_proc_ident(&self, span: Span) -> proc_macro2::Ident;

    /// Converts to a proc-macro2 non-keyword identifier.
    ///
    /// # Panics
    ///
    /// This operation will panic if the identifier is a
    /// [reserved](https://doc.rust-lang.org/reference/keywords.html#r-lex.keywords.reserved)
    /// or
    /// [strict](https://doc.rust-lang.org/reference/keywords.html#r-lex.keywords.strict)
    /// identifier.
    fn to_proc_ident_non_keyword(&self, span: Span) -> proc_macro2::Ident;

    /// Converts to a proc-macro2 raw identifier.
    ///
    /// # Panics
    ///
    /// This operation will panic if the identifier is a
    /// [reserved raw](https://doc.rust-lang.org/reference/identifiers.html#railroad-RESERVED_RAW_IDENTIFIER)
    /// identifier.
    fn to_proc_ident_raw(&self, span: Span) -> proc_macro2::Ident;
}

// =============================================================================
// FUNCTIONS
// =============================================================================

// -----------------------------------------------------------------------------
fn extract_ident_string(ident: &proc_macro2::Ident) -> String {
    const RAW_IDENT_PREFIX: &str = "r#";
    let mut ident = ident.to_string();
    if ident.starts_with(RAW_IDENT_PREFIX) {
        ident.replace_range(0..RAW_IDENT_PREFIX.len(), "");
    }
    ident
}

// =============================================================================
// TRAIT IMPLS
// =============================================================================

// -----------------------------------------------------------------------------
impl Identifier for proc_macro2::Ident {
    type Boundary = boundary::Standard;
    type Delimiter = delimiter::LowLine;
    type Profile = profile::Mixed<profile::Unicode>;
}

// -----------------------------------------------------------------------------
impl<B: Boundary, D: Delimiter, P: CasedProfile> ToProcIdent for Ident<B, D, P>
where
    D: SubsetOf<delimiter::LowLine>,
    P: SubsetOf<profile::Mixed<profile::Unicode>>,
{
    #[inline]
    fn to_proc_ident(&self, span: Span) -> proc_macro2::Ident {
        let ident = self.as_str();
        if RESERVED_IDENTIFIERS
            .binary_search(&ident)
            .or_else(|_| STRICT_IDENTIFIERS.binary_search(&ident))
            .is_ok()
        {
            self.to_proc_ident_raw(span)
        } else {
            self.to_proc_ident_non_keyword(span)
        }
    }

    #[inline(always)]
    fn to_proc_ident_non_keyword(&self, span: Span) -> proc_macro2::Ident {
        proc_macro2::Ident::new(self.as_str(), span)
    }

    #[inline(always)]
    fn to_proc_ident_raw(&self, span: Span) -> proc_macro2::Ident {
        proc_macro2::Ident::new_raw(self.as_str(), span)
    }
}

// -----------------------------------------------------------------------------
impl<I: Identifier + ?Sized> FromIntermediate<I> for proc_macro2::Ident {
    #[inline(always)]
    fn from_intermediate(intermediate: String) -> Result<Self, Error> {
        let ident = intermediate.as_str();
        if RESERVED_IDENTIFIERS
            .binary_search(&ident)
            .or_else(|_| STRICT_IDENTIFIERS.binary_search(&ident))
            .is_ok()
        {
            Ok(proc_macro2::Ident::new_raw(ident, Span::call_site()))
        } else {
            Ok(proc_macro2::Ident::new(ident, Span::call_site()))
        }
    }
}

// -----------------------------------------------------------------------------
impl<B: Boundary, D: Delimiter, P: CasedProfile> TryFrom<proc_macro2::Ident>
    for Box<Ident<B, D, P>>
{
    type Error = Error;

    #[inline(always)]
    fn try_from(value: proc_macro2::Ident) -> Result<Self, Self::Error> {
        TryFrom::try_from(&value)
    }
}

// -----------------------------------------------------------------------------
impl<'a, B: Boundary, D: Delimiter, P: CasedProfile> TryFrom<&'a proc_macro2::Ident>
    for Box<Ident<B, D, P>>
{
    type Error = Error;

    #[inline]
    fn try_from(value: &'a proc_macro2::Ident) -> Result<Self, Self::Error> {
        Ident::new_boxed(extract_ident_string(value))
    }
}

// -----------------------------------------------------------------------------
impl ToTypedIdent for proc_macro2::Ident {
    #[inline]
    fn to_typed_ident(&self) -> Cow<'_, Ident<Self::Boundary, Self::Delimiter, Self::Profile>> {
        // The defined identifier is exactly the same as `typed_ident::Ident`.
        Cow::Owned(Ident::new_boxed_unchecked(extract_ident_string(self)))
    }
}

// -----------------------------------------------------------------------------
impl<'a, B: Boundary, D: Delimiter, P: CasedProfile> From<&'a Ident<B, D, P>> for proc_macro2::Ident
where
    D: SubsetOf<delimiter::LowLine>,
    P: SubsetOf<profile::Mixed<profile::Unicode>>,
{
    #[inline(always)]
    fn from(ident: &'a Ident<B, D, P>) -> Self {
        ident.to_proc_ident(Span::call_site())
    }
}

// -----------------------------------------------------------------------------
impl<B: Boundary, D: Delimiter, P: CasedProfile> From<Box<Ident<B, D, P>>> for proc_macro2::Ident
where
    D: SubsetOf<delimiter::LowLine>,
    P: SubsetOf<profile::Mixed<profile::Unicode>>,
{
    #[inline]
    fn from(ident: Box<Ident<B, D, P>>) -> Self {
        From::from(ident.as_ident())
    }
}

// -----------------------------------------------------------------------------
impl<'a, B: Boundary, D: Delimiter, P: CasedProfile> From<&'a Box<Ident<B, D, P>>>
    for proc_macro2::Ident
where
    D: SubsetOf<delimiter::LowLine>,
    P: SubsetOf<profile::Mixed<profile::Unicode>>,
{
    #[inline]
    fn from(ident: &'a Box<Ident<B, D, P>>) -> Self {
        From::from(ident.as_ident())
    }
}

// -----------------------------------------------------------------------------
impl<'a, B: Boundary, D: Delimiter, P: CasedProfile> From<&'a Ident<B, D, P>> for TokenTree
where
    D: SubsetOf<delimiter::LowLine>,
    P: SubsetOf<profile::Mixed<profile::Unicode>>,
{
    #[inline]
    fn from(ident: &'a Ident<B, D, P>) -> Self {
        TokenTree::Ident(ident.into())
    }
}

// -----------------------------------------------------------------------------
impl<B: Boundary, D: Delimiter, P: CasedProfile> From<Box<Ident<B, D, P>>> for TokenTree
where
    D: SubsetOf<delimiter::LowLine>,
    P: SubsetOf<profile::Mixed<profile::Unicode>>,
{
    #[inline]
    fn from(ident: Box<Ident<B, D, P>>) -> Self {
        From::from(ident.as_ident())
    }
}

// -----------------------------------------------------------------------------
impl<'a, B: Boundary, D: Delimiter, P: CasedProfile> From<&'a Box<Ident<B, D, P>>> for TokenTree
where
    D: SubsetOf<delimiter::LowLine>,
    P: SubsetOf<profile::Mixed<profile::Unicode>>,
{
    #[inline]
    fn from(ident: &'a Box<Ident<B, D, P>>) -> Self {
        From::from(ident.as_ident())
    }
}

// -----------------------------------------------------------------------------
#[cfg(feature = "quote")]
impl<B: Boundary, D: Delimiter, P: CasedProfile> quote::ToTokens for Ident<B, D, P>
where
    D: SubsetOf<delimiter::LowLine>,
    P: SubsetOf<profile::Mixed<profile::Unicode>>,
{
    #[inline]
    fn to_tokens(&self, tokens: &mut proc_macro2::TokenStream) {
        quote::TokenStreamExt::append(tokens, self);
    }
}
