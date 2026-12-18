// =============================================================================
// USES
// =============================================================================

// -----------------------------------------------------------------------------
use crate::Ident;
use crate::fmt::bounded::Writer;
use crate::fragment::StrSegments;
use crate::syntax::boundary::Standard;
use crate::syntax::{Boundary, CasedProfile, CharProfile, Delimiter, Profile};

// =============================================================================
// TYPES
// =============================================================================

// -----------------------------------------------------------------------------
pub(super) struct Decorated<'a, const UPPER: bool> {
    alternative_delim: Option<char>,
    default_delim: char,
    format: fn(&Self, &mut core::fmt::Formatter<'_>) -> core::fmt::Result,
    ident: &'a str,
}

// =============================================================================
// IMPLS
// =============================================================================

// -----------------------------------------------------------------------------
impl<'a, const UPPER: bool> Decorated<'a, UPPER> {
    fn format<B: Boundary, D: Delimiter, P: CharProfile>(
        &self,
        f: &mut core::fmt::Formatter<'_>,
    ) -> core::fmt::Result {
        let writer = Writer::<UPPER>::new(f);
        writer.write_decorated::<Standard, P>(
            &mut StrSegments::<B, D, P::Segmentation>::new(self.ident),
            self.default_delim,
            self.alternative_delim,
        )
    }
    pub(crate) fn new<B: Boundary, D: Delimiter, P: CasedProfile>(
        ident: &'a Ident<B, D, P>,
        default_delim: char,
        alternative_delim: Option<char>,
    ) -> Self {
        Self {
            alternative_delim,
            default_delim,
            format: Self::format::<B, D, <P as Profile>::CharProfile>,
            ident: ident.as_str(),
        }
    }
}

// =============================================================================
// TRAIT IMPLS
// =============================================================================

// -----------------------------------------------------------------------------
impl<'a, const UPPER: bool> core::fmt::Display for Decorated<'a, UPPER> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        (self.format)(self, f)
    }
}
