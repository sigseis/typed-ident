// =============================================================================
// TRAIT
// =============================================================================

/// Convert a spanned typed-ident to a procedural identifier.
///
/// Since `Into` needs a type parameter, it can be nice to have a trait to allow
/// easy conversion to a procedural identifier from a spanned typed-ident.
///
/// # Examples
///
/// Basic Usage
///
/// ```
/// # use proc_macro2::Span;
/// # use typed_ident::Spanned;
/// use typed_ident::ToProcIdent;
/// use typed_ident::presets::unicode::LowerSnakeIdent;
/// let typed_ident = LowerSnakeIdent::new_spanned("example", Span::call_site())?;
/// let proc_ident = typed_ident.to_proc_ident();
/// # Ok::<(), typed_ident::Error>(())
/// ```
pub trait ToProcIdent {
    /// Convert a spanned typed-ident to a procedural identifier.
    ///
    /// # Panics
    ///
    /// This operation will panic if the identifier is not allowed based on the
    /// label value and the raw setting (see [`proc_macro2::Ident`] for details).
    fn to_proc_ident(&self) -> proc_macro2::Ident;
}
