// =============================================================================
// MODULES
// =============================================================================

// -----------------------------------------------------------------------------
#[cfg(test)]
#[path = "spanned.tests.rs"]
mod tests;

// =============================================================================
// USES
// =============================================================================

// -----------------------------------------------------------------------------
use crate::convert::{
    ToLowerCamel, ToLowerHybrid, ToLowerKebab, ToLowerSnake, ToUpperCamel, ToUpperHybrid,
    ToUpperKebab, ToUpperSnake,
};
use crate::intermediate::{FromIntermediate, IntoIntermediate};
use crate::presets::generic::{
    LowerCamelIdent, LowerHybridIdent, LowerKebabIdent, LowerSnakeIdent, UpperCamelIdent,
    UpperHybridIdent, UpperKebabIdent, UpperSnakeIdent,
};
use crate::syntax::delimiter::AsciiFlatLine;
use crate::syntax::profile::Unicode;
use crate::syntax::{
    Boundary, CasedProfile, Delimiter, Profile, SubsetOf, boundary, delimiter, profile,
};
use crate::{
    Error, Fragment, FragmentBuf, Ident, Identifier, ToProcIdent, ToTypedIdent, slice_index,
};
use proc_macro2::{Span, TokenTree};
use std_alloc::boxed::Box;
use std_alloc::string::{String, ToString};

// =============================================================================
// TYPES
// =============================================================================

/// A spanned typed-ident for use with proc-macro crates.
///
/// Regular `proc-macro` identifiers have two additional pieces of metadata:
///
/// - `Span`: Both a range in source code, and hygiene information.
/// - `raw`: Whether or not the identifier is a raw identifier.
///
/// It's expected that this information is not lost when mutating identifiers.
/// As such, this small wrapper type exists over-top of `Ident` types, to allow
/// them to hold this information.
///
/// # Examples
///
/// You can either construct a new spanned identifier:
///
/// ```rust
/// # use proc_macro2::Span;
/// use typed_ident::Ident;
/// use typed_ident::presets::unicode::*;
///
/// let ident = UpperCamelIdent::new_spanned("Example", Span::call_site())?;
/// let raw_ident = UpperCamelIdent::new_spanned_raw("Example", Span::call_site())?;
/// # Ok::<(), typed_ident::Error>(())
/// ```
///
/// Or, you can convert from a procedural identifier:
///
/// ```rust
/// use typed_ident::ToTypedIdent;
///
/// let proc_ident = // ... Usually gotten from macro input.
/// # proc_macro2::Ident::new("Example", proc_macro2::Span::call_site());
/// let typed_ident = proc_ident.to_typed_ident();
/// # Ok::<(), typed_ident::Error>(())
/// ```
///
/// **When you're done**, you can either use the spanned ident in `quote!`:
///
/// ```rust
/// # use quote::quote;
/// use typed_ident::ToTypedIdent;
///
/// let proc_ident = // ... Usually gotten from macro input.
/// # proc_macro2::Ident::new("Example", proc_macro2::Span::call_site());
/// let typed_ident = proc_ident.to_typed_ident().trim_decorative_delims();
///
/// let quoted = quote!(#typed_ident);
/// # Ok::<(), typed_ident::Error>(())
/// ```
///
/// Or, you can convert back to the procedural identifier.
///
/// ```rust
/// use typed_ident::{ToProcIdent, ToTypedIdent};
///
/// let proc_ident = // ... Usually gotten from macro input.
/// # proc_macro2::Ident::new("Example", proc_macro2::Span::call_site());
/// let typed_ident = proc_ident.to_typed_ident().trim_decorative_delims();
///
/// let proc_ident = typed_ident.to_proc_ident();
/// # Ok::<(), typed_ident::Error>(())
/// ```
#[derive(Debug)]
pub struct Spanned<I: ?Sized> {
    label: Box<I>,
    raw: bool,
    span: Span,
}

// =============================================================================
// IMPLS
// =============================================================================

// -----------------------------------------------------------------------------
impl<B: Boundary, D: Delimiter, P: CasedProfile> Ident<B, D, P> {
    /// Converts a string into a spanned identifier if it's valid.
    ///
    /// # Examples
    ///
    /// Basic Usage:
    ///
    /// ```
    /// # use proc_macro2::Span;
    /// # use typed_ident::*;
    /// # use typed_ident::presets::unicode::lower_snake::*;
    /// let ident: Spanned<LowerSnakeIdent> = Ident::new_spanned("snake_ident", Span::call_site())?;
    /// # Ok::<(), typed_ident::Error>(())
    /// ```
    #[inline]
    pub fn new_spanned<S>(s: S, span: Span) -> Result<Spanned<Self>, Error>
    where
        S: Into<String>,
    {
        Ok(Spanned {
            label: Ident::new_boxed(s)?,
            raw: false,
            span,
        })
    }

    /// Converts a string into a spanned raw identifier if it's valid.
    ///
    /// # Examples
    ///
    /// Basic Usage:
    ///
    /// ```
    /// # use proc_macro2::Span;
    /// # use typed_ident::*;
    /// # use typed_ident::presets::unicode::lower_snake::*;
    /// let ident: Spanned<LowerSnakeIdent> = Ident::new_spanned_raw("snake_ident", Span::call_site())?;
    /// # Ok::<(), typed_ident::Error>(())
    /// ```
    #[inline]
    pub fn new_spanned_raw<S>(s: S, span: Span) -> Result<Spanned<Self>, Error>
    where
        S: Into<String>,
    {
        Ok(Spanned {
            label: Ident::new_boxed(s)?,
            raw: true,
            span,
        })
    }
}

// -----------------------------------------------------------------------------
impl<B: Boundary, D: Delimiter, P: CasedProfile> FragmentBuf<B, D, P> {
    /// Attempts to convert the current fragment buffer into a spanned [`Ident`].
    ///
    /// This may fail - a fragment isn't obviously a valid identifier, plus the
    /// fragment could be empty (which is never a valid identifier).
    ///
    /// # Errors
    ///
    /// Returns [`Error`] if the fragment does not satisfy the identifier
    /// character requirements. If the fragment is empty, this will return an
    /// `EmptyIdent` error kind. If an invalid character is found then a
    /// `InvalidFormat` error kind is returned, with [`byte_offset`] set to the
    /// byte index for the first invalid character.
    ///
    /// [`Error`]: crate::Error
    /// [`byte_offset`]: crate::Error::byte_offset
    ///
    /// # Examples
    ///
    /// Basic Usage:
    ///
    /// ```
    /// # use proc_macro2::Span;
    /// # use typed_ident::*;
    /// # use presets::unicode::hybrid::HybridFragmentBuf;
    /// let mut buffer = HybridFragmentBuf::new();
    /// assert!(buffer.into_spanned_ident(Span::call_site()).is_err()); // Empty
    ///
    /// let mut buffer = HybridFragmentBuf::new();
    /// buffer.push('2')?;
    /// assert!(buffer.into_spanned_ident(Span::call_site()).is_err()); // Invalid start character
    ///
    /// let mut buffer = HybridFragmentBuf::new();
    /// buffer.push('a')?;
    /// assert!(buffer.into_spanned_ident(Span::call_site()).is_ok()); // Valid!
    /// # Ok::<(), typed_ident::Error>(())
    /// ```
    #[inline]
    pub fn into_spanned_ident(self, span: Span) -> Result<Spanned<Ident<B, D, P>>, Error> {
        Ok(Spanned {
            label: self.into_boxed_ident()?,
            raw: false,
            span,
        })
    }

    /// Attempts to convert the current fragment buffer into a spanned raw
    /// [`Ident`].
    ///
    /// This may fail - a fragment isn't obviously a valid identifier, plus the
    /// fragment could be empty (which is never a valid identifier).
    ///
    /// # Errors
    ///
    /// Returns [`Error`] if the fragment does not satisfy the identifier
    /// character requirements. If the fragment is empty, this will return an
    /// `EmptyIdent` error kind. If an invalid character is found then a
    /// `InvalidFormat` error kind is returned, with [`byte_offset`] set to the
    /// byte index for the first invalid character.
    ///
    /// [`Error`]: crate::Error
    /// [`byte_offset`]: crate::Error::byte_offset
    ///
    /// # Examples
    ///
    /// Basic Usage:
    ///
    /// ```
    /// # use proc_macro2::Span;
    /// # use typed_ident::*;
    /// # use presets::unicode::hybrid::HybridFragmentBuf;
    /// let mut buffer = HybridFragmentBuf::new();
    /// assert!(buffer.into_spanned_ident_raw(Span::call_site()).is_err()); // Empty
    ///
    /// let mut buffer = HybridFragmentBuf::new();
    /// buffer.push('2')?;
    /// assert!(buffer.into_spanned_ident_raw(Span::call_site()).is_err()); // Invalid start character
    ///
    /// let mut buffer = HybridFragmentBuf::new();
    /// buffer.push('a')?;
    /// assert!(buffer.into_spanned_ident_raw(Span::call_site()).is_ok()); // Valid!
    /// # Ok::<(), typed_ident::Error>(())
    /// ```
    #[inline]
    pub fn into_spanned_ident_raw(self, span: Span) -> Result<Spanned<Ident<B, D, P>>, Error> {
        Ok(Spanned {
            label: self.into_boxed_ident()?,
            raw: true,
            span,
        })
    }
}

// -----------------------------------------------------------------------------
impl<B: Boundary, D: Delimiter, P: CasedProfile> Spanned<Ident<B, D, P>> {
    /// Returns a heap-allocated identifier, joined with the original identifier
    /// in a way that preserves chunk boundaries.
    ///
    /// This is equivalent to calling [`Ident::join`] on the spanned
    /// identifier's label, and then setting the new label.
    ///
    /// See [`Ident::join`] for more details.
    #[must_use = "this function returns an allocated identifier, it does not mutate the original"]
    #[inline]
    pub fn join<F>(&self, fragment: F) -> Result<Spanned<Ident<B, D, P>>, Error>
    where
        D: Default,
        F: IntoIntermediate<B, D, P>,
    {
        Ok(self.relabel(self.label.join(fragment)?))
    }

    /// Returns a heap-allocated identifier, joined with the original identifier
    /// in a way that preserves chunk boundaries.
    ///
    /// This is equivalent to calling [`Ident::join_with`] on the spanned
    /// identifier's label, and then setting the new label.
    ///
    /// See [`Ident::join_with`] for more details.
    #[must_use = "this function returns an allocated identifier, it does not mutate the original"]
    #[inline]
    pub fn join_with<F>(&self, fragment: F, delim: D) -> Result<Spanned<Ident<B, D, P>>, Error>
    where
        F: IntoIntermediate<B, D, P>,
    {
        Ok(self.relabel(self.label.join_with(fragment, delim)?))
    }

    /// Trims any decorative delimiters from the identifier.
    ///
    /// This is equivalent to calling [`Ident::trim_decorative_delims`] on the
    /// spanned identifier's label, and then setting the new label.
    ///
    /// See [`Ident::trim_decorative_delims`] for more details.
    #[must_use = "this returns the remaining sub-identifier as a new identifier, without modifying the original"]
    #[inline]
    pub fn trim_decorative_delims(&self) -> Self {
        self.relabel(self.label.trim_decorative_delims())
    }

    /// Trims any leading decorative delimiters from the identifier.
    ///
    /// This is equivalent to calling [`Ident::trim_leading_decorative_delims`]
    /// on the spanned identifier's label, and then setting the new label.
    ///
    /// See [`Ident::trim_leading_decorative_delims`] for more details.
    #[must_use = "this returns the remaining sub-identifier as a new identifier, without modifying the original"]
    #[inline]
    pub fn trim_leading_decorative_delims(&self) -> Self {
        self.relabel(self.label.trim_leading_decorative_delims())
    }

    /// Trims any trailing decorative delimiters from the identifier.
    ///
    /// This is equivalent to calling [`Ident::trim_trailing_decorative_delims`]
    /// on the spanned identifier's label, and then setting the new label.
    ///
    /// See [`Ident::trim_trailing_decorative_delims`] for more details.
    #[must_use = "this returns the remaining sub-identifier as a new identifier, without modifying the original"]
    #[inline]
    pub fn trim_trailing_decorative_delims(&self) -> Self {
        self.relabel(self.label.trim_trailing_decorative_delims())
    }

    /// Returns a heap-allocated identifier with the provided prefix and suffix
    /// attached to the original identifier.
    ///
    /// This is equivalent to calling [`Ident::with_circumfix`] on the spanned
    /// identifier's label, and then setting the new label.
    ///
    /// See [`Ident::with_circumfix`] for more details.
    #[must_use = "this function returns an allocated identifier, it does not mutate the original"]
    #[inline]
    pub fn with_circumfix<F1, F2>(
        &self,
        prefix: F1,
        suffix: F2,
    ) -> Result<Spanned<Ident<B, D, P>>, Error>
    where
        F1: IntoIntermediate<B, D, P>,
        F2: IntoIntermediate<B, D, P>,
    {
        Ok(self.relabel(self.label.with_circumfix(prefix, suffix)?))
    }

    /// Returns a heap-allocated identifier with the provided prefix attached to
    /// the original identifier.
    ///
    /// This is equivalent to calling [`Ident::with_prefix`] on the spanned
    /// identifier's label, and then setting the new label.
    ///
    /// See [`Ident::with_prefix`] for more details.
    #[must_use = "this function returns an allocated identifier, it does not mutate the original"]
    #[inline]
    pub fn with_prefix<F>(&self, prefix: F) -> Result<Spanned<Ident<B, D, P>>, Error>
    where
        F: IntoIntermediate<B, D, P>,
    {
        Ok(self.relabel(self.label.with_prefix(prefix)?))
    }

    /// Returns a heap-allocated identifier with the provided suffix attached to
    /// the original identifier.
    ///
    /// This is equivalent to calling [`Ident::with_suffix`] on the spanned
    /// identifier's label, and then setting the new label.
    ///
    /// See [`Ident::with_suffix`] for more details.
    #[must_use = "this function returns an allocated identifier, it does not mutate the original"]
    #[inline]
    pub fn with_suffix<F>(&self, suffix: F) -> Result<Spanned<Ident<B, D, P>>, Error>
    where
        F: IntoIntermediate<B, D, P>,
    {
        Ok(self.relabel(self.label.with_suffix(suffix)?))
    }
}

// -----------------------------------------------------------------------------
impl<B, D, P> Spanned<Ident<B, D, P>> {
    /// Zero-cost conversion into a different boxed, type-configured identifier.
    ///
    /// This is equivalent to calling [`Ident::convert`] on the spanned
    /// identifier's label, and then setting the new label.
    ///
    /// See [`Ident::convert`] for more details.
    #[must_use]
    #[inline]
    pub fn convert<B2, D2, P2>(&self) -> Spanned<Ident<B2, D2, P2>>
    where
        B2: Boundary,
        D: SubsetOf<D2>,
        P: SubsetOf<P2>,
    {
        Spanned {
            label: Ident::new_boxed_unchecked(self.label.to_string()),
            raw: self.raw,
            span: self.span,
        }
    }

    /// Returns whether or not this spanned identifier is raw.
    ///
    /// # Examples
    ///
    /// Basic Usage:
    ///
    /// ```
    /// # use proc_macro2::Span;
    /// # use typed_ident::presets::unicode::*;
    /// assert!(!SnakeIdent::new_spanned("ident", Span::call_site())?.is_raw());
    /// assert!(SnakeIdent::new_spanned_raw("ident", Span::call_site())?.is_raw());
    /// # Ok::<(), typed_ident::Error>(())
    /// ```
    #[must_use]
    #[inline]
    pub fn is_raw(&self) -> bool {
        self.raw
    }

    /// Converts the spanned identifier into a standard boxed identifier.
    ///
    /// # Examples
    ///
    /// Basic Usage:
    ///
    /// ```
    /// # use proc_macro2::Span;
    /// # use typed_ident::presets::unicode::*;
    /// let spanned_ident = SnakeIdent::new_spanned("ident", Span::call_site())?;
    /// let boxed_ident: Box<SnakeIdent> = spanned_ident.into_boxed_ident();
    /// # Ok::<(), typed_ident::Error>(())
    /// ```
    #[must_use]
    #[inline]
    pub fn into_boxed_ident(self) -> Box<Ident<B, D, P>> {
        self.label
    }

    /// Returns the label of a spanned identifier (the text part).
    ///
    /// # Examples
    ///
    /// Basic Usage:
    ///
    /// ```
    /// # use proc_macro2::Span;
    /// # use typed_ident::presets::unicode::*;
    /// let spanned_ident = SnakeIdent::new_spanned("ident", Span::call_site())?;
    /// assert_eq!(spanned_ident.label(), SnakeIdent::new("ident")?);
    /// # Ok::<(), typed_ident::Error>(())
    /// ```
    #[must_use]
    #[inline]
    pub fn label(&self) -> &Ident<B, D, P> {
        &self.label
    }

    #[inline]
    fn relabel<L>(&self, label: L) -> Self
    where
        L: Into<Box<Ident<B, D, P>>>,
    {
        Self {
            label: label.into(),
            raw: self.raw,
            span: self.span,
        }
    }

    /// Sets the label of a spanned identifier (the text part).
    ///
    /// # Examples
    ///
    /// Basic Usage:
    ///
    /// ```
    /// # use proc_macro2::Span;
    /// # use typed_ident::presets::unicode::*;
    /// let mut spanned_ident = SnakeIdent::new_spanned("ident", Span::call_site())?;
    /// spanned_ident.set_label(SnakeIdent::new("other")?);
    /// assert_eq!(spanned_ident.label(), "other");
    /// # Ok::<(), typed_ident::Error>(())
    /// ```
    #[inline]
    pub fn set_label<L>(&mut self, label: L)
    where
        L: Into<Box<Ident<B, D, P>>>,
    {
        self.label = label.into();
    }

    /// Sets the raw status of a spanned identifier.
    ///
    /// # Examples
    ///
    /// Basic Usage:
    ///
    /// ```
    /// # use proc_macro2::Span;
    /// # use typed_ident::presets::unicode::*;
    /// let mut spanned_ident = SnakeIdent::new_spanned("ident", Span::call_site())?;
    /// spanned_ident.set_raw(true);
    /// assert!(spanned_ident.is_raw());
    /// # Ok::<(), typed_ident::Error>(())
    /// ```
    #[inline]
    pub fn set_raw(&mut self, raw: bool) {
        self.raw = raw;
    }

    /// Sets the span of a spanned identifier.
    ///
    /// # Examples
    ///
    /// Basic Usage:
    ///
    /// ```
    /// # use proc_macro2::Span;
    /// # use typed_ident::presets::unicode::*;
    /// let mut spanned_ident = SnakeIdent::new_spanned("ident", Span::call_site())?;
    /// spanned_ident.set_span(Span::mixed_site());
    /// # Ok::<(), typed_ident::Error>(())
    /// ```
    #[inline]
    pub fn set_span(&mut self, span: Span) {
        self.span = span;
    }

    /// Gets the span of a spanned identifier.
    ///
    /// # Examples
    ///
    /// Basic Usage:
    ///
    /// ```
    /// # use proc_macro2::Span;
    /// # use typed_ident::presets::unicode::*;
    /// let spanned_ident = SnakeIdent::new_spanned("ident", Span::call_site())?;
    /// let span = spanned_ident.span();
    /// # Ok::<(), typed_ident::Error>(())
    /// ```
    #[must_use]
    #[inline]
    pub fn span(&self) -> Span {
        self.span
    }

    /// Attempts a fallible convert into a different boxed type-configured
    /// identifier.
    ///
    /// This is equivalent to calling [`Ident::try_convert`] on the spanned
    /// identifier's label, and then setting the new label.
    ///
    /// See [`Ident::try_convert`] for more details.
    #[inline]
    pub fn try_convert<B2, D2, P2>(&self) -> Result<Spanned<Ident<B2, D2, P2>>, Error>
    where
        B2: Boundary,
        D2: Delimiter,
        P2: CasedProfile,
    {
        Ok(Spanned {
            label: Ident::new_boxed(self.label.to_string())?,
            raw: self.raw,
            span: self.span,
        })
    }
}

// =============================================================================
// TRAIT IMPLS
// =============================================================================

// -----------------------------------------------------------------------------
impl<B1: Boundary, D1: Delimiter, P1: CasedProfile, B2, D2, P2> AsRef<Ident<B2, D2, P2>>
    for Spanned<Ident<B1, D1, P1>>
where
    B2: crate::syntax::Boundary,
    D1: crate::syntax::SubsetOf<D2>,
    P1: crate::syntax::SubsetOf<P2>,
{
    #[inline(always)]
    fn as_ref(&self) -> &Ident<B2, D2, P2> {
        self.label.cast()
    }
}

// -----------------------------------------------------------------------------
impl<B, D, P> core::ops::Deref for Spanned<Ident<B, D, P>> {
    type Target = Ident<B, D, P>;

    #[inline(always)]
    fn deref(&self) -> &Self::Target {
        &self.label
    }
}

// -----------------------------------------------------------------------------
impl<B: Boundary, D: Delimiter, P: CasedProfile> Identifier for Spanned<Ident<B, D, P>> {
    type Boundary = B;
    type Delimiter = D;
    type Profile = P;
}

// -----------------------------------------------------------------------------
impl Identifier for proc_macro2::Ident {
    type Boundary = boundary::Standard;
    type Delimiter = delimiter::LowLine;
    type Profile = profile::Mixed<profile::Unicode>;
}

// ---------------------------------------------------------------------
impl<B, D, P> core::fmt::Display for Spanned<Ident<B, D, P>> {
    #[inline]
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(self.as_str())
    }
}

// ---------------------------------------------------------------------
impl<I, B, D, P> core::ops::Index<I> for Spanned<Ident<B, D, P>>
where
    I: slice_index::SliceIndex<Fragment<B, D, P>>,
{
    type Output = Fragment<B, D, P>;

    #[inline(always)]
    fn index(&self, index: I) -> &Self::Output {
        index.index(self.as_fragment())
    }
}

// -----------------------------------------------------------------------------
impl<B: Boundary, D: Delimiter, P: CasedProfile> ToProcIdent for Spanned<Ident<B, D, P>>
where
    D: SubsetOf<delimiter::LowLine>,
    P: SubsetOf<profile::Mixed<profile::Unicode>>,
{
    #[inline]
    fn to_proc_ident(&self) -> proc_macro2::Ident {
        if self.raw {
            proc_macro2::Ident::new_raw(self.as_str(), self.span)
        } else {
            proc_macro2::Ident::new(self.as_str(), self.span)
        }
    }
}

// -----------------------------------------------------------------------------
impl<B: Boundary, D: Delimiter, P: CasedProfile>
    FromIntermediate<Spanned<Ident<B, D, P>>, Ident<B, D, P>> for proc_macro2::Ident
{
    #[inline(always)]
    fn from_intermediate(
        source: &Spanned<Ident<B, D, P>>,
        intermediate: String,
    ) -> Result<Self, Error> {
        Ok(match source.raw {
            false => proc_macro2::Ident::new(&intermediate, source.span),
            true => proc_macro2::Ident::new_raw(&intermediate, source.span),
        })
    }
}

// -----------------------------------------------------------------------------
impl<B: Boundary, D: Delimiter, P: CasedProfile>
    FromIntermediate<proc_macro2::Ident, Ident<B, D, P>> for proc_macro2::Ident
{
    #[inline(always)]
    fn from_intermediate(source: &proc_macro2::Ident, intermediate: String) -> Result<Self, Error> {
        Ok(match source.to_string().starts_with("r#") {
            false => proc_macro2::Ident::new(&intermediate, source.span()),
            true => proc_macro2::Ident::new_raw(&intermediate, source.span()),
        })
    }
}

// -----------------------------------------------------------------------------
impl ToTypedIdent for proc_macro2::Ident {
    #[inline]
    fn to_typed_ident(&self) -> Spanned<Ident<Self::Boundary, Self::Delimiter, Self::Profile>> {
        const RAW_IDENT_PREFIX: &str = "r#";
        let mut raw = false;
        let mut ident = self.to_string();
        if ident.starts_with(RAW_IDENT_PREFIX) {
            raw = true;
            ident.replace_range(0..RAW_IDENT_PREFIX.len(), "");
        }
        Spanned {
            label: Ident::new_boxed_unchecked(ident),
            raw,
            span: self.span(),
        }
    }
}

// -----------------------------------------------------------------------------
impl<B: Boundary, D: Delimiter, P: CasedProfile> TryFrom<&proc_macro2::Ident>
    for Spanned<Ident<B, D, P>>
{
    type Error = Error;

    fn try_from(value: &proc_macro2::Ident) -> Result<Self, Self::Error> {
        const RAW_IDENT_PREFIX: &str = "r#";
        let mut raw = false;
        let mut ident = value.to_string();
        if ident.starts_with(RAW_IDENT_PREFIX) {
            raw = true;
            ident.replace_range(0..RAW_IDENT_PREFIX.len(), "");
        }
        Ok(Spanned {
            label: Ident::new_boxed(ident)?,
            raw,
            span: value.span(),
        })
    }
}

// -----------------------------------------------------------------------------
impl<B: Boundary, D: Delimiter, P: CasedProfile> TryFrom<proc_macro2::Ident>
    for Spanned<Ident<B, D, P>>
{
    type Error = Error;

    #[inline(always)]
    fn try_from(value: proc_macro2::Ident) -> Result<Self, Self::Error> {
        TryFrom::try_from(&value)
    }
}

// -----------------------------------------------------------------------------
impl<B: Boundary, D: Delimiter, P: CasedProfile> From<&Spanned<Ident<B, D, P>>>
    for proc_macro2::Ident
where
    D: SubsetOf<delimiter::LowLine>,
    P: SubsetOf<profile::Mixed<profile::Unicode>>,
{
    #[inline(always)]
    fn from(ident: &Spanned<Ident<B, D, P>>) -> Self {
        ident.to_proc_ident()
    }
}

// -----------------------------------------------------------------------------
impl<B: Boundary, D: Delimiter, P: CasedProfile> From<Spanned<Ident<B, D, P>>>
    for proc_macro2::Ident
where
    D: SubsetOf<delimiter::LowLine>,
    P: SubsetOf<profile::Mixed<profile::Unicode>>,
{
    #[inline(always)]
    fn from(ident: Spanned<Ident<B, D, P>>) -> Self {
        From::from(&ident)
    }
}

// -----------------------------------------------------------------------------
impl<B: Boundary, D: Delimiter, P: CasedProfile> From<&Spanned<Ident<B, D, P>>> for TokenTree
where
    D: SubsetOf<delimiter::LowLine>,
    P: SubsetOf<profile::Mixed<profile::Unicode>>,
{
    #[inline]
    fn from(ident: &Spanned<Ident<B, D, P>>) -> Self {
        TokenTree::Ident(ident.into())
    }
}

// -----------------------------------------------------------------------------
impl<B: Boundary, D: Delimiter, P: CasedProfile> From<Spanned<Ident<B, D, P>>> for TokenTree
where
    D: SubsetOf<delimiter::LowLine>,
    P: SubsetOf<profile::Mixed<profile::Unicode>>,
{
    #[inline(always)]
    fn from(ident: Spanned<Ident<B, D, P>>) -> Self {
        From::from(&ident)
    }
}

// -----------------------------------------------------------------------------
#[cfg(feature = "quote")]
impl<B: Boundary, D: Delimiter, P: CasedProfile> quote::ToTokens for Spanned<Ident<B, D, P>>
where
    D: SubsetOf<delimiter::LowLine>,
    P: SubsetOf<profile::Mixed<profile::Unicode>>,
{
    #[inline]
    fn to_tokens(&self, tokens: &mut proc_macro2::TokenStream) {
        quote::TokenStreamExt::append(tokens, self);
    }
}

// =============================================================================
// TRAIT IMPLS: Convert (Spanned)
// =============================================================================

// -----------------------------------------------------------------------------
impl<B: Boundary, D: Delimiter, P: CasedProfile> ToLowerCamel for Spanned<Ident<B, D, P>> {
    #[inline]
    fn to_lower_camel<T>(&self) -> Result<T, Error>
    where
        T: FromIntermediate<Self, LowerCamelIdent<<P as Profile>::CharProfile>>,
    {
        T::from_intermediate(self, self.label.to_lower_camel()?)
    }
    #[inline]
    fn to_lower_camel_decorated<T>(&self) -> Result<T, Error>
    where
        T: FromIntermediate<Self, LowerCamelIdent<<P as Profile>::CharProfile>>,
    {
        T::from_intermediate(self, self.label.to_lower_camel_decorated()?)
    }
    #[inline]
    fn to_lower_camel_delimited<T>(&self) -> Result<T, Error>
    where
        T: FromIntermediate<Self, LowerCamelIdent<<P as Profile>::CharProfile>>,
    {
        T::from_intermediate(self, self.label.to_lower_camel_delimited()?)
    }
}

// -----------------------------------------------------------------------------
impl<B: Boundary, D: Delimiter, P: CasedProfile> ToLowerHybrid for Spanned<Ident<B, D, P>> {
    #[inline]
    fn to_lower_hybrid<T>(&self, default_delim: AsciiFlatLine) -> Result<T, Error>
    where
        T: FromIntermediate<Self, LowerHybridIdent<<P as Profile>::CharProfile>>,
    {
        T::from_intermediate(self, self.label.to_lower_hybrid(default_delim)?)
    }
    #[inline]
    fn to_lower_hybrid_decorated<T>(&self, default_delim: AsciiFlatLine) -> Result<T, Error>
    where
        T: FromIntermediate<Self, LowerHybridIdent<<P as Profile>::CharProfile>>,
    {
        T::from_intermediate(self, self.label.to_lower_hybrid_decorated(default_delim)?)
    }
    #[inline]
    fn to_lower_hybrid_delimited<T>(&self, default_delim: AsciiFlatLine) -> Result<T, Error>
    where
        T: FromIntermediate<Self, LowerHybridIdent<<P as Profile>::CharProfile>>,
    {
        T::from_intermediate(self, self.label.to_lower_hybrid_delimited(default_delim)?)
    }
}

// -----------------------------------------------------------------------------
impl<B: Boundary, D: Delimiter, P: CasedProfile> ToLowerKebab for Spanned<Ident<B, D, P>> {
    #[inline]
    fn to_lower_kebab<T>(&self) -> Result<T, Error>
    where
        T: FromIntermediate<Self, LowerKebabIdent<<P as Profile>::CharProfile>>,
    {
        T::from_intermediate(self, self.label.to_lower_kebab()?)
    }
    #[inline]
    fn to_lower_kebab_decorated<T>(&self) -> Result<T, Error>
    where
        T: FromIntermediate<Self, LowerKebabIdent<<P as Profile>::CharProfile>>,
    {
        T::from_intermediate(self, self.label.to_lower_kebab_decorated()?)
    }
}

// -----------------------------------------------------------------------------
impl<B: Boundary, D: Delimiter, P: CasedProfile> ToLowerSnake for Spanned<Ident<B, D, P>> {
    #[inline]
    fn to_lower_snake<T>(&self) -> Result<T, Error>
    where
        T: FromIntermediate<Self, LowerSnakeIdent<<P as Profile>::CharProfile>>,
    {
        T::from_intermediate(self, self.label.to_lower_snake()?)
    }
    #[inline]
    fn to_lower_snake_decorated<T>(&self) -> Result<T, Error>
    where
        T: FromIntermediate<Self, LowerSnakeIdent<<P as Profile>::CharProfile>>,
    {
        T::from_intermediate(self, self.label.to_lower_snake_decorated()?)
    }
}

// -----------------------------------------------------------------------------
impl<B: Boundary, D: Delimiter, P: CasedProfile> ToUpperCamel for Spanned<Ident<B, D, P>> {
    #[inline]
    fn to_upper_camel<T>(&self) -> Result<T, Error>
    where
        T: FromIntermediate<Self, UpperCamelIdent<<P as Profile>::CharProfile>>,
    {
        T::from_intermediate(self, self.label.to_upper_camel()?)
    }
    #[inline]
    fn to_upper_camel_decorated<T>(&self) -> Result<T, Error>
    where
        T: FromIntermediate<Self, UpperCamelIdent<<P as Profile>::CharProfile>>,
    {
        T::from_intermediate(self, self.label.to_upper_camel_decorated()?)
    }
    #[inline]
    fn to_upper_camel_delimited<T>(&self) -> Result<T, Error>
    where
        T: FromIntermediate<Self, UpperCamelIdent<<P as Profile>::CharProfile>>,
    {
        T::from_intermediate(self, self.label.to_upper_camel_delimited()?)
    }
}

// -----------------------------------------------------------------------------
impl<B: Boundary, D: Delimiter, P: CasedProfile> ToUpperHybrid for Spanned<Ident<B, D, P>> {
    #[inline]
    fn to_upper_hybrid<T>(&self, default_delim: AsciiFlatLine) -> Result<T, Error>
    where
        T: FromIntermediate<Self, UpperHybridIdent<<P as Profile>::CharProfile>>,
    {
        T::from_intermediate(self, self.label.to_upper_hybrid(default_delim)?)
    }
    #[inline]
    fn to_upper_hybrid_decorated<T>(&self, default_delim: AsciiFlatLine) -> Result<T, Error>
    where
        T: FromIntermediate<Self, UpperHybridIdent<<P as Profile>::CharProfile>>,
    {
        T::from_intermediate(self, self.label.to_upper_hybrid_decorated(default_delim)?)
    }
    #[inline]
    fn to_upper_hybrid_delimited<T>(&self, default_delim: AsciiFlatLine) -> Result<T, Error>
    where
        T: FromIntermediate<Self, UpperHybridIdent<<P as Profile>::CharProfile>>,
    {
        T::from_intermediate(self, self.label.to_upper_hybrid_delimited(default_delim)?)
    }
}

// -----------------------------------------------------------------------------
impl<B: Boundary, D: Delimiter, P: CasedProfile> ToUpperKebab for Spanned<Ident<B, D, P>> {
    #[inline]
    fn to_upper_kebab<T>(&self) -> Result<T, Error>
    where
        T: FromIntermediate<Self, UpperKebabIdent<<P as Profile>::CharProfile>>,
    {
        T::from_intermediate(self, self.label.to_upper_kebab()?)
    }
    #[inline]
    fn to_upper_kebab_decorated<T>(&self) -> Result<T, Error>
    where
        T: FromIntermediate<Self, UpperKebabIdent<<P as Profile>::CharProfile>>,
    {
        T::from_intermediate(self, self.label.to_upper_kebab_decorated()?)
    }
}

// -----------------------------------------------------------------------------
impl<B: Boundary, D: Delimiter, P: CasedProfile> ToUpperSnake for Spanned<Ident<B, D, P>> {
    #[inline]
    fn to_upper_snake<T>(&self) -> Result<T, Error>
    where
        T: FromIntermediate<Self, UpperSnakeIdent<<P as Profile>::CharProfile>>,
    {
        T::from_intermediate(self, self.label.to_upper_snake()?)
    }
    #[inline]
    fn to_upper_snake_decorated<T>(&self) -> Result<T, Error>
    where
        T: FromIntermediate<Self, UpperSnakeIdent<<P as Profile>::CharProfile>>,
    {
        T::from_intermediate(self, self.label.to_upper_snake_decorated()?)
    }
}

// =============================================================================
// TRAIT IMPLS: Convert (Spanned)
// =============================================================================

// -----------------------------------------------------------------------------
impl ToLowerCamel for proc_macro2::Ident {
    #[inline]
    fn to_lower_camel<T>(&self) -> Result<T, Error>
    where
        T: FromIntermediate<Self, LowerCamelIdent<Unicode>>,
    {
        T::from_intermediate(self, self.to_typed_ident().to_lower_camel()?)
    }
    #[inline]
    fn to_lower_camel_decorated<T>(&self) -> Result<T, Error>
    where
        T: FromIntermediate<Self, LowerCamelIdent<Unicode>>,
    {
        T::from_intermediate(self, self.to_typed_ident().to_lower_camel_decorated()?)
    }
    #[inline]
    fn to_lower_camel_delimited<T>(&self) -> Result<T, Error>
    where
        T: FromIntermediate<Self, LowerCamelIdent<Unicode>>,
    {
        T::from_intermediate(self, self.to_typed_ident().to_lower_camel_delimited()?)
    }
}

// -----------------------------------------------------------------------------
impl ToLowerHybrid for proc_macro2::Ident {
    #[inline]
    fn to_lower_hybrid<T>(&self, default_delim: AsciiFlatLine) -> Result<T, Error>
    where
        T: FromIntermediate<Self, LowerHybridIdent<Unicode>>,
    {
        T::from_intermediate(self, self.to_typed_ident().to_lower_hybrid(default_delim)?)
    }
    #[inline]
    fn to_lower_hybrid_decorated<T>(&self, default_delim: AsciiFlatLine) -> Result<T, Error>
    where
        T: FromIntermediate<Self, LowerHybridIdent<Unicode>>,
    {
        T::from_intermediate(
            self,
            self.to_typed_ident()
                .to_lower_hybrid_decorated(default_delim)?,
        )
    }
    #[inline]
    fn to_lower_hybrid_delimited<T>(&self, default_delim: AsciiFlatLine) -> Result<T, Error>
    where
        T: FromIntermediate<Self, LowerHybridIdent<Unicode>>,
    {
        T::from_intermediate(
            self,
            self.to_typed_ident()
                .to_lower_hybrid_delimited(default_delim)?,
        )
    }
}

// -----------------------------------------------------------------------------
impl ToLowerKebab for proc_macro2::Ident {
    #[inline]
    fn to_lower_kebab<T>(&self) -> Result<T, Error>
    where
        T: FromIntermediate<Self, LowerKebabIdent<Unicode>>,
    {
        T::from_intermediate(self, self.to_typed_ident().to_lower_kebab()?)
    }
    #[inline]
    fn to_lower_kebab_decorated<T>(&self) -> Result<T, Error>
    where
        T: FromIntermediate<Self, LowerKebabIdent<Unicode>>,
    {
        T::from_intermediate(self, self.to_typed_ident().to_lower_kebab_decorated()?)
    }
}

// -----------------------------------------------------------------------------
impl ToLowerSnake for proc_macro2::Ident {
    #[inline]
    fn to_lower_snake<T>(&self) -> Result<T, Error>
    where
        T: FromIntermediate<Self, LowerSnakeIdent<Unicode>>,
    {
        T::from_intermediate(self, self.to_typed_ident().to_lower_snake()?)
    }
    #[inline]
    fn to_lower_snake_decorated<T>(&self) -> Result<T, Error>
    where
        T: FromIntermediate<Self, LowerSnakeIdent<Unicode>>,
    {
        T::from_intermediate(self, self.to_typed_ident().to_lower_snake_decorated()?)
    }
}

// -----------------------------------------------------------------------------
impl ToUpperCamel for proc_macro2::Ident {
    #[inline]
    fn to_upper_camel<T>(&self) -> Result<T, Error>
    where
        T: FromIntermediate<Self, UpperCamelIdent<Unicode>>,
    {
        T::from_intermediate(self, self.to_typed_ident().to_upper_camel()?)
    }
    #[inline]
    fn to_upper_camel_decorated<T>(&self) -> Result<T, Error>
    where
        T: FromIntermediate<Self, UpperCamelIdent<Unicode>>,
    {
        T::from_intermediate(self, self.to_typed_ident().to_upper_camel_decorated()?)
    }
    #[inline]
    fn to_upper_camel_delimited<T>(&self) -> Result<T, Error>
    where
        T: FromIntermediate<Self, UpperCamelIdent<Unicode>>,
    {
        T::from_intermediate(self, self.to_typed_ident().to_upper_camel_delimited()?)
    }
}

// -----------------------------------------------------------------------------
impl ToUpperHybrid for proc_macro2::Ident {
    #[inline]
    fn to_upper_hybrid<T>(&self, default_delim: AsciiFlatLine) -> Result<T, Error>
    where
        T: FromIntermediate<Self, UpperHybridIdent<Unicode>>,
    {
        T::from_intermediate(self, self.to_typed_ident().to_upper_hybrid(default_delim)?)
    }
    #[inline]
    fn to_upper_hybrid_decorated<T>(&self, default_delim: AsciiFlatLine) -> Result<T, Error>
    where
        T: FromIntermediate<Self, UpperHybridIdent<Unicode>>,
    {
        T::from_intermediate(
            self,
            self.to_typed_ident()
                .to_upper_hybrid_decorated(default_delim)?,
        )
    }
    #[inline]
    fn to_upper_hybrid_delimited<T>(&self, default_delim: AsciiFlatLine) -> Result<T, Error>
    where
        T: FromIntermediate<Self, UpperHybridIdent<Unicode>>,
    {
        T::from_intermediate(
            self,
            self.to_typed_ident()
                .to_upper_hybrid_delimited(default_delim)?,
        )
    }
}

// -----------------------------------------------------------------------------
impl ToUpperKebab for proc_macro2::Ident {
    #[inline]
    fn to_upper_kebab<T>(&self) -> Result<T, Error>
    where
        T: FromIntermediate<Self, UpperKebabIdent<Unicode>>,
    {
        T::from_intermediate(self, self.to_typed_ident().to_upper_kebab()?)
    }
    #[inline]
    fn to_upper_kebab_decorated<T>(&self) -> Result<T, Error>
    where
        T: FromIntermediate<Self, UpperKebabIdent<Unicode>>,
    {
        T::from_intermediate(self, self.to_typed_ident().to_upper_kebab_decorated()?)
    }
}

// -----------------------------------------------------------------------------
impl ToUpperSnake for proc_macro2::Ident {
    #[inline]
    fn to_upper_snake<T>(&self) -> Result<T, Error>
    where
        T: FromIntermediate<Self, UpperSnakeIdent<Unicode>>,
    {
        T::from_intermediate(self, self.to_typed_ident().to_upper_snake()?)
    }
    #[inline]
    fn to_upper_snake_decorated<T>(&self) -> Result<T, Error>
    where
        T: FromIntermediate<Self, UpperSnakeIdent<Unicode>>,
    {
        T::from_intermediate(self, self.to_typed_ident().to_upper_snake_decorated()?)
    }
}
