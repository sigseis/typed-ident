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
pub struct SegmentedDisplay<'a, D, P = ()> {
    string: &'a str,
    formatter: fn(&'a str, P) -> D,
    parameter: P,
}

// -----------------------------------------------------------------------------
pub type LowerCamel<'a> = SegmentedDisplay<'a, crate::fmt::bounded::LowerCamel<'a>>;
pub type LowerCamelDecorated<'a> =
    SegmentedDisplay<'a, crate::fmt::bounded::LowerCamelDecorated<'a>>;
pub type LowerCamelDelimited<'a> =
    SegmentedDisplay<'a, crate::fmt::bounded::LowerCamelDelimited<'a>>;
pub type LowerKebab<'a> = SegmentedDisplay<'a, crate::fmt::delimited::LowerKebab<'a>>;
pub type LowerKebabDecorated<'a> =
    SegmentedDisplay<'a, crate::fmt::delimited::LowerKebabDecorated<'a>>;
pub type LowerSnake<'a> = SegmentedDisplay<'a, crate::fmt::delimited::LowerSnake<'a>>;
pub type LowerSnakeDecorated<'a> =
    SegmentedDisplay<'a, crate::fmt::delimited::LowerSnakeDecorated<'a>>;
pub type UpperCamel<'a> = SegmentedDisplay<'a, crate::fmt::bounded::UpperCamel<'a>>;
pub type UpperCamelDecorated<'a> =
    SegmentedDisplay<'a, crate::fmt::bounded::UpperCamelDecorated<'a>>;
pub type UpperCamelDelimited<'a> =
    SegmentedDisplay<'a, crate::fmt::bounded::UpperCamelDelimited<'a>>;
pub type UpperKebab<'a> = SegmentedDisplay<'a, crate::fmt::delimited::UpperKebab<'a>>;
pub type UpperKebabDecorated<'a> =
    SegmentedDisplay<'a, crate::fmt::delimited::UpperKebabDecorated<'a>>;
pub type UpperSnake<'a> = SegmentedDisplay<'a, crate::fmt::delimited::UpperSnake<'a>>;
pub type UpperSnakeDecorated<'a> =
    SegmentedDisplay<'a, crate::fmt::delimited::UpperSnakeDecorated<'a>>;

// -----------------------------------------------------------------------------
pub type LowerHybrid<'a> =
    SegmentedDisplay<'a, crate::fmt::bounded::LowerHybrid<'a>, AsciiFlatLine>;
pub type LowerHybridDecorated<'a> =
    SegmentedDisplay<'a, crate::fmt::bounded::LowerHybridDecorated<'a>, AsciiFlatLine>;
pub type LowerHybridDelimited<'a> =
    SegmentedDisplay<'a, crate::fmt::bounded::LowerHybridDelimited<'a>, AsciiFlatLine>;
pub type UpperHybrid<'a> =
    SegmentedDisplay<'a, crate::fmt::bounded::UpperHybrid<'a>, AsciiFlatLine>;
pub type UpperHybridDecorated<'a> =
    SegmentedDisplay<'a, crate::fmt::bounded::UpperHybridDecorated<'a>, AsciiFlatLine>;
pub type UpperHybridDelimited<'a> =
    SegmentedDisplay<'a, crate::fmt::bounded::UpperHybridDelimited<'a>, AsciiFlatLine>;

// =============================================================================
// IMPLS
// =============================================================================

// -----------------------------------------------------------------------------
impl<'a, D: core::fmt::Display, P> SegmentedDisplay<'a, D, P> {
    #[inline(always)]
    pub fn new(s: &'a str, formatter: fn(&'a str, P) -> D) -> Self
    where
        P: Default,
    {
        Self::with_param(s, P::default(), formatter)
    }
    #[inline(always)]
    pub fn with_param(s: &'a str, parameter: P, formatter: fn(&'a str, P) -> D) -> Self {
        Self {
            string: s,
            formatter,
            parameter,
        }
    }
}

// =============================================================================
// TRAIT IMPLS
// =============================================================================

// -----------------------------------------------------------------------------
impl<'a, D: core::fmt::Display, P: Copy> core::fmt::Display for SegmentedDisplay<'a, D, P> {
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
            write!(f, "{}", (self.formatter)(left, self.parameter))?;
            string = right;
        }
        Ok(())
    }
}
