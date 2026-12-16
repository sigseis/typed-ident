// =============================================================================
// USES
// =============================================================================

// -----------------------------------------------------------------------------
use crate::str::is_valid_char;
use crate::syntax::delimiter::AsciiFlatLine;

// =============================================================================
// TYPES
// =============================================================================

// -----------------------------------------------------------------------------
pub struct SegmentedHybridDisplay<'a, D> {
    string: &'a str,
    formatter: fn(&'a str, AsciiFlatLine) -> D,
    default_delim: AsciiFlatLine,
}

// -----------------------------------------------------------------------------
pub type LowerHybrid<'a> = SegmentedHybridDisplay<'a, crate::fmt::bounded::LowerHybrid<'a>>;
pub type LowerHybridDecorated<'a> =
    SegmentedHybridDisplay<'a, crate::fmt::bounded::LowerHybridDecorated<'a>>;
pub type LowerHybridDelimited<'a> =
    SegmentedHybridDisplay<'a, crate::fmt::bounded::LowerHybridDelimited<'a>>;
pub type UpperHybrid<'a> = SegmentedHybridDisplay<'a, crate::fmt::bounded::UpperHybrid<'a>>;
pub type UpperHybridDecorated<'a> =
    SegmentedHybridDisplay<'a, crate::fmt::bounded::UpperHybridDecorated<'a>>;
pub type UpperHybridDelimited<'a> =
    SegmentedHybridDisplay<'a, crate::fmt::bounded::UpperHybridDelimited<'a>>;

// =============================================================================
// IMPLS
// =============================================================================

// -----------------------------------------------------------------------------
impl<'a, D: core::fmt::Display> SegmentedHybridDisplay<'a, D> {
    #[inline(always)]
    pub fn new(
        s: &'a str,
        default_delim: AsciiFlatLine,
        formatter: fn(&'a str, AsciiFlatLine) -> D,
    ) -> Self {
        Self {
            string: s,
            formatter,
            default_delim,
        }
    }
}

// =============================================================================
// TRAIT IMPLS
// =============================================================================

// -----------------------------------------------------------------------------
impl<'a, D: core::fmt::Display> core::fmt::Display for SegmentedHybridDisplay<'a, D> {
    #[inline]
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let mut string = self.string;
        while !string.is_empty() {
            // See if there's any invalid chars to skip at the beginning.
            let (left, right) = string
                .find(|c: char| is_valid_char(c))
                .map(|idx| string.split_at(idx))
                .unwrap_or((string, ""));
            if !left.is_empty() {
                f.write_str(left)?;
                string = right;
                continue;
            }

            // Find the next invalid char we should omit from the operation.
            let (left, right) = string
                .find(|c: char| !is_valid_char(c))
                .map(|idx| string.split_at(idx))
                .unwrap_or((string, ""));
            write!(f, "{}", (self.formatter)(left, self.default_delim))?;
            string = right;
        }
        Ok(())
    }
}
