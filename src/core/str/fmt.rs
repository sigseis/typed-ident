//! Format conversion to another cased format.
//!
//! This module works similarly to the regular `Ident` traits, except that
//! they're standing functions, and the boundary does not come from `Ident`.
//!
//! For more details on the different formats, see the non-str [`fmt`] module.
//!
//! To see how these variants of the formatting functions react to invalid
//! characters (like whitespace), see the [`str::fmt`] module.
//!
//! [`fmt`]: crate::fmt
//! [`str::fmt`]: crate::str::fmt

// =============================================================================
// USES
// =============================================================================

// -----------------------------------------------------------------------------
use crate::str::cast_as_ident_with;
use crate::str::segmented_display::{
    LowerCamel, LowerCamelDecorated, LowerCamelDelimited, LowerHybrid, LowerHybridDecorated,
    LowerHybridDelimited, LowerKebab, LowerKebabDecorated, LowerSnake, LowerSnakeDecorated,
    SegmentedDisplay, UpperCamel, UpperCamelDecorated, UpperCamelDelimited, UpperHybrid,
    UpperHybridDecorated, UpperHybridDelimited, UpperKebab, UpperKebabDecorated, UpperSnake,
    UpperSnakeDecorated,
};
use crate::syntax::boundary::{Boundary, Standard};
use crate::syntax::delimiter::AsciiFlatLine;

// =============================================================================
// FUNCTIONS
// =============================================================================

/// Formats an identifier in lower-camel format, using canonical form.
///
/// See the [`fmt`] module for more details.
///
/// [`fmt`]: crate::fmt
///
/// # Examples
///
/// Basic Usage:
///
/// ```
/// assert_eq!(
///     typed_ident::str::fmt::as_lower_camel("__lower__camelCase__").to_string(),
///     "lowerCamelCase",
/// );
/// assert_eq!(
///     typed_ident::str::fmt::as_lower_camel("_-lower-_hybridCase-_").to_string(),
///     "lowerHybridCase",
/// );
/// assert_eq!(
///     typed_ident::str::fmt::as_lower_camel("--lower--kebab-case--").to_string(),
///     "lowerKebabCase",
/// );
/// assert_eq!(
///     typed_ident::str::fmt::as_lower_camel("__lower__snake_case__").to_string(),
///     "lowerSnakeCase",
/// );
/// assert_eq!(
///     typed_ident::str::fmt::as_lower_camel("__Upper__CamelCase__").to_string(),
///     "upperCamelCase",
/// );
/// assert_eq!(
///     typed_ident::str::fmt::as_lower_camel("-_Upper_-HybridCase_-").to_string(),
///     "upperHybridCase",
/// );
/// assert_eq!(
///     typed_ident::str::fmt::as_lower_camel("--UPPER--KEBAB-CASE--").to_string(),
///     "upperKebabCase",
/// );
/// assert_eq!(
///     typed_ident::str::fmt::as_lower_camel("__UPPER__SNAKE_CASE__").to_string(),
///     "upperSnakeCase",
/// );
/// ```
///
/// This form *WILL* attempt to validate the first character to
/// ensure it could be considered a valid identifier.
///
/// ```
/// assert_eq!(
///     typed_ident::str::fmt::as_lower_camel("_____").to_string(),
///     "_"
/// );
/// assert_eq!(
///     typed_ident::str::fmt::as_lower_camel("__2__Example__Camel__").to_string(),
///     "_2ExampleCamel"
/// );
/// ```
#[inline(always)]
#[must_use = "formatting operations return displayable types, the original string is unmodified"]
pub fn as_lower_camel(s: &str) -> LowerCamel<'_> {
    as_lower_camel_with::<Standard>(s)
}

/// Formats an identifier in lower-camel format, using decorated form.
///
/// See the [`fmt`] module for more details.
///
/// [`fmt`]: crate::fmt
///
/// # Examples
///
/// Basic Usage:
///
/// ```
/// assert_eq!(
///     typed_ident::str::fmt::as_lower_camel_decorated("__lower__camelCase__").to_string(),
///     "__lower__camelCase__",
/// );
/// assert_eq!(
///     typed_ident::str::fmt::as_lower_camel_decorated("_-lower-_hybridCase-_").to_string(),
///     "__lower__hybridCase__",
/// );
/// assert_eq!(
///     typed_ident::str::fmt::as_lower_camel_decorated("--lower--kebab-case--").to_string(),
///     "__lower__kebabCase__",
/// );
/// assert_eq!(
///     typed_ident::str::fmt::as_lower_camel_decorated("__lower__snake_case__").to_string(),
///     "__lower__snakeCase__",
/// );
/// assert_eq!(
///     typed_ident::str::fmt::as_lower_camel_decorated("__Upper__CamelCase__").to_string(),
///     "__upper__camelCase__",
/// );
/// assert_eq!(
///     typed_ident::str::fmt::as_lower_camel_decorated("-_Upper_-HybridCase_-").to_string(),
///     "__upper__hybridCase__",
/// );
/// assert_eq!(
///     typed_ident::str::fmt::as_lower_camel_decorated("--UPPER--KEBAB-CASE--").to_string(),
///     "__upper__kebabCase__",
/// );
/// assert_eq!(
///     typed_ident::str::fmt::as_lower_camel_decorated("__UPPER__SNAKE_CASE__").to_string(),
///     "__upper__snakeCase__",
/// );
/// ```
#[inline(always)]
#[must_use = "formatting operations return displayable types, the original string is unmodified"]
pub fn as_lower_camel_decorated(s: &str) -> LowerCamelDecorated<'_> {
    as_lower_camel_decorated_with::<Standard>(s)
}

/// Formats an identifier in lower-camel format, using delimited form.
///
/// See the [`fmt`] module for more details.
///
/// [`fmt`]: crate::fmt
///
/// # Examples
///
/// Basic Usage:
///
/// ```
/// assert_eq!(
///     typed_ident::str::fmt::as_lower_camel_delimited("__lower__camelCase__").to_string(),
///     "__lower__camelCase__",
/// );
/// assert_eq!(
///     typed_ident::str::fmt::as_lower_camel_delimited("_-lower-_hybridCase-_").to_string(),
///     "__lower__hybridCase__",
/// );
/// assert_eq!(
///     typed_ident::str::fmt::as_lower_camel_delimited("--lower--kebab-case--").to_string(),
///     "__lower__kebab_case__",
/// );
/// assert_eq!(
///     typed_ident::str::fmt::as_lower_camel_delimited("__lower__snake_case__").to_string(),
///     "__lower__snake_case__",
/// );
/// assert_eq!(
///     typed_ident::str::fmt::as_lower_camel_delimited("__Upper__CamelCase__").to_string(),
///     "__upper__camelCase__",
/// );
/// assert_eq!(
///     typed_ident::str::fmt::as_lower_camel_delimited("-_Upper_-HybridCase_-").to_string(),
///     "__upper__hybridCase__",
/// );
/// assert_eq!(
///     typed_ident::str::fmt::as_lower_camel_delimited("--UPPER--KEBAB-CASE--").to_string(),
///     "__upper__kebab_case__",
/// );
/// assert_eq!(
///     typed_ident::str::fmt::as_lower_camel_delimited("__UPPER__SNAKE_CASE__").to_string(),
///     "__upper__snake_case__",
/// );
/// ```
#[inline(always)]
#[must_use = "formatting operations return displayable types, the original string is unmodified"]
pub fn as_lower_camel_delimited(s: &str) -> LowerCamelDelimited<'_> {
    as_lower_camel_delimited_with::<Standard>(s)
}

/// Formats an identifier in lower-hybrid format, using canonical form.
///
/// See the [`fmt`] module for more details.
///
/// [`fmt`]: crate::fmt
///
/// # Examples
///
/// Basic Usage:
///
/// ```
/// # use typed_ident::syntax::delimiter::AsciiFlatLine;
/// assert_eq!(
///     typed_ident::str::fmt::as_lower_hybrid("__lower__camelCase__", AsciiFlatLine::LowLine).to_string(),
///     "lowerCamelCase",
/// );
/// assert_eq!(
///     typed_ident::str::fmt::as_lower_hybrid("_-lower-_hybridCase-_", AsciiFlatLine::LowLine).to_string(),
///     "lowerHybridCase",
/// );
/// assert_eq!(
///     typed_ident::str::fmt::as_lower_hybrid("--lower--kebab-case--", AsciiFlatLine::LowLine).to_string(),
///     "lowerKebabCase",
/// );
/// assert_eq!(
///     typed_ident::str::fmt::as_lower_hybrid("__lower__snake_case__", AsciiFlatLine::LowLine).to_string(),
///     "lowerSnakeCase",
/// );
/// assert_eq!(
///     typed_ident::str::fmt::as_lower_hybrid("__Upper__CamelCase__", AsciiFlatLine::LowLine).to_string(),
///     "upperCamelCase",
/// );
/// assert_eq!(
///     typed_ident::str::fmt::as_lower_hybrid("-_Upper_-HybridCase_-", AsciiFlatLine::LowLine).to_string(),
///     "upperHybridCase",
/// );
/// assert_eq!(
///     typed_ident::str::fmt::as_lower_hybrid("--UPPER--KEBAB-CASE--", AsciiFlatLine::LowLine).to_string(),
///     "upperKebabCase",
/// );
/// assert_eq!(
///     typed_ident::str::fmt::as_lower_hybrid("__UPPER__SNAKE_CASE__", AsciiFlatLine::LowLine).to_string(),
///     "upperSnakeCase",
/// );
/// ```
///
/// This form *WILL* attempt to validate the first character to
/// ensure it could be considered a valid identifier.
///
/// ```
/// # use typed_ident::syntax::delimiter::AsciiFlatLine;
/// assert_eq!(
///     typed_ident::str::fmt::as_lower_hybrid("_____", AsciiFlatLine::LowLine).to_string(),
///     "_"
/// );
/// assert_eq!(
///     typed_ident::str::fmt::as_lower_hybrid("__2__Example__Camel__", AsciiFlatLine::LowLine).to_string(),
///     "_2ExampleCamel"
/// );
/// ```
#[inline(always)]
#[must_use = "formatting operations return displayable types, the original string is unmodified"]
pub fn as_lower_hybrid(s: &str, default_delim: AsciiFlatLine) -> LowerHybrid<'_> {
    as_lower_hybrid_with::<Standard>(s, default_delim)
}

/// Formats an identifier in lower-hybrid format, using decorated form.
///
/// See the [`fmt`] module for more details.
///
/// [`fmt`]: crate::fmt
///
/// # Examples
///
/// Basic Usage:
///
/// ```
/// # use typed_ident::syntax::delimiter::AsciiFlatLine;
/// assert_eq!(
///     typed_ident::str::fmt::as_lower_hybrid_decorated("__lower__camelCase__", AsciiFlatLine::LowLine).to_string(),
///     "__lower__camelCase__",
/// );
/// assert_eq!(
///     typed_ident::str::fmt::as_lower_hybrid_decorated("_-lower-_hybridCase-_", AsciiFlatLine::LowLine).to_string(),
///     "_-lower-_hybridCase-_",
/// );
/// assert_eq!(
///     typed_ident::str::fmt::as_lower_hybrid_decorated("--lower--kebab-case--", AsciiFlatLine::LowLine).to_string(),
///     "--lower--kebabCase--",
/// );
/// assert_eq!(
///     typed_ident::str::fmt::as_lower_hybrid_decorated("__lower__snake_case__", AsciiFlatLine::LowLine).to_string(),
///     "__lower__snakeCase__",
/// );
/// assert_eq!(
///     typed_ident::str::fmt::as_lower_hybrid_decorated("__Upper__CamelCase__", AsciiFlatLine::LowLine).to_string(),
///     "__upper__camelCase__",
/// );
/// assert_eq!(
///     typed_ident::str::fmt::as_lower_hybrid_decorated("-_Upper_-HybridCase_-", AsciiFlatLine::LowLine).to_string(),
///     "-_upper_-hybridCase_-",
/// );
/// assert_eq!(
///     typed_ident::str::fmt::as_lower_hybrid_decorated("--UPPER--KEBAB-CASE--", AsciiFlatLine::LowLine).to_string(),
///     "--upper--kebabCase--",
/// );
/// assert_eq!(
///     typed_ident::str::fmt::as_lower_hybrid_decorated("__UPPER__SNAKE_CASE__", AsciiFlatLine::LowLine).to_string(),
///     "__upper__snakeCase__",
/// );
/// ```
#[inline(always)]
#[must_use = "formatting operations return displayable types, the original string is unmodified"]
pub fn as_lower_hybrid_decorated(
    s: &str,
    default_delim: AsciiFlatLine,
) -> LowerHybridDecorated<'_> {
    as_lower_hybrid_decorated_with::<Standard>(s, default_delim)
}

/// Formats an identifier in lower-hybrid format, using delimited form.
///
/// See the [`fmt`] module for more details.
///
/// [`fmt`]: crate::fmt
///
/// # Examples
///
/// Basic Usage:
///
/// ```
/// # use typed_ident::syntax::delimiter::AsciiFlatLine;
/// assert_eq!(
///     typed_ident::str::fmt::as_lower_hybrid_delimited("__lower__camelCase__", AsciiFlatLine::LowLine).to_string(),
///     "__lower__camelCase__",
/// );
/// assert_eq!(
///     typed_ident::str::fmt::as_lower_hybrid_delimited("_-lower-_hybridCase-_", AsciiFlatLine::LowLine).to_string(),
///     "_-lower-_hybridCase-_",
/// );
/// assert_eq!(
///     typed_ident::str::fmt::as_lower_hybrid_delimited("--lower--kebab-case--", AsciiFlatLine::LowLine).to_string(),
///     "--lower--kebab-case--",
/// );
/// assert_eq!(
///     typed_ident::str::fmt::as_lower_hybrid_delimited("__lower__snake_case__", AsciiFlatLine::LowLine).to_string(),
///     "__lower__snake_case__",
/// );
/// assert_eq!(
///     typed_ident::str::fmt::as_lower_hybrid_delimited("__Upper__CamelCase__", AsciiFlatLine::LowLine).to_string(),
///     "__upper__camelCase__",
/// );
/// assert_eq!(
///     typed_ident::str::fmt::as_lower_hybrid_delimited("-_Upper_-HybridCase_-", AsciiFlatLine::LowLine).to_string(),
///     "-_upper_-hybridCase_-",
/// );
/// assert_eq!(
///     typed_ident::str::fmt::as_lower_hybrid_delimited("--UPPER--KEBAB-CASE--", AsciiFlatLine::LowLine).to_string(),
///     "--upper--kebab-case--",
/// );
/// assert_eq!(
///     typed_ident::str::fmt::as_lower_hybrid_delimited("__UPPER__SNAKE_CASE__", AsciiFlatLine::LowLine).to_string(),
///     "__upper__snake_case__",
/// );
/// ```
#[inline(always)]
#[must_use = "formatting operations return displayable types, the original string is unmodified"]
pub fn as_lower_hybrid_delimited(
    s: &str,
    default_delim: AsciiFlatLine,
) -> LowerHybridDelimited<'_> {
    as_lower_hybrid_delimited_with::<Standard>(s, default_delim)
}

/// Formats an identifier in lower-kebab format, using canonical form.
///
/// See the [`fmt`] module for more details.
///
/// [`fmt`]: crate::fmt
///
/// # Examples
///
/// Basic Usage:
///
/// ```
/// assert_eq!(
///     typed_ident::str::fmt::as_lower_kebab("__lower__camelCase__").to_string(),
///     "lower-camel-case",
/// );
/// assert_eq!(
///     typed_ident::str::fmt::as_lower_kebab("_-lower-_hybridCase-_").to_string(),
///     "lower-hybrid-case",
/// );
/// assert_eq!(
///     typed_ident::str::fmt::as_lower_kebab("--lower--kebab-case--").to_string(),
///     "lower-kebab-case",
/// );
/// assert_eq!(
///     typed_ident::str::fmt::as_lower_kebab("__lower__snake_case__").to_string(),
///     "lower-snake-case",
/// );
/// assert_eq!(
///     typed_ident::str::fmt::as_lower_kebab("__Upper__CamelCase__").to_string(),
///     "upper-camel-case",
/// );
/// assert_eq!(
///     typed_ident::str::fmt::as_lower_kebab("-_Upper_-HybridCase_-").to_string(),
///     "upper-hybrid-case",
/// );
/// assert_eq!(
///     typed_ident::str::fmt::as_lower_kebab("--UPPER--KEBAB-CASE--").to_string(),
///     "upper-kebab-case",
/// );
/// assert_eq!(
///     typed_ident::str::fmt::as_lower_kebab("__UPPER__SNAKE_CASE__").to_string(),
///     "upper-snake-case",
/// );
/// ```
///
/// This form *WILL* attempt to validate the first character to
/// ensure it could be considered a valid identifier.
///
/// ```
/// assert_eq!(
///     typed_ident::str::fmt::as_lower_kebab("_____").to_string(),
///     "-"
/// );
/// assert_eq!(
///     typed_ident::str::fmt::as_lower_kebab("__2__Example__Camel__").to_string(),
///     "-2-example-camel"
/// );
/// ```
#[inline(always)]
#[must_use = "formatting operations return displayable types, the original string is unmodified"]
pub fn as_lower_kebab(s: &str) -> LowerKebab<'_> {
    as_lower_kebab_with::<Standard>(s)
}

/// Formats an identifier in lower-kebab format, using decorated form.
///
/// See the [`fmt`] module for more details.
///
/// [`fmt`]: crate::fmt
///
/// # Examples
///
/// Basic Usage:
///
/// ```
/// assert_eq!(
///     typed_ident::str::fmt::as_lower_kebab_decorated("__lower__camelCase__").to_string(),
///     "--lower--camel-case--",
/// );
/// assert_eq!(
///     typed_ident::str::fmt::as_lower_kebab_decorated("_-lower-_hybridCase-_").to_string(),
///     "--lower--hybrid-case--",
/// );
/// assert_eq!(
///     typed_ident::str::fmt::as_lower_kebab_decorated("--lower--kebab-case--").to_string(),
///     "--lower--kebab-case--",
/// );
/// assert_eq!(
///     typed_ident::str::fmt::as_lower_kebab_decorated("__lower__snake_case__").to_string(),
///     "--lower--snake-case--",
/// );
/// assert_eq!(
///     typed_ident::str::fmt::as_lower_kebab_decorated("__Upper__CamelCase__").to_string(),
///     "--upper--camel-case--",
/// );
/// assert_eq!(
///     typed_ident::str::fmt::as_lower_kebab_decorated("-_Upper_-HybridCase_-").to_string(),
///     "--upper--hybrid-case--",
/// );
/// assert_eq!(
///     typed_ident::str::fmt::as_lower_kebab_decorated("--UPPER--KEBAB-CASE--").to_string(),
///     "--upper--kebab-case--",
/// );
/// assert_eq!(
///     typed_ident::str::fmt::as_lower_kebab_decorated("__UPPER__SNAKE_CASE__").to_string(),
///     "--upper--snake-case--",
/// );
/// ```
#[inline(always)]
#[must_use = "formatting operations return displayable types, the original string is unmodified"]
pub fn as_lower_kebab_decorated(s: &str) -> LowerKebabDecorated<'_> {
    as_lower_kebab_decorated_with::<Standard>(s)
}

/// Formats an identifier in lower-snake format, using canonical form.
///
/// See the [`fmt`] module for more details.
///
/// [`fmt`]: crate::fmt
///
/// # Examples
///
/// Basic Usage:
///
/// ```
/// assert_eq!(
///     typed_ident::str::fmt::as_lower_snake("__lower__camelCase__").to_string(),
///     "lower_camel_case",
/// );
/// assert_eq!(
///     typed_ident::str::fmt::as_lower_snake("_-lower-_hybridCase-_").to_string(),
///     "lower_hybrid_case",
/// );
/// assert_eq!(
///     typed_ident::str::fmt::as_lower_snake("--lower--kebab-case--").to_string(),
///     "lower_kebab_case",
/// );
/// assert_eq!(
///     typed_ident::str::fmt::as_lower_snake("__lower__snake_case__").to_string(),
///     "lower_snake_case",
/// );
/// assert_eq!(
///     typed_ident::str::fmt::as_lower_snake("__Upper__CamelCase__").to_string(),
///     "upper_camel_case",
/// );
/// assert_eq!(
///     typed_ident::str::fmt::as_lower_snake("-_Upper_-HybridCase_-").to_string(),
///     "upper_hybrid_case",
/// );
/// assert_eq!(
///     typed_ident::str::fmt::as_lower_snake("--UPPER--KEBAB-CASE--").to_string(),
///     "upper_kebab_case",
/// );
/// assert_eq!(
///     typed_ident::str::fmt::as_lower_snake("__UPPER__SNAKE_CASE__").to_string(),
///     "upper_snake_case",
/// );
/// ```
///
/// This form *WILL* attempt to validate the first character to
/// ensure it could be considered a valid identifier.
///
/// ```
/// assert_eq!(
///     typed_ident::str::fmt::as_lower_snake("_____").to_string(),
///     "_"
/// );
/// assert_eq!(
///     typed_ident::str::fmt::as_lower_snake("__2__Example__Camel__").to_string(),
///     "_2_example_camel"
/// );
/// ```
#[inline(always)]
#[must_use = "formatting operations return displayable types, the original string is unmodified"]
pub fn as_lower_snake(s: &str) -> LowerSnake<'_> {
    as_lower_snake_with::<Standard>(s)
}

/// Formats an identifier in lower-snake format, using decorated form.
///
/// See the [`fmt`] module for more details.
///
/// [`fmt`]: crate::fmt
///
/// # Examples
///
/// Basic Usage:
///
/// ```
/// assert_eq!(
///     typed_ident::str::fmt::as_lower_snake_decorated("__lower__camelCase__").to_string(),
///     "__lower__camel_case__",
/// );
/// assert_eq!(
///     typed_ident::str::fmt::as_lower_snake_decorated("_-lower-_hybridCase-_").to_string(),
///     "__lower__hybrid_case__",
/// );
/// assert_eq!(
///     typed_ident::str::fmt::as_lower_snake_decorated("--lower--kebab-case--").to_string(),
///     "__lower__kebab_case__",
/// );
/// assert_eq!(
///     typed_ident::str::fmt::as_lower_snake_decorated("__lower__snake_case__").to_string(),
///     "__lower__snake_case__",
/// );
/// assert_eq!(
///     typed_ident::str::fmt::as_lower_snake_decorated("__Upper__CamelCase__").to_string(),
///     "__upper__camel_case__",
/// );
/// assert_eq!(
///     typed_ident::str::fmt::as_lower_snake_decorated("-_Upper_-HybridCase_-").to_string(),
///     "__upper__hybrid_case__",
/// );
/// assert_eq!(
///     typed_ident::str::fmt::as_lower_snake_decorated("--UPPER--KEBAB-CASE--").to_string(),
///     "__upper__kebab_case__",
/// );
/// assert_eq!(
///     typed_ident::str::fmt::as_lower_snake_decorated("__UPPER__SNAKE_CASE__").to_string(),
///     "__upper__snake_case__",
/// );
/// ```
#[inline(always)]
#[must_use = "formatting operations return displayable types, the original string is unmodified"]
pub fn as_lower_snake_decorated(s: &str) -> LowerSnakeDecorated<'_> {
    as_lower_snake_decorated_with::<Standard>(s)
}

/// Formats an identifier in upper-camel format, using canonical form.
///
/// See the [`fmt`] module for more details.
///
/// [`fmt`]: crate::fmt
///
/// # Examples
///
/// Basic Usage:
///
/// ```
/// assert_eq!(
///     typed_ident::str::fmt::as_upper_camel("__lower__camelCase__").to_string(),
///     "LowerCamelCase",
/// );
/// assert_eq!(
///     typed_ident::str::fmt::as_upper_camel("_-lower-_hybridCase-_").to_string(),
///     "LowerHybridCase",
/// );
/// assert_eq!(
///     typed_ident::str::fmt::as_upper_camel("--lower--kebab-case--").to_string(),
///     "LowerKebabCase",
/// );
/// assert_eq!(
///     typed_ident::str::fmt::as_upper_camel("__lower__snake_case__").to_string(),
///     "LowerSnakeCase",
/// );
/// assert_eq!(
///     typed_ident::str::fmt::as_upper_camel("__Upper__CamelCase__").to_string(),
///     "UpperCamelCase",
/// );
/// assert_eq!(
///     typed_ident::str::fmt::as_upper_camel("-_Upper_-HybridCase_-").to_string(),
///     "UpperHybridCase",
/// );
/// assert_eq!(
///     typed_ident::str::fmt::as_upper_camel("--UPPER--KEBAB-CASE--").to_string(),
///     "UpperKebabCase",
/// );
/// assert_eq!(
///     typed_ident::str::fmt::as_upper_camel("__UPPER__SNAKE_CASE__").to_string(),
///     "UpperSnakeCase",
/// );
/// ```
///
/// This form *WILL* attempt to validate the first character to
/// ensure it could be considered a valid identifier.
///
/// ```
/// assert_eq!(
///     typed_ident::str::fmt::as_upper_camel("_____").to_string(),
///     "_"
/// );
/// assert_eq!(
///     typed_ident::str::fmt::as_upper_camel("__2__Example__Camel__").to_string(),
///     "_2ExampleCamel"
/// );
/// ```
#[inline(always)]
#[must_use = "formatting operations return displayable types, the original string is unmodified"]
pub fn as_upper_camel(s: &str) -> UpperCamel<'_> {
    as_upper_camel_with::<Standard>(s)
}

/// Formats an identifier in upper-camel format, using decorated form.
///
/// See the [`fmt`] module for more details.
///
/// [`fmt`]: crate::fmt
///
/// # Examples
///
/// Basic Usage:
///
/// ```
/// assert_eq!(
///     typed_ident::str::fmt::as_upper_camel_decorated("__lower__camelCase__").to_string(),
///     "__Lower__CamelCase__",
/// );
/// assert_eq!(
///     typed_ident::str::fmt::as_upper_camel_decorated("_-lower-_hybridCase-_").to_string(),
///     "__Lower__HybridCase__",
/// );
/// assert_eq!(
///     typed_ident::str::fmt::as_upper_camel_decorated("--lower--kebab-case--").to_string(),
///     "__Lower__KebabCase__",
/// );
/// assert_eq!(
///     typed_ident::str::fmt::as_upper_camel_decorated("__lower__snake_case__").to_string(),
///     "__Lower__SnakeCase__",
/// );
/// assert_eq!(
///     typed_ident::str::fmt::as_upper_camel_decorated("__Upper__CamelCase__").to_string(),
///     "__Upper__CamelCase__",
/// );
/// assert_eq!(
///     typed_ident::str::fmt::as_upper_camel_decorated("-_Upper_-HybridCase_-").to_string(),
///     "__Upper__HybridCase__",
/// );
/// assert_eq!(
///     typed_ident::str::fmt::as_upper_camel_decorated("--UPPER--KEBAB-CASE--").to_string(),
///     "__Upper__KebabCase__",
/// );
/// assert_eq!(
///     typed_ident::str::fmt::as_upper_camel_decorated("__UPPER__SNAKE_CASE__").to_string(),
///     "__Upper__SnakeCase__",
/// );
/// ```
#[inline(always)]
#[must_use = "formatting operations return displayable types, the original string is unmodified"]
pub fn as_upper_camel_decorated(s: &str) -> UpperCamelDecorated<'_> {
    as_upper_camel_decorated_with::<Standard>(s)
}

/// Formats an identifier in upper-camel format, using delimited form.
///
/// See the [`fmt`] module for more details.
///
/// [`fmt`]: crate::fmt
///
/// # Examples
///
/// Basic Usage:
///
/// ```
/// assert_eq!(
///     typed_ident::str::fmt::as_upper_camel_delimited("__lower__camelCase__").to_string(),
///     "__Lower__CamelCase__",
/// );
/// assert_eq!(
///     typed_ident::str::fmt::as_upper_camel_delimited("_-lower-_hybridCase-_").to_string(),
///     "__Lower__HybridCase__",
/// );
/// assert_eq!(
///     typed_ident::str::fmt::as_upper_camel_delimited("--lower--kebab-case--").to_string(),
///     "__Lower__Kebab_Case__",
/// );
/// assert_eq!(
///     typed_ident::str::fmt::as_upper_camel_delimited("__lower__snake_case__").to_string(),
///     "__Lower__Snake_Case__",
/// );
/// assert_eq!(
///     typed_ident::str::fmt::as_upper_camel_delimited("__Upper__CamelCase__").to_string(),
///     "__Upper__CamelCase__",
/// );
/// assert_eq!(
///     typed_ident::str::fmt::as_upper_camel_delimited("-_Upper_-HybridCase_-").to_string(),
///     "__Upper__HybridCase__",
/// );
/// assert_eq!(
///     typed_ident::str::fmt::as_upper_camel_delimited("--UPPER--KEBAB-CASE--").to_string(),
///     "__Upper__Kebab_Case__",
/// );
/// assert_eq!(
///     typed_ident::str::fmt::as_upper_camel_delimited("__UPPER__SNAKE_CASE__").to_string(),
///     "__Upper__Snake_Case__",
/// );
/// ```
#[inline(always)]
#[must_use = "formatting operations return displayable types, the original string is unmodified"]
pub fn as_upper_camel_delimited(s: &str) -> UpperCamelDelimited<'_> {
    as_upper_camel_delimited_with::<Standard>(s)
}

/// Formats an identifier in upper-hybrid format, using canonical form.
///
/// See the [`fmt`] module for more details.
///
/// [`fmt`]: crate::fmt
///
/// # Examples
///
/// Basic Usage:
///
/// ```
/// # use typed_ident::syntax::delimiter::AsciiFlatLine;
/// assert_eq!(
///     typed_ident::str::fmt::as_upper_hybrid("__lower__camelCase__", AsciiFlatLine::LowLine).to_string(),
///     "LowerCamelCase",
/// );
/// assert_eq!(
///     typed_ident::str::fmt::as_upper_hybrid("_-lower-_hybridCase-_", AsciiFlatLine::LowLine).to_string(),
///     "LowerHybridCase",
/// );
/// assert_eq!(
///     typed_ident::str::fmt::as_upper_hybrid("--lower--kebab-case--", AsciiFlatLine::LowLine).to_string(),
///     "LowerKebabCase",
/// );
/// assert_eq!(
///     typed_ident::str::fmt::as_upper_hybrid("__lower__snake_case__", AsciiFlatLine::LowLine).to_string(),
///     "LowerSnakeCase",
/// );
/// assert_eq!(
///     typed_ident::str::fmt::as_upper_hybrid("__Upper__CamelCase__", AsciiFlatLine::LowLine).to_string(),
///     "UpperCamelCase",
/// );
/// assert_eq!(
///     typed_ident::str::fmt::as_upper_hybrid("-_Upper_-HybridCase_-", AsciiFlatLine::LowLine).to_string(),
///     "UpperHybridCase",
/// );
/// assert_eq!(
///     typed_ident::str::fmt::as_upper_hybrid("--UPPER--KEBAB-CASE--", AsciiFlatLine::LowLine).to_string(),
///     "UpperKebabCase",
/// );
/// assert_eq!(
///     typed_ident::str::fmt::as_upper_hybrid("__UPPER__SNAKE_CASE__", AsciiFlatLine::LowLine).to_string(),
///     "UpperSnakeCase",
/// );
/// ```
///
/// This form *WILL* attempt to validate the first character to
/// ensure it could be considered a valid identifier.
///
/// ```
/// # use typed_ident::syntax::delimiter::AsciiFlatLine;
/// assert_eq!(
///     typed_ident::str::fmt::as_upper_hybrid("_____", AsciiFlatLine::LowLine).to_string(),
///     "_"
/// );
/// assert_eq!(
///     typed_ident::str::fmt::as_upper_hybrid("__2__Example__Camel__", AsciiFlatLine::LowLine).to_string(),
///     "_2ExampleCamel"
/// );
/// ```
#[inline(always)]
#[must_use = "formatting operations return displayable types, the original string is unmodified"]
pub fn as_upper_hybrid(s: &str, default_delim: AsciiFlatLine) -> UpperHybrid<'_> {
    as_upper_hybrid_with::<Standard>(s, default_delim)
}

/// Formats an identifier in upper-hybrid format, using decorated form.
///
/// See the [`fmt`] module for more details.
///
/// [`fmt`]: crate::fmt
///
/// # Examples
///
/// Basic Usage:
///
/// ```
/// # use typed_ident::syntax::delimiter::AsciiFlatLine;
/// assert_eq!(
///     typed_ident::str::fmt::as_upper_hybrid_decorated("__lower__camelCase__", AsciiFlatLine::LowLine).to_string(),
///     "__Lower__CamelCase__",
/// );
/// assert_eq!(
///     typed_ident::str::fmt::as_upper_hybrid_decorated("_-lower-_hybridCase-_", AsciiFlatLine::LowLine).to_string(),
///     "_-Lower-_HybridCase-_",
/// );
/// assert_eq!(
///     typed_ident::str::fmt::as_upper_hybrid_decorated("--lower--kebab-case--", AsciiFlatLine::LowLine).to_string(),
///     "--Lower--KebabCase--",
/// );
/// assert_eq!(
///     typed_ident::str::fmt::as_upper_hybrid_decorated("__lower__snake_case__", AsciiFlatLine::LowLine).to_string(),
///     "__Lower__SnakeCase__",
/// );
/// assert_eq!(
///     typed_ident::str::fmt::as_upper_hybrid_decorated("__Upper__CamelCase__", AsciiFlatLine::LowLine).to_string(),
///     "__Upper__CamelCase__",
/// );
/// assert_eq!(
///     typed_ident::str::fmt::as_upper_hybrid_decorated("-_Upper_-HybridCase_-", AsciiFlatLine::LowLine).to_string(),
///     "-_Upper_-HybridCase_-",
/// );
/// assert_eq!(
///     typed_ident::str::fmt::as_upper_hybrid_decorated("--UPPER--KEBAB-CASE--", AsciiFlatLine::LowLine).to_string(),
///     "--Upper--KebabCase--",
/// );
/// assert_eq!(
///     typed_ident::str::fmt::as_upper_hybrid_decorated("__UPPER__SNAKE_CASE__", AsciiFlatLine::LowLine).to_string(),
///     "__Upper__SnakeCase__",
/// );
/// ```
#[inline(always)]
#[must_use = "formatting operations return displayable types, the original string is unmodified"]
pub fn as_upper_hybrid_decorated(
    s: &str,
    default_delim: AsciiFlatLine,
) -> UpperHybridDecorated<'_> {
    as_upper_hybrid_decorated_with::<Standard>(s, default_delim)
}

/// Formats an identifier in upper-hybrid format, using delimited form.
///
/// See the [`fmt`] module for more details.
///
/// [`fmt`]: crate::fmt
///
/// # Examples
///
/// Basic Usage:
///
/// ```
/// # use typed_ident::syntax::delimiter::AsciiFlatLine;
/// assert_eq!(
///     typed_ident::str::fmt::as_upper_hybrid_delimited("__lower__camelCase__", AsciiFlatLine::LowLine).to_string(),
///     "__Lower__CamelCase__",
/// );
/// assert_eq!(
///     typed_ident::str::fmt::as_upper_hybrid_delimited("_-lower-_hybridCase-_", AsciiFlatLine::LowLine).to_string(),
///     "_-Lower-_HybridCase-_",
/// );
/// assert_eq!(
///     typed_ident::str::fmt::as_upper_hybrid_delimited("--lower--kebab-case--", AsciiFlatLine::LowLine).to_string(),
///     "--Lower--Kebab-Case--",
/// );
/// assert_eq!(
///     typed_ident::str::fmt::as_upper_hybrid_delimited("__lower__snake_case__", AsciiFlatLine::LowLine).to_string(),
///     "__Lower__Snake_Case__",
/// );
/// assert_eq!(
///     typed_ident::str::fmt::as_upper_hybrid_delimited("__Upper__CamelCase__", AsciiFlatLine::LowLine).to_string(),
///     "__Upper__CamelCase__",
/// );
/// assert_eq!(
///     typed_ident::str::fmt::as_upper_hybrid_delimited("-_Upper_-HybridCase_-", AsciiFlatLine::LowLine).to_string(),
///     "-_Upper_-HybridCase_-",
/// );
/// assert_eq!(
///     typed_ident::str::fmt::as_upper_hybrid_delimited("--UPPER--KEBAB-CASE--", AsciiFlatLine::LowLine).to_string(),
///     "--Upper--Kebab-Case--",
/// );
/// assert_eq!(
///     typed_ident::str::fmt::as_upper_hybrid_delimited("__UPPER__SNAKE_CASE__", AsciiFlatLine::LowLine).to_string(),
///     "__Upper__Snake_Case__",
/// );
/// ```
#[inline(always)]
#[must_use = "formatting operations return displayable types, the original string is unmodified"]
pub fn as_upper_hybrid_delimited(
    s: &str,
    default_delim: AsciiFlatLine,
) -> UpperHybridDelimited<'_> {
    as_upper_hybrid_delimited_with::<Standard>(s, default_delim)
}

/// Formats an identifier in upper-kebab format, using canonical form.
///
/// See the [`fmt`] module for more details.
///
/// [`fmt`]: crate::fmt
///
/// # Examples
///
/// Basic Usage:
///
/// ```
/// assert_eq!(
///     typed_ident::str::fmt::as_upper_kebab("__lower__camelCase__").to_string(),
///     "LOWER-CAMEL-CASE",
/// );
/// assert_eq!(
///     typed_ident::str::fmt::as_upper_kebab("_-lower-_hybridCase-_").to_string(),
///     "LOWER-HYBRID-CASE",
/// );
/// assert_eq!(
///     typed_ident::str::fmt::as_upper_kebab("--lower--kebab-case--").to_string(),
///     "LOWER-KEBAB-CASE",
/// );
/// assert_eq!(
///     typed_ident::str::fmt::as_upper_kebab("__lower__snake_case__").to_string(),
///     "LOWER-SNAKE-CASE",
/// );
/// assert_eq!(
///     typed_ident::str::fmt::as_upper_kebab("__Upper__CamelCase__").to_string(),
///     "UPPER-CAMEL-CASE",
/// );
/// assert_eq!(
///     typed_ident::str::fmt::as_upper_kebab("-_Upper_-HybridCase_-").to_string(),
///     "UPPER-HYBRID-CASE",
/// );
/// assert_eq!(
///     typed_ident::str::fmt::as_upper_kebab("--UPPER--KEBAB-CASE--").to_string(),
///     "UPPER-KEBAB-CASE",
/// );
/// assert_eq!(
///     typed_ident::str::fmt::as_upper_kebab("__UPPER__SNAKE_CASE__").to_string(),
///     "UPPER-SNAKE-CASE",
/// );
/// ```
///
/// This form *WILL* attempt to validate the first character to
/// ensure it could be considered a valid identifier.
///
/// ```
/// assert_eq!(
///     typed_ident::str::fmt::as_upper_kebab("_____").to_string(),
///     "-"
/// );
/// assert_eq!(
///     typed_ident::str::fmt::as_upper_kebab("__2__Example__Camel__").to_string(),
///     "-2-EXAMPLE-CAMEL"
/// );
/// ```
#[inline(always)]
#[must_use = "formatting operations return displayable types, the original string is unmodified"]
pub fn as_upper_kebab(s: &str) -> UpperKebab<'_> {
    as_upper_kebab_with::<Standard>(s)
}

/// Formats an identifier in upper-kebab format, using decorated form.
///
/// See the [`fmt`] module for more details.
///
/// [`fmt`]: crate::fmt
///
/// # Examples
///
/// Basic Usage:
///
/// ```
/// assert_eq!(
///     typed_ident::str::fmt::as_upper_kebab_decorated("__lower__camelCase__").to_string(),
///     "--LOWER--CAMEL-CASE--",
/// );
/// assert_eq!(
///     typed_ident::str::fmt::as_upper_kebab_decorated("_-lower-_hybridCase-_").to_string(),
///     "--LOWER--HYBRID-CASE--",
/// );
/// assert_eq!(
///     typed_ident::str::fmt::as_upper_kebab_decorated("--lower--kebab-case--").to_string(),
///     "--LOWER--KEBAB-CASE--",
/// );
/// assert_eq!(
///     typed_ident::str::fmt::as_upper_kebab_decorated("__lower__snake_case__").to_string(),
///     "--LOWER--SNAKE-CASE--",
/// );
/// assert_eq!(
///     typed_ident::str::fmt::as_upper_kebab_decorated("__Upper__CamelCase__").to_string(),
///     "--UPPER--CAMEL-CASE--",
/// );
/// assert_eq!(
///     typed_ident::str::fmt::as_upper_kebab_decorated("-_Upper_-HybridCase_-").to_string(),
///     "--UPPER--HYBRID-CASE--",
/// );
/// assert_eq!(
///     typed_ident::str::fmt::as_upper_kebab_decorated("--UPPER--KEBAB-CASE--").to_string(),
///     "--UPPER--KEBAB-CASE--",
/// );
/// assert_eq!(
///     typed_ident::str::fmt::as_upper_kebab_decorated("__UPPER__SNAKE_CASE__").to_string(),
///     "--UPPER--SNAKE-CASE--",
/// );
/// ```
#[inline(always)]
#[must_use = "formatting operations return displayable types, the original string is unmodified"]
pub fn as_upper_kebab_decorated(s: &str) -> UpperKebabDecorated<'_> {
    as_upper_kebab_decorated_with::<Standard>(s)
}

/// Formats an identifier in upper-snake format, using canonical form.
///
/// See the [`fmt`] module for more details.
///
/// [`fmt`]: crate::fmt
///
/// # Examples
///
/// Basic Usage:
///
/// ```
/// assert_eq!(
///     typed_ident::str::fmt::as_upper_snake("__lower__camelCase__").to_string(),
///     "LOWER_CAMEL_CASE",
/// );
/// assert_eq!(
///     typed_ident::str::fmt::as_upper_snake("_-lower-_hybridCase-_").to_string(),
///     "LOWER_HYBRID_CASE",
/// );
/// assert_eq!(
///     typed_ident::str::fmt::as_upper_snake("--lower--kebab-case--").to_string(),
///     "LOWER_KEBAB_CASE",
/// );
/// assert_eq!(
///     typed_ident::str::fmt::as_upper_snake("__lower__snake_case__").to_string(),
///     "LOWER_SNAKE_CASE",
/// );
/// assert_eq!(
///     typed_ident::str::fmt::as_upper_snake("__Upper__CamelCase__").to_string(),
///     "UPPER_CAMEL_CASE",
/// );
/// assert_eq!(
///     typed_ident::str::fmt::as_upper_snake("-_Upper_-HybridCase_-").to_string(),
///     "UPPER_HYBRID_CASE",
/// );
/// assert_eq!(
///     typed_ident::str::fmt::as_upper_snake("--UPPER--KEBAB-CASE--").to_string(),
///     "UPPER_KEBAB_CASE",
/// );
/// assert_eq!(
///     typed_ident::str::fmt::as_upper_snake("__UPPER__SNAKE_CASE__").to_string(),
///     "UPPER_SNAKE_CASE",
/// );
/// ```
///
/// This form *WILL* attempt to validate the first character to
/// ensure it could be considered a valid identifier.
///
/// ```
/// assert_eq!(
///     typed_ident::str::fmt::as_upper_snake("_____").to_string(),
///     "_"
/// );
/// assert_eq!(
///     typed_ident::str::fmt::as_upper_snake("__2__Example__Camel__").to_string(),
///     "_2_EXAMPLE_CAMEL"
/// );
/// ```
#[inline(always)]
#[must_use = "formatting operations return displayable types, the original string is unmodified"]
pub fn as_upper_snake(s: &str) -> UpperSnake<'_> {
    as_upper_snake_with::<Standard>(s)
}

/// Formats an identifier in upper-snake format, using decorated form.
///
/// See the [`fmt`] module for more details.
///
/// [`fmt`]: crate::fmt
///
/// # Examples
///
/// Basic Usage:
///
/// ```
/// assert_eq!(
///     typed_ident::str::fmt::as_upper_snake_decorated("__lower__camelCase__").to_string(),
///     "__LOWER__CAMEL_CASE__",
/// );
/// assert_eq!(
///     typed_ident::str::fmt::as_upper_snake_decorated("_-lower-_hybridCase-_").to_string(),
///     "__LOWER__HYBRID_CASE__",
/// );
/// assert_eq!(
///     typed_ident::str::fmt::as_upper_snake_decorated("--lower--kebab-case--").to_string(),
///     "__LOWER__KEBAB_CASE__",
/// );
/// assert_eq!(
///     typed_ident::str::fmt::as_upper_snake_decorated("__lower__snake_case__").to_string(),
///     "__LOWER__SNAKE_CASE__",
/// );
/// assert_eq!(
///     typed_ident::str::fmt::as_upper_snake_decorated("__Upper__CamelCase__").to_string(),
///     "__UPPER__CAMEL_CASE__",
/// );
/// assert_eq!(
///     typed_ident::str::fmt::as_upper_snake_decorated("-_Upper_-HybridCase_-").to_string(),
///     "__UPPER__HYBRID_CASE__",
/// );
/// assert_eq!(
///     typed_ident::str::fmt::as_upper_snake_decorated("--UPPER--KEBAB-CASE--").to_string(),
///     "__UPPER__KEBAB_CASE__",
/// );
/// assert_eq!(
///     typed_ident::str::fmt::as_upper_snake_decorated("__UPPER__SNAKE_CASE__").to_string(),
///     "__UPPER__SNAKE_CASE__",
/// );
/// ```
#[inline(always)]
#[must_use = "formatting operations return displayable types, the original string is unmodified"]
pub fn as_upper_snake_decorated(s: &str) -> UpperSnakeDecorated<'_> {
    as_upper_snake_decorated_with::<Standard>(s)
}

/// Formats an identifier in lower-camel format, using canonical form, with an
/// alternative boundary.
///
/// If you plan on using the default [`Standard`] boundary, use
/// [`as_lower_camel`] instead.
///
/// See the [`fmt`] module for more details.
///
/// [`fmt`]: crate::fmt
#[inline(always)]
#[must_use = "formatting operations return displayable types, the original string is unmodified"]
pub fn as_lower_camel_with<B: Boundary + 'static>(s: &str) -> LowerCamel<'_> {
    use crate::fmt::AsLowerCamel;
    SegmentedDisplay::new(s, |s, _| cast_as_ident_with::<B>(s).as_lower_camel())
}

/// Formats an identifier in lower-camel format, using decorated form, with an
/// alternative boundary.
///
/// If you plan on using the default [`Standard`] boundary, use
/// [`as_lower_camel_decorated`] instead.
///
/// See the [`fmt`] module for more details.
///
/// [`fmt`]: crate::fmt
#[inline(always)]
#[must_use = "formatting operations return displayable types, the original string is unmodified"]
pub fn as_lower_camel_decorated_with<B: Boundary + 'static>(s: &str) -> LowerCamelDecorated<'_> {
    use crate::fmt::AsLowerCamel;
    SegmentedDisplay::new(s, |s, _| {
        cast_as_ident_with::<B>(s).as_lower_camel_decorated()
    })
}

/// Formats an identifier in lower-camel format, using delimited form, with an
/// alternative boundary.
///
/// If you plan on using the default [`Standard`] boundary, use
/// [`as_lower_camel_delimited`] instead.
///
/// See the [`fmt`] module for more details.
///
/// [`fmt`]: crate::fmt
#[inline(always)]
#[must_use = "formatting operations return displayable types, the original string is unmodified"]
pub fn as_lower_camel_delimited_with<B: Boundary + 'static>(s: &str) -> LowerCamelDelimited<'_> {
    use crate::fmt::AsLowerCamel;
    SegmentedDisplay::new(s, |s, _| {
        cast_as_ident_with::<B>(s).as_lower_camel_delimited()
    })
}

/// Formats an identifier in lower-hybrid format, using canonical form, with an
/// alternative boundary.
///
/// If you plan on using the default [`Standard`] boundary, use
/// [`as_lower_hybrid`] instead.
///
/// See the [`fmt`] module for more details.
///
/// [`fmt`]: crate::fmt
#[inline(always)]
#[must_use = "formatting operations return displayable types, the original string is unmodified"]
pub fn as_lower_hybrid_with<B: Boundary + 'static>(
    s: &str,
    default_delim: AsciiFlatLine,
) -> LowerHybrid<'_> {
    use crate::fmt::AsLowerHybrid;
    SegmentedDisplay::with_param(s, default_delim, |s, d| {
        cast_as_ident_with::<B>(s).as_lower_hybrid(d)
    })
}

/// Formats an identifier in lower-hybrid format, using decorated form, with an
/// alternative boundary.
///
/// If you plan on using the default [`Standard`] boundary, use
/// [`as_lower_hybrid_decorated`] instead.
///
/// See the [`fmt`] module for more details.
///
/// [`fmt`]: crate::fmt
#[inline(always)]
#[must_use = "formatting operations return displayable types, the original string is unmodified"]
pub fn as_lower_hybrid_decorated_with<B: Boundary + 'static>(
    s: &str,
    default_delim: AsciiFlatLine,
) -> LowerHybridDecorated<'_> {
    use crate::fmt::AsLowerHybrid;
    SegmentedDisplay::with_param(s, default_delim, |s, d| {
        cast_as_ident_with::<B>(s).as_lower_hybrid_decorated(d)
    })
}

/// Formats an identifier in lower-hybrid format, using delimited form, with an
/// alternative boundary.
///
/// If you plan on using the default [`Standard`] boundary, use
/// [`as_lower_hybrid_delimited`] instead.
///
/// See the [`fmt`] module for more details.
///
/// [`fmt`]: crate::fmt
#[inline(always)]
#[must_use = "formatting operations return displayable types, the original string is unmodified"]
pub fn as_lower_hybrid_delimited_with<B: Boundary + 'static>(
    s: &str,
    default_delim: AsciiFlatLine,
) -> LowerHybridDelimited<'_> {
    use crate::fmt::AsLowerHybrid;
    SegmentedDisplay::with_param(s, default_delim, |s, d| {
        cast_as_ident_with::<B>(s).as_lower_hybrid_delimited(d)
    })
}

/// Formats an identifier in lower-kebab format, using canonical form, with an
/// alternative boundary.
///
/// If you plan on using the default [`Standard`] boundary, use
/// [`as_lower_kebab`] instead.
///
/// See the [`fmt`] module for more details.
///
/// [`fmt`]: crate::fmt
#[inline(always)]
#[must_use = "formatting operations return displayable types, the original string is unmodified"]
pub fn as_lower_kebab_with<B: Boundary + 'static>(s: &str) -> LowerKebab<'_> {
    use crate::fmt::AsLowerKebab;
    SegmentedDisplay::new(s, |s, _| cast_as_ident_with::<B>(s).as_lower_kebab())
}

/// Formats an identifier in lower-kebab format, using decorated form, with an
/// alternative boundary.
///
/// If you plan on using the default [`Standard`] boundary, use
/// [`as_lower_kebab_decorated`] instead.
///
/// See the [`fmt`] module for more details.
///
/// [`fmt`]: crate::fmt
#[inline(always)]
#[must_use = "formatting operations return displayable types, the original string is unmodified"]
pub fn as_lower_kebab_decorated_with<B: Boundary + 'static>(s: &str) -> LowerKebabDecorated<'_> {
    use crate::fmt::AsLowerKebab;
    SegmentedDisplay::new(s, |s, _| {
        cast_as_ident_with::<B>(s).as_lower_kebab_decorated()
    })
}

/// Formats an identifier in lower-snake format, using canonical form, with an
/// alternative boundary.
///
/// If you plan on using the default [`Standard`] boundary, use
/// [`as_lower_snake`] instead.
///
/// See the [`fmt`] module for more details.
///
/// [`fmt`]: crate::fmt
#[inline(always)]
#[must_use = "formatting operations return displayable types, the original string is unmodified"]
pub fn as_lower_snake_with<B: Boundary + 'static>(s: &str) -> LowerSnake<'_> {
    use crate::fmt::AsLowerSnake;
    SegmentedDisplay::new(s, |s, _| cast_as_ident_with::<B>(s).as_lower_snake())
}

/// Formats an identifier in lower-snake format, using decorated form, with an
/// alternative boundary.
///
/// If you plan on using the default [`Standard`] boundary, use
/// [`as_lower_snake_decorated`] instead.
///
/// See the [`fmt`] module for more details.
///
/// [`fmt`]: crate::fmt
#[inline(always)]
#[must_use = "formatting operations return displayable types, the original string is unmodified"]
pub fn as_lower_snake_decorated_with<B: Boundary + 'static>(s: &str) -> LowerSnakeDecorated<'_> {
    use crate::fmt::AsLowerSnake;
    SegmentedDisplay::new(s, |s, _| {
        cast_as_ident_with::<B>(s).as_lower_snake_decorated()
    })
}

/// Formats an identifier in upper-camel format, using canonical form, with an
/// alternative boundary.
///
/// If you plan on using the default [`Standard`] boundary, use
/// [`as_upper_camel`] instead.
///
/// See the [`fmt`] module for more details.
///
/// [`fmt`]: crate::fmt
#[inline(always)]
#[must_use = "formatting operations return displayable types, the original string is unmodified"]
pub fn as_upper_camel_with<B: Boundary + 'static>(s: &str) -> UpperCamel<'_> {
    use crate::fmt::AsUpperCamel;
    SegmentedDisplay::new(s, |s, _| cast_as_ident_with::<B>(s).as_upper_camel())
}

/// Formats an identifier in upper-camel format, using decorated form, with an
/// alternative boundary.
///
/// If you plan on using the default [`Standard`] boundary, use
/// [`as_upper_camel_decorated`] instead.
///
/// See the [`fmt`] module for more details.
///
/// [`fmt`]: crate::fmt
#[inline(always)]
#[must_use = "formatting operations return displayable types, the original string is unmodified"]
pub fn as_upper_camel_decorated_with<B: Boundary + 'static>(s: &str) -> UpperCamelDecorated<'_> {
    use crate::fmt::AsUpperCamel;
    SegmentedDisplay::new(s, |s, _| {
        cast_as_ident_with::<B>(s).as_upper_camel_decorated()
    })
}

/// Formats an identifier in upper-camel format, using delimited form, with an
/// alternative boundary.
///
/// If you plan on using the default [`Standard`] boundary, use
/// [`as_upper_camel_delimited`] instead.
///
/// See the [`fmt`] module for more details.
///
/// [`fmt`]: crate::fmt
#[inline(always)]
#[must_use = "formatting operations return displayable types, the original string is unmodified"]
pub fn as_upper_camel_delimited_with<B: Boundary + 'static>(s: &str) -> UpperCamelDelimited<'_> {
    use crate::fmt::AsUpperCamel;
    SegmentedDisplay::new(s, |s, _| {
        cast_as_ident_with::<B>(s).as_upper_camel_delimited()
    })
}

/// Formats an identifier in upper-hybrid format, using canonical form, with an
/// alternative boundary.
///
/// If you plan on using the default [`Standard`] boundary, use
/// [`as_upper_hybrid`] instead.
///
/// See the [`fmt`] module for more details.
///
/// [`fmt`]: crate::fmt
#[inline(always)]
#[must_use = "formatting operations return displayable types, the original string is unmodified"]
pub fn as_upper_hybrid_with<B: Boundary + 'static>(
    s: &str,
    default_delim: AsciiFlatLine,
) -> UpperHybrid<'_> {
    use crate::fmt::AsUpperHybrid;
    SegmentedDisplay::with_param(s, default_delim, |s, d| {
        cast_as_ident_with::<B>(s).as_upper_hybrid(d)
    })
}

/// Formats an identifier in upper-hybrid format, using decorated form, with an
/// alternative boundary.
///
/// If you plan on using the default [`Standard`] boundary, use
/// [`as_upper_hybrid_decorated`] instead.
///
/// See the [`fmt`] module for more details.
///
/// [`fmt`]: crate::fmt
#[inline(always)]
#[must_use = "formatting operations return displayable types, the original string is unmodified"]
pub fn as_upper_hybrid_decorated_with<B: Boundary + 'static>(
    s: &str,
    default_delim: AsciiFlatLine,
) -> UpperHybridDecorated<'_> {
    use crate::fmt::AsUpperHybrid;
    SegmentedDisplay::with_param(s, default_delim, |s, d| {
        cast_as_ident_with::<B>(s).as_upper_hybrid_decorated(d)
    })
}

/// Formats an identifier in upper-hybrid format, using delimited form, with an
/// alternative boundary.
///
/// If you plan on using the default [`Standard`] boundary, use
/// [`as_upper_hybrid_delimited`] instead.
///
/// See the [`fmt`] module for more details.
///
/// [`fmt`]: crate::fmt
#[inline(always)]
#[must_use = "formatting operations return displayable types, the original string is unmodified"]
pub fn as_upper_hybrid_delimited_with<B: Boundary + 'static>(
    s: &str,
    default_delim: AsciiFlatLine,
) -> UpperHybridDelimited<'_> {
    use crate::fmt::AsUpperHybrid;
    SegmentedDisplay::with_param(s, default_delim, |s, d| {
        cast_as_ident_with::<B>(s).as_upper_hybrid_delimited(d)
    })
}

/// Formats an identifier in upper-kebab format, using canonical form, with an
/// alternative boundary.
///
/// If you plan on using the default [`Standard`] boundary, use
/// [`as_upper_kebab`] instead.
///
/// See the [`fmt`] module for more details.
///
/// [`fmt`]: crate::fmt
#[inline(always)]
#[must_use = "formatting operations return displayable types, the original string is unmodified"]
pub fn as_upper_kebab_with<B: Boundary + 'static>(s: &str) -> UpperKebab<'_> {
    use crate::fmt::AsUpperKebab;
    SegmentedDisplay::new(s, |s, _| cast_as_ident_with::<B>(s).as_upper_kebab())
}

/// Formats an identifier in upper-kebab format, using decorated form, with an
/// alternative boundary.
///
/// If you plan on using the default [`Standard`] boundary, use
/// [`as_upper_kebab_decorated`] instead.
///
/// See the [`fmt`] module for more details.
///
/// [`fmt`]: crate::fmt
#[inline(always)]
#[must_use = "formatting operations return displayable types, the original string is unmodified"]
pub fn as_upper_kebab_decorated_with<B: Boundary + 'static>(s: &str) -> UpperKebabDecorated<'_> {
    use crate::fmt::AsUpperKebab;
    SegmentedDisplay::new(s, |s, _| {
        cast_as_ident_with::<B>(s).as_upper_kebab_decorated()
    })
}

/// Formats an identifier in upper-snake format, using canonical form, with an
/// alternative boundary.
///
/// If you plan on using the default [`Standard`] boundary, use
/// [`as_upper_snake`] instead.
///
/// See the [`fmt`] module for more details.
///
/// [`fmt`]: crate::fmt
#[inline(always)]
#[must_use = "formatting operations return displayable types, the original string is unmodified"]
pub fn as_upper_snake_with<B: Boundary + 'static>(s: &str) -> UpperSnake<'_> {
    use crate::fmt::AsUpperSnake;
    SegmentedDisplay::new(s, |s, _| cast_as_ident_with::<B>(s).as_upper_snake())
}

/// Formats an identifier in upper-snake format, using decorated form, with an
/// alternative boundary.
///
/// If you plan on using the default [`Standard`] boundary, use
/// [`as_upper_snake_decorated`] instead.
///
/// See the [`fmt`] module for more details.
///
/// [`fmt`]: crate::fmt
#[inline(always)]
#[must_use = "formatting operations return displayable types, the original string is unmodified"]
pub fn as_upper_snake_decorated_with<B: Boundary + 'static>(s: &str) -> UpperSnakeDecorated<'_> {
    use crate::fmt::AsUpperSnake;
    SegmentedDisplay::new(s, |s, _| {
        cast_as_ident_with::<B>(s).as_upper_snake_decorated()
    })
}
