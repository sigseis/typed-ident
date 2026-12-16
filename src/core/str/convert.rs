//! String conversion to another cased format.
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
use crate::syntax::boundary::{Boundary, Standard};
use crate::syntax::delimiter::AsciiFlatLine;
use core::fmt::Display;
use core::fmt::Write;
use std_alloc::string::String;

// =============================================================================
// HELPER FUNCTIONS
// =============================================================================

// -----------------------------------------------------------------------------
fn handle_conversion<'a, F, D>(s: &'a str, f: F) -> String
where
    F: FnOnce(&'a str) -> D,
    D: Display,
{
    let mut string = String::with_capacity(s.len());
    write!(string, "{}", f(s)).expect("failed to format into a string");
    string
}

// =============================================================================
// FUNCTIONS
// =============================================================================

/// Converts an identifier to lower-camel format, using canonical form.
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
///     typed_ident::str::convert::to_lower_camel("__lower__camelCase__"),
///     "lowerCamelCase",
/// );
/// assert_eq!(
///     typed_ident::str::convert::to_lower_camel("_-lower-_hybridCase-_"),
///     "lowerHybridCase",
/// );
/// assert_eq!(
///     typed_ident::str::convert::to_lower_camel("--lower--kebab-case--"),
///     "lowerKebabCase",
/// );
/// assert_eq!(
///     typed_ident::str::convert::to_lower_camel("__lower__snake_case__"),
///     "lowerSnakeCase",
/// );
/// assert_eq!(
///     typed_ident::str::convert::to_lower_camel("__Upper__CamelCase__"),
///     "upperCamelCase",
/// );
/// assert_eq!(
///     typed_ident::str::convert::to_lower_camel("-_Upper_-HybridCase_-"),
///     "upperHybridCase",
/// );
/// assert_eq!(
///     typed_ident::str::convert::to_lower_camel("--UPPER--KEBAB-CASE--"),
///     "upperKebabCase",
/// );
/// assert_eq!(
///     typed_ident::str::convert::to_lower_camel("__UPPER__SNAKE_CASE__"),
///     "upperSnakeCase",
/// );
/// ```
///
/// This form *WILL* attempt to validate the first character to
/// ensure it could be considered a valid identifier.
///
/// ```
/// assert_eq!(
///     typed_ident::str::convert::to_lower_camel("_____"),
///     "_"
/// );
/// assert_eq!(
///     typed_ident::str::convert::to_lower_camel("__2__Example__Camel__"),
///     "_2ExampleCamel"
/// );
/// ```
#[inline]
#[must_use = "formatting operations return displayable types, the original string is unmodified"]
pub fn to_lower_camel(s: &str) -> String {
    to_lower_camel_with::<Standard>(s)
}

/// Converts an identifier to lower-camel format, using decorated form.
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
///     typed_ident::str::convert::to_lower_camel_decorated("__lower__camelCase__"),
///     "__lower__camelCase__",
/// );
/// assert_eq!(
///     typed_ident::str::convert::to_lower_camel_decorated("_-lower-_hybridCase-_"),
///     "__lower__hybridCase__",
/// );
/// assert_eq!(
///     typed_ident::str::convert::to_lower_camel_decorated("--lower--kebab-case--"),
///     "__lower__kebabCase__",
/// );
/// assert_eq!(
///     typed_ident::str::convert::to_lower_camel_decorated("__lower__snake_case__"),
///     "__lower__snakeCase__",
/// );
/// assert_eq!(
///     typed_ident::str::convert::to_lower_camel_decorated("__Upper__CamelCase__"),
///     "__upper__camelCase__",
/// );
/// assert_eq!(
///     typed_ident::str::convert::to_lower_camel_decorated("-_Upper_-HybridCase_-"),
///     "__upper__hybridCase__",
/// );
/// assert_eq!(
///     typed_ident::str::convert::to_lower_camel_decorated("--UPPER--KEBAB-CASE--"),
///     "__upper__kebabCase__",
/// );
/// assert_eq!(
///     typed_ident::str::convert::to_lower_camel_decorated("__UPPER__SNAKE_CASE__"),
///     "__upper__snakeCase__",
/// );
/// ```
#[inline]
#[must_use = "formatting operations return displayable types, the original string is unmodified"]
pub fn to_lower_camel_decorated(s: &str) -> String {
    to_lower_camel_decorated_with::<Standard>(s)
}

/// Converts an identifier to lower-camel format, using delimited form.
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
///     typed_ident::str::convert::to_lower_camel_delimited("__lower__camelCase__"),
///     "__lower__camelCase__",
/// );
/// assert_eq!(
///     typed_ident::str::convert::to_lower_camel_delimited("_-lower-_hybridCase-_"),
///     "__lower__hybridCase__",
/// );
/// assert_eq!(
///     typed_ident::str::convert::to_lower_camel_delimited("--lower--kebab-case--"),
///     "__lower__kebab_case__",
/// );
/// assert_eq!(
///     typed_ident::str::convert::to_lower_camel_delimited("__lower__snake_case__"),
///     "__lower__snake_case__",
/// );
/// assert_eq!(
///     typed_ident::str::convert::to_lower_camel_delimited("__Upper__CamelCase__"),
///     "__upper__camelCase__",
/// );
/// assert_eq!(
///     typed_ident::str::convert::to_lower_camel_delimited("-_Upper_-HybridCase_-"),
///     "__upper__hybridCase__",
/// );
/// assert_eq!(
///     typed_ident::str::convert::to_lower_camel_delimited("--UPPER--KEBAB-CASE--"),
///     "__upper__kebab_case__",
/// );
/// assert_eq!(
///     typed_ident::str::convert::to_lower_camel_delimited("__UPPER__SNAKE_CASE__"),
///     "__upper__snake_case__",
/// );
/// ```
#[inline]
#[must_use = "formatting operations return displayable types, the original string is unmodified"]
pub fn to_lower_camel_delimited(s: &str) -> String {
    to_lower_camel_delimited_with::<Standard>(s)
}

/// Converts an identifier to lower-hybrid format, using canonical form.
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
///     typed_ident::str::convert::to_lower_hybrid("__lower__camelCase__", AsciiFlatLine::LowLine),
///     "lowerCamelCase",
/// );
/// assert_eq!(
///     typed_ident::str::convert::to_lower_hybrid("_-lower-_hybridCase-_", AsciiFlatLine::LowLine),
///     "lowerHybridCase",
/// );
/// assert_eq!(
///     typed_ident::str::convert::to_lower_hybrid("--lower--kebab-case--", AsciiFlatLine::LowLine),
///     "lowerKebabCase",
/// );
/// assert_eq!(
///     typed_ident::str::convert::to_lower_hybrid("__lower__snake_case__", AsciiFlatLine::LowLine),
///     "lowerSnakeCase",
/// );
/// assert_eq!(
///     typed_ident::str::convert::to_lower_hybrid("__Upper__CamelCase__", AsciiFlatLine::LowLine),
///     "upperCamelCase",
/// );
/// assert_eq!(
///     typed_ident::str::convert::to_lower_hybrid("-_Upper_-HybridCase_-", AsciiFlatLine::LowLine),
///     "upperHybridCase",
/// );
/// assert_eq!(
///     typed_ident::str::convert::to_lower_hybrid("--UPPER--KEBAB-CASE--", AsciiFlatLine::LowLine),
///     "upperKebabCase",
/// );
/// assert_eq!(
///     typed_ident::str::convert::to_lower_hybrid("__UPPER__SNAKE_CASE__", AsciiFlatLine::LowLine),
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
///     typed_ident::str::convert::to_lower_hybrid("_____", AsciiFlatLine::LowLine),
///     "_"
/// );
/// assert_eq!(
///     typed_ident::str::convert::to_lower_hybrid("__2__Example__Camel__", AsciiFlatLine::LowLine),
///     "_2ExampleCamel"
/// );
/// ```
#[inline]
#[must_use = "formatting operations return displayable types, the original string is unmodified"]
pub fn to_lower_hybrid(s: &str, default_delim: AsciiFlatLine) -> String {
    to_lower_hybrid_with::<Standard>(s, default_delim)
}

/// Converts an identifier to lower-hybrid format, using decorated form.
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
///     typed_ident::str::convert::to_lower_hybrid_decorated("__lower__camelCase__", AsciiFlatLine::LowLine),
///     "__lower__camelCase__",
/// );
/// assert_eq!(
///     typed_ident::str::convert::to_lower_hybrid_decorated("_-lower-_hybridCase-_", AsciiFlatLine::LowLine),
///     "_-lower-_hybridCase-_",
/// );
/// assert_eq!(
///     typed_ident::str::convert::to_lower_hybrid_decorated("--lower--kebab-case--", AsciiFlatLine::LowLine),
///     "--lower--kebabCase--",
/// );
/// assert_eq!(
///     typed_ident::str::convert::to_lower_hybrid_decorated("__lower__snake_case__", AsciiFlatLine::LowLine),
///     "__lower__snakeCase__",
/// );
/// assert_eq!(
///     typed_ident::str::convert::to_lower_hybrid_decorated("__Upper__CamelCase__", AsciiFlatLine::LowLine),
///     "__upper__camelCase__",
/// );
/// assert_eq!(
///     typed_ident::str::convert::to_lower_hybrid_decorated("-_Upper_-HybridCase_-", AsciiFlatLine::LowLine),
///     "-_upper_-hybridCase_-",
/// );
/// assert_eq!(
///     typed_ident::str::convert::to_lower_hybrid_decorated("--UPPER--KEBAB-CASE--", AsciiFlatLine::LowLine),
///     "--upper--kebabCase--",
/// );
/// assert_eq!(
///     typed_ident::str::convert::to_lower_hybrid_decorated("__UPPER__SNAKE_CASE__", AsciiFlatLine::LowLine),
///     "__upper__snakeCase__",
/// );
/// ```
#[inline]
#[must_use = "formatting operations return displayable types, the original string is unmodified"]
pub fn to_lower_hybrid_decorated(s: &str, default_delim: AsciiFlatLine) -> String {
    to_lower_hybrid_decorated_with::<Standard>(s, default_delim)
}

/// Converts an identifier to lower-hybrid format, using delimited form.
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
///     typed_ident::str::convert::to_lower_hybrid_delimited("__lower__camelCase__", AsciiFlatLine::LowLine),
///     "__lower__camelCase__",
/// );
/// assert_eq!(
///     typed_ident::str::convert::to_lower_hybrid_delimited("_-lower-_hybridCase-_", AsciiFlatLine::LowLine),
///     "_-lower-_hybridCase-_",
/// );
/// assert_eq!(
///     typed_ident::str::convert::to_lower_hybrid_delimited("--lower--kebab-case--", AsciiFlatLine::LowLine),
///     "--lower--kebab-case--",
/// );
/// assert_eq!(
///     typed_ident::str::convert::to_lower_hybrid_delimited("__lower__snake_case__", AsciiFlatLine::LowLine),
///     "__lower__snake_case__",
/// );
/// assert_eq!(
///     typed_ident::str::convert::to_lower_hybrid_delimited("__Upper__CamelCase__", AsciiFlatLine::LowLine),
///     "__upper__camelCase__",
/// );
/// assert_eq!(
///     typed_ident::str::convert::to_lower_hybrid_delimited("-_Upper_-HybridCase_-", AsciiFlatLine::LowLine),
///     "-_upper_-hybridCase_-",
/// );
/// assert_eq!(
///     typed_ident::str::convert::to_lower_hybrid_delimited("--UPPER--KEBAB-CASE--", AsciiFlatLine::LowLine),
///     "--upper--kebab-case--",
/// );
/// assert_eq!(
///     typed_ident::str::convert::to_lower_hybrid_delimited("__UPPER__SNAKE_CASE__", AsciiFlatLine::LowLine),
///     "__upper__snake_case__",
/// );
/// ```
#[inline]
#[must_use = "formatting operations return displayable types, the original string is unmodified"]
pub fn to_lower_hybrid_delimited(s: &str, default_delim: AsciiFlatLine) -> String {
    to_lower_hybrid_delimited_with::<Standard>(s, default_delim)
}

/// Converts an identifier to lower-kebab format, using canonical form.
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
///     typed_ident::str::convert::to_lower_kebab("__lower__camelCase__"),
///     "lower-camel-case",
/// );
/// assert_eq!(
///     typed_ident::str::convert::to_lower_kebab("_-lower-_hybridCase-_"),
///     "lower-hybrid-case",
/// );
/// assert_eq!(
///     typed_ident::str::convert::to_lower_kebab("--lower--kebab-case--"),
///     "lower-kebab-case",
/// );
/// assert_eq!(
///     typed_ident::str::convert::to_lower_kebab("__lower__snake_case__"),
///     "lower-snake-case",
/// );
/// assert_eq!(
///     typed_ident::str::convert::to_lower_kebab("__Upper__CamelCase__"),
///     "upper-camel-case",
/// );
/// assert_eq!(
///     typed_ident::str::convert::to_lower_kebab("-_Upper_-HybridCase_-"),
///     "upper-hybrid-case",
/// );
/// assert_eq!(
///     typed_ident::str::convert::to_lower_kebab("--UPPER--KEBAB-CASE--"),
///     "upper-kebab-case",
/// );
/// assert_eq!(
///     typed_ident::str::convert::to_lower_kebab("__UPPER__SNAKE_CASE__"),
///     "upper-snake-case",
/// );
/// ```
///
/// This form *WILL* attempt to validate the first character to
/// ensure it could be considered a valid identifier.
///
/// ```
/// assert_eq!(
///     typed_ident::str::convert::to_lower_kebab("_____"),
///     "-"
/// );
/// assert_eq!(
///     typed_ident::str::convert::to_lower_kebab("__2__Example__Camel__"),
///     "-2-example-camel"
/// );
/// ```
#[inline]
#[must_use = "formatting operations return displayable types, the original string is unmodified"]
pub fn to_lower_kebab(s: &str) -> String {
    to_lower_kebab_with::<Standard>(s)
}

/// Converts an identifier to lower-kebab format, using decorated form.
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
///     typed_ident::str::convert::to_lower_kebab_decorated("__lower__camelCase__"),
///     "--lower--camel-case--",
/// );
/// assert_eq!(
///     typed_ident::str::convert::to_lower_kebab_decorated("_-lower-_hybridCase-_"),
///     "--lower--hybrid-case--",
/// );
/// assert_eq!(
///     typed_ident::str::convert::to_lower_kebab_decorated("--lower--kebab-case--"),
///     "--lower--kebab-case--",
/// );
/// assert_eq!(
///     typed_ident::str::convert::to_lower_kebab_decorated("__lower__snake_case__"),
///     "--lower--snake-case--",
/// );
/// assert_eq!(
///     typed_ident::str::convert::to_lower_kebab_decorated("__Upper__CamelCase__"),
///     "--upper--camel-case--",
/// );
/// assert_eq!(
///     typed_ident::str::convert::to_lower_kebab_decorated("-_Upper_-HybridCase_-"),
///     "--upper--hybrid-case--",
/// );
/// assert_eq!(
///     typed_ident::str::convert::to_lower_kebab_decorated("--UPPER--KEBAB-CASE--"),
///     "--upper--kebab-case--",
/// );
/// assert_eq!(
///     typed_ident::str::convert::to_lower_kebab_decorated("__UPPER__SNAKE_CASE__"),
///     "--upper--snake-case--",
/// );
/// ```
#[inline]
#[must_use = "formatting operations return displayable types, the original string is unmodified"]
pub fn to_lower_kebab_decorated(s: &str) -> String {
    to_lower_kebab_decorated_with::<Standard>(s)
}

/// Converts an identifier to lower-snake format, using canonical form.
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
///     typed_ident::str::convert::to_lower_snake("__lower__camelCase__"),
///     "lower_camel_case",
/// );
/// assert_eq!(
///     typed_ident::str::convert::to_lower_snake("_-lower-_hybridCase-_"),
///     "lower_hybrid_case",
/// );
/// assert_eq!(
///     typed_ident::str::convert::to_lower_snake("--lower--kebab-case--"),
///     "lower_kebab_case",
/// );
/// assert_eq!(
///     typed_ident::str::convert::to_lower_snake("__lower__snake_case__"),
///     "lower_snake_case",
/// );
/// assert_eq!(
///     typed_ident::str::convert::to_lower_snake("__Upper__CamelCase__"),
///     "upper_camel_case",
/// );
/// assert_eq!(
///     typed_ident::str::convert::to_lower_snake("-_Upper_-HybridCase_-"),
///     "upper_hybrid_case",
/// );
/// assert_eq!(
///     typed_ident::str::convert::to_lower_snake("--UPPER--KEBAB-CASE--"),
///     "upper_kebab_case",
/// );
/// assert_eq!(
///     typed_ident::str::convert::to_lower_snake("__UPPER__SNAKE_CASE__"),
///     "upper_snake_case",
/// );
/// ```
///
/// This form *WILL* attempt to validate the first character to
/// ensure it could be considered a valid identifier.
///
/// ```
/// assert_eq!(
///     typed_ident::str::convert::to_lower_snake("_____"),
///     "_"
/// );
/// assert_eq!(
///     typed_ident::str::convert::to_lower_snake("__2__Example__Camel__"),
///     "_2_example_camel"
/// );
/// ```
#[inline]
#[must_use = "formatting operations return displayable types, the original string is unmodified"]
pub fn to_lower_snake(s: &str) -> String {
    to_lower_snake_with::<Standard>(s)
}

/// Converts an identifier to lower-snake format, using decorated form.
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
///     typed_ident::str::convert::to_lower_snake_decorated("__lower__camelCase__"),
///     "__lower__camel_case__",
/// );
/// assert_eq!(
///     typed_ident::str::convert::to_lower_snake_decorated("_-lower-_hybridCase-_"),
///     "__lower__hybrid_case__",
/// );
/// assert_eq!(
///     typed_ident::str::convert::to_lower_snake_decorated("--lower--kebab-case--"),
///     "__lower__kebab_case__",
/// );
/// assert_eq!(
///     typed_ident::str::convert::to_lower_snake_decorated("__lower__snake_case__"),
///     "__lower__snake_case__",
/// );
/// assert_eq!(
///     typed_ident::str::convert::to_lower_snake_decorated("__Upper__CamelCase__"),
///     "__upper__camel_case__",
/// );
/// assert_eq!(
///     typed_ident::str::convert::to_lower_snake_decorated("-_Upper_-HybridCase_-"),
///     "__upper__hybrid_case__",
/// );
/// assert_eq!(
///     typed_ident::str::convert::to_lower_snake_decorated("--UPPER--KEBAB-CASE--"),
///     "__upper__kebab_case__",
/// );
/// assert_eq!(
///     typed_ident::str::convert::to_lower_snake_decorated("__UPPER__SNAKE_CASE__"),
///     "__upper__snake_case__",
/// );
/// ```
#[inline]
#[must_use = "formatting operations return displayable types, the original string is unmodified"]
pub fn to_lower_snake_decorated(s: &str) -> String {
    to_lower_snake_decorated_with::<Standard>(s)
}

/// Converts an identifier to upper-camel format, using canonical form.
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
///     typed_ident::str::convert::to_upper_camel("__lower__camelCase__"),
///     "LowerCamelCase",
/// );
/// assert_eq!(
///     typed_ident::str::convert::to_upper_camel("_-lower-_hybridCase-_"),
///     "LowerHybridCase",
/// );
/// assert_eq!(
///     typed_ident::str::convert::to_upper_camel("--lower--kebab-case--"),
///     "LowerKebabCase",
/// );
/// assert_eq!(
///     typed_ident::str::convert::to_upper_camel("__lower__snake_case__"),
///     "LowerSnakeCase",
/// );
/// assert_eq!(
///     typed_ident::str::convert::to_upper_camel("__Upper__CamelCase__"),
///     "UpperCamelCase",
/// );
/// assert_eq!(
///     typed_ident::str::convert::to_upper_camel("-_Upper_-HybridCase_-"),
///     "UpperHybridCase",
/// );
/// assert_eq!(
///     typed_ident::str::convert::to_upper_camel("--UPPER--KEBAB-CASE--"),
///     "UpperKebabCase",
/// );
/// assert_eq!(
///     typed_ident::str::convert::to_upper_camel("__UPPER__SNAKE_CASE__"),
///     "UpperSnakeCase",
/// );
/// ```
///
/// This form *WILL* attempt to validate the first character to
/// ensure it could be considered a valid identifier.
///
/// ```
/// assert_eq!(
///     typed_ident::str::convert::to_upper_camel("_____"),
///     "_"
/// );
/// assert_eq!(
///     typed_ident::str::convert::to_upper_camel("__2__Example__Camel__"),
///     "_2ExampleCamel"
/// );
/// ```
#[inline]
#[must_use = "formatting operations return displayable types, the original string is unmodified"]
pub fn to_upper_camel(s: &str) -> String {
    to_upper_camel_with::<Standard>(s)
}

/// Converts an identifier to upper-camel format, using decorated form.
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
///     typed_ident::str::convert::to_upper_camel_decorated("__lower__camelCase__"),
///     "__Lower__CamelCase__",
/// );
/// assert_eq!(
///     typed_ident::str::convert::to_upper_camel_decorated("_-lower-_hybridCase-_"),
///     "__Lower__HybridCase__",
/// );
/// assert_eq!(
///     typed_ident::str::convert::to_upper_camel_decorated("--lower--kebab-case--"),
///     "__Lower__KebabCase__",
/// );
/// assert_eq!(
///     typed_ident::str::convert::to_upper_camel_decorated("__lower__snake_case__"),
///     "__Lower__SnakeCase__",
/// );
/// assert_eq!(
///     typed_ident::str::convert::to_upper_camel_decorated("__Upper__CamelCase__"),
///     "__Upper__CamelCase__",
/// );
/// assert_eq!(
///     typed_ident::str::convert::to_upper_camel_decorated("-_Upper_-HybridCase_-"),
///     "__Upper__HybridCase__",
/// );
/// assert_eq!(
///     typed_ident::str::convert::to_upper_camel_decorated("--UPPER--KEBAB-CASE--"),
///     "__Upper__KebabCase__",
/// );
/// assert_eq!(
///     typed_ident::str::convert::to_upper_camel_decorated("__UPPER__SNAKE_CASE__"),
///     "__Upper__SnakeCase__",
/// );
/// ```
#[inline]
#[must_use = "formatting operations return displayable types, the original string is unmodified"]
pub fn to_upper_camel_decorated(s: &str) -> String {
    to_upper_camel_decorated_with::<Standard>(s)
}

/// Converts an identifier to upper-camel format, using delimited form.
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
///     typed_ident::str::convert::to_upper_camel_delimited("__lower__camelCase__"),
///     "__Lower__CamelCase__",
/// );
/// assert_eq!(
///     typed_ident::str::convert::to_upper_camel_delimited("_-lower-_hybridCase-_"),
///     "__Lower__HybridCase__",
/// );
/// assert_eq!(
///     typed_ident::str::convert::to_upper_camel_delimited("--lower--kebab-case--"),
///     "__Lower__Kebab_Case__",
/// );
/// assert_eq!(
///     typed_ident::str::convert::to_upper_camel_delimited("__lower__snake_case__"),
///     "__Lower__Snake_Case__",
/// );
/// assert_eq!(
///     typed_ident::str::convert::to_upper_camel_delimited("__Upper__CamelCase__"),
///     "__Upper__CamelCase__",
/// );
/// assert_eq!(
///     typed_ident::str::convert::to_upper_camel_delimited("-_Upper_-HybridCase_-"),
///     "__Upper__HybridCase__",
/// );
/// assert_eq!(
///     typed_ident::str::convert::to_upper_camel_delimited("--UPPER--KEBAB-CASE--"),
///     "__Upper__Kebab_Case__",
/// );
/// assert_eq!(
///     typed_ident::str::convert::to_upper_camel_delimited("__UPPER__SNAKE_CASE__"),
///     "__Upper__Snake_Case__",
/// );
/// ```
#[inline]
#[must_use = "formatting operations return displayable types, the original string is unmodified"]
pub fn to_upper_camel_delimited(s: &str) -> String {
    to_upper_camel_delimited_with::<Standard>(s)
}

/// Converts an identifier to upper-hybrid format, using canonical form.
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
///     typed_ident::str::convert::to_upper_hybrid("__lower__camelCase__", AsciiFlatLine::LowLine),
///     "LowerCamelCase",
/// );
/// assert_eq!(
///     typed_ident::str::convert::to_upper_hybrid("_-lower-_hybridCase-_", AsciiFlatLine::LowLine),
///     "LowerHybridCase",
/// );
/// assert_eq!(
///     typed_ident::str::convert::to_upper_hybrid("--lower--kebab-case--", AsciiFlatLine::LowLine),
///     "LowerKebabCase",
/// );
/// assert_eq!(
///     typed_ident::str::convert::to_upper_hybrid("__lower__snake_case__", AsciiFlatLine::LowLine),
///     "LowerSnakeCase",
/// );
/// assert_eq!(
///     typed_ident::str::convert::to_upper_hybrid("__Upper__CamelCase__", AsciiFlatLine::LowLine),
///     "UpperCamelCase",
/// );
/// assert_eq!(
///     typed_ident::str::convert::to_upper_hybrid("-_Upper_-HybridCase_-", AsciiFlatLine::LowLine),
///     "UpperHybridCase",
/// );
/// assert_eq!(
///     typed_ident::str::convert::to_upper_hybrid("--UPPER--KEBAB-CASE--", AsciiFlatLine::LowLine),
///     "UpperKebabCase",
/// );
/// assert_eq!(
///     typed_ident::str::convert::to_upper_hybrid("__UPPER__SNAKE_CASE__", AsciiFlatLine::LowLine),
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
///     typed_ident::str::convert::to_upper_hybrid("_____", AsciiFlatLine::LowLine),
///     "_"
/// );
/// assert_eq!(
///     typed_ident::str::convert::to_upper_hybrid("__2__Example__Camel__", AsciiFlatLine::LowLine),
///     "_2ExampleCamel"
/// );
/// ```
#[inline]
#[must_use = "formatting operations return displayable types, the original string is unmodified"]
pub fn to_upper_hybrid(s: &str, default_delim: AsciiFlatLine) -> String {
    to_upper_hybrid_with::<Standard>(s, default_delim)
}

/// Converts an identifier to upper-hybrid format, using decorated form.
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
///     typed_ident::str::convert::to_upper_hybrid_decorated("__lower__camelCase__", AsciiFlatLine::LowLine),
///     "__Lower__CamelCase__",
/// );
/// assert_eq!(
///     typed_ident::str::convert::to_upper_hybrid_decorated("_-lower-_hybridCase-_", AsciiFlatLine::LowLine),
///     "_-Lower-_HybridCase-_",
/// );
/// assert_eq!(
///     typed_ident::str::convert::to_upper_hybrid_decorated("--lower--kebab-case--", AsciiFlatLine::LowLine),
///     "--Lower--KebabCase--",
/// );
/// assert_eq!(
///     typed_ident::str::convert::to_upper_hybrid_decorated("__lower__snake_case__", AsciiFlatLine::LowLine),
///     "__Lower__SnakeCase__",
/// );
/// assert_eq!(
///     typed_ident::str::convert::to_upper_hybrid_decorated("__Upper__CamelCase__", AsciiFlatLine::LowLine),
///     "__Upper__CamelCase__",
/// );
/// assert_eq!(
///     typed_ident::str::convert::to_upper_hybrid_decorated("-_Upper_-HybridCase_-", AsciiFlatLine::LowLine),
///     "-_Upper_-HybridCase_-",
/// );
/// assert_eq!(
///     typed_ident::str::convert::to_upper_hybrid_decorated("--UPPER--KEBAB-CASE--", AsciiFlatLine::LowLine),
///     "--Upper--KebabCase--",
/// );
/// assert_eq!(
///     typed_ident::str::convert::to_upper_hybrid_decorated("__UPPER__SNAKE_CASE__", AsciiFlatLine::LowLine),
///     "__Upper__SnakeCase__",
/// );
/// ```
#[inline]
#[must_use = "formatting operations return displayable types, the original string is unmodified"]
pub fn to_upper_hybrid_decorated(s: &str, default_delim: AsciiFlatLine) -> String {
    to_upper_hybrid_decorated_with::<Standard>(s, default_delim)
}

/// Converts an identifier to upper-hybrid format, using delimited form.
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
///     typed_ident::str::convert::to_upper_hybrid_delimited("__lower__camelCase__", AsciiFlatLine::LowLine),
///     "__Lower__CamelCase__",
/// );
/// assert_eq!(
///     typed_ident::str::convert::to_upper_hybrid_delimited("_-lower-_hybridCase-_", AsciiFlatLine::LowLine),
///     "_-Lower-_HybridCase-_",
/// );
/// assert_eq!(
///     typed_ident::str::convert::to_upper_hybrid_delimited("--lower--kebab-case--", AsciiFlatLine::LowLine),
///     "--Lower--Kebab-Case--",
/// );
/// assert_eq!(
///     typed_ident::str::convert::to_upper_hybrid_delimited("__lower__snake_case__", AsciiFlatLine::LowLine),
///     "__Lower__Snake_Case__",
/// );
/// assert_eq!(
///     typed_ident::str::convert::to_upper_hybrid_delimited("__Upper__CamelCase__", AsciiFlatLine::LowLine),
///     "__Upper__CamelCase__",
/// );
/// assert_eq!(
///     typed_ident::str::convert::to_upper_hybrid_delimited("-_Upper_-HybridCase_-", AsciiFlatLine::LowLine),
///     "-_Upper_-HybridCase_-",
/// );
/// assert_eq!(
///     typed_ident::str::convert::to_upper_hybrid_delimited("--UPPER--KEBAB-CASE--", AsciiFlatLine::LowLine),
///     "--Upper--Kebab-Case--",
/// );
/// assert_eq!(
///     typed_ident::str::convert::to_upper_hybrid_delimited("__UPPER__SNAKE_CASE__", AsciiFlatLine::LowLine),
///     "__Upper__Snake_Case__",
/// );
/// ```
#[inline]
#[must_use = "formatting operations return displayable types, the original string is unmodified"]
pub fn to_upper_hybrid_delimited(s: &str, default_delim: AsciiFlatLine) -> String {
    to_upper_hybrid_delimited_with::<Standard>(s, default_delim)
}

/// Converts an identifier to upper-kebab format, using canonical form.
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
///     typed_ident::str::convert::to_upper_kebab("__lower__camelCase__"),
///     "LOWER-CAMEL-CASE",
/// );
/// assert_eq!(
///     typed_ident::str::convert::to_upper_kebab("_-lower-_hybridCase-_"),
///     "LOWER-HYBRID-CASE",
/// );
/// assert_eq!(
///     typed_ident::str::convert::to_upper_kebab("--lower--kebab-case--"),
///     "LOWER-KEBAB-CASE",
/// );
/// assert_eq!(
///     typed_ident::str::convert::to_upper_kebab("__lower__snake_case__"),
///     "LOWER-SNAKE-CASE",
/// );
/// assert_eq!(
///     typed_ident::str::convert::to_upper_kebab("__Upper__CamelCase__"),
///     "UPPER-CAMEL-CASE",
/// );
/// assert_eq!(
///     typed_ident::str::convert::to_upper_kebab("-_Upper_-HybridCase_-"),
///     "UPPER-HYBRID-CASE",
/// );
/// assert_eq!(
///     typed_ident::str::convert::to_upper_kebab("--UPPER--KEBAB-CASE--"),
///     "UPPER-KEBAB-CASE",
/// );
/// assert_eq!(
///     typed_ident::str::convert::to_upper_kebab("__UPPER__SNAKE_CASE__"),
///     "UPPER-SNAKE-CASE",
/// );
/// ```
///
/// This form *WILL* attempt to validate the first character to
/// ensure it could be considered a valid identifier.
///
/// ```
/// assert_eq!(
///     typed_ident::str::convert::to_upper_kebab("_____"),
///     "-"
/// );
/// assert_eq!(
///     typed_ident::str::convert::to_upper_kebab("__2__Example__Camel__"),
///     "-2-EXAMPLE-CAMEL"
/// );
/// ```
#[inline]
#[must_use = "formatting operations return displayable types, the original string is unmodified"]
pub fn to_upper_kebab(s: &str) -> String {
    to_upper_kebab_with::<Standard>(s)
}

/// Converts an identifier to upper-kebab format, using decorated form.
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
///     typed_ident::str::convert::to_upper_kebab_decorated("__lower__camelCase__"),
///     "--LOWER--CAMEL-CASE--",
/// );
/// assert_eq!(
///     typed_ident::str::convert::to_upper_kebab_decorated("_-lower-_hybridCase-_"),
///     "--LOWER--HYBRID-CASE--",
/// );
/// assert_eq!(
///     typed_ident::str::convert::to_upper_kebab_decorated("--lower--kebab-case--"),
///     "--LOWER--KEBAB-CASE--",
/// );
/// assert_eq!(
///     typed_ident::str::convert::to_upper_kebab_decorated("__lower__snake_case__"),
///     "--LOWER--SNAKE-CASE--",
/// );
/// assert_eq!(
///     typed_ident::str::convert::to_upper_kebab_decorated("__Upper__CamelCase__"),
///     "--UPPER--CAMEL-CASE--",
/// );
/// assert_eq!(
///     typed_ident::str::convert::to_upper_kebab_decorated("-_Upper_-HybridCase_-"),
///     "--UPPER--HYBRID-CASE--",
/// );
/// assert_eq!(
///     typed_ident::str::convert::to_upper_kebab_decorated("--UPPER--KEBAB-CASE--"),
///     "--UPPER--KEBAB-CASE--",
/// );
/// assert_eq!(
///     typed_ident::str::convert::to_upper_kebab_decorated("__UPPER__SNAKE_CASE__"),
///     "--UPPER--SNAKE-CASE--",
/// );
/// ```
#[inline]
#[must_use = "formatting operations return displayable types, the original string is unmodified"]
pub fn to_upper_kebab_decorated(s: &str) -> String {
    to_upper_kebab_decorated_with::<Standard>(s)
}

/// Converts an identifier to upper-snake format, using canonical form.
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
///     typed_ident::str::convert::to_upper_snake("__lower__camelCase__"),
///     "LOWER_CAMEL_CASE",
/// );
/// assert_eq!(
///     typed_ident::str::convert::to_upper_snake("_-lower-_hybridCase-_"),
///     "LOWER_HYBRID_CASE",
/// );
/// assert_eq!(
///     typed_ident::str::convert::to_upper_snake("--lower--kebab-case--"),
///     "LOWER_KEBAB_CASE",
/// );
/// assert_eq!(
///     typed_ident::str::convert::to_upper_snake("__lower__snake_case__"),
///     "LOWER_SNAKE_CASE",
/// );
/// assert_eq!(
///     typed_ident::str::convert::to_upper_snake("__Upper__CamelCase__"),
///     "UPPER_CAMEL_CASE",
/// );
/// assert_eq!(
///     typed_ident::str::convert::to_upper_snake("-_Upper_-HybridCase_-"),
///     "UPPER_HYBRID_CASE",
/// );
/// assert_eq!(
///     typed_ident::str::convert::to_upper_snake("--UPPER--KEBAB-CASE--"),
///     "UPPER_KEBAB_CASE",
/// );
/// assert_eq!(
///     typed_ident::str::convert::to_upper_snake("__UPPER__SNAKE_CASE__"),
///     "UPPER_SNAKE_CASE",
/// );
/// ```
///
/// This form *WILL* attempt to validate the first character to
/// ensure it could be considered a valid identifier.
///
/// ```
/// assert_eq!(
///     typed_ident::str::convert::to_upper_snake("_____"),
///     "_"
/// );
/// assert_eq!(
///     typed_ident::str::convert::to_upper_snake("__2__Example__Camel__"),
///     "_2_EXAMPLE_CAMEL"
/// );
/// ```
#[inline]
#[must_use = "formatting operations return displayable types, the original string is unmodified"]
pub fn to_upper_snake(s: &str) -> String {
    to_upper_snake_with::<Standard>(s)
}

/// Converts an identifier to upper-snake format, using decorated form.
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
///     typed_ident::str::convert::to_upper_snake_decorated("__lower__camelCase__"),
///     "__LOWER__CAMEL_CASE__",
/// );
/// assert_eq!(
///     typed_ident::str::convert::to_upper_snake_decorated("_-lower-_hybridCase-_"),
///     "__LOWER__HYBRID_CASE__",
/// );
/// assert_eq!(
///     typed_ident::str::convert::to_upper_snake_decorated("--lower--kebab-case--"),
///     "__LOWER__KEBAB_CASE__",
/// );
/// assert_eq!(
///     typed_ident::str::convert::to_upper_snake_decorated("__lower__snake_case__"),
///     "__LOWER__SNAKE_CASE__",
/// );
/// assert_eq!(
///     typed_ident::str::convert::to_upper_snake_decorated("__Upper__CamelCase__"),
///     "__UPPER__CAMEL_CASE__",
/// );
/// assert_eq!(
///     typed_ident::str::convert::to_upper_snake_decorated("-_Upper_-HybridCase_-"),
///     "__UPPER__HYBRID_CASE__",
/// );
/// assert_eq!(
///     typed_ident::str::convert::to_upper_snake_decorated("--UPPER--KEBAB-CASE--"),
///     "__UPPER__KEBAB_CASE__",
/// );
/// assert_eq!(
///     typed_ident::str::convert::to_upper_snake_decorated("__UPPER__SNAKE_CASE__"),
///     "__UPPER__SNAKE_CASE__",
/// );
/// ```
#[inline]
#[must_use = "formatting operations return displayable types, the original string is unmodified"]
pub fn to_upper_snake_decorated(s: &str) -> String {
    to_upper_snake_decorated_with::<Standard>(s)
}

/// Converts an identifier to lower-camel format, using canonical form, with an
/// alternate boundary.
///
/// If you plan on using the default [`Standard`] boundary, use
/// [`to_lower_camel`] instead.
///
/// See the [`fmt`] module for more details.
///
/// [`fmt`]: crate::fmt
#[inline]
#[must_use = "formatting operations return displayable types, the original string is unmodified"]
pub fn to_lower_camel_with<B: Boundary + 'static>(s: &str) -> String {
    handle_conversion(s, |s| crate::str::fmt::as_lower_camel_with::<B>(s))
}

/// Converts an identifier to lower-camel format, using decorated form, with an
/// alternate boundary.
///
/// If you plan on using the default [`Standard`] boundary, use
/// [`to_lower_camel_decorated`] instead.
///
/// See the [`fmt`] module for more details.
///
/// [`fmt`]: crate::fmt
#[inline]
#[must_use = "formatting operations return displayable types, the original string is unmodified"]
pub fn to_lower_camel_decorated_with<B: Boundary + 'static>(s: &str) -> String {
    handle_conversion(s, |s| {
        crate::str::fmt::as_lower_camel_decorated_with::<B>(s)
    })
}

/// Converts an identifier to lower-camel format, using delimited form, with an
/// alternate boundary.
///
/// If you plan on using the default [`Standard`] boundary, use
/// [`to_lower_camel_delimited`] instead.
///
/// See the [`fmt`] module for more details.
///
/// [`fmt`]: crate::fmt
#[inline]
#[must_use = "formatting operations return displayable types, the original string is unmodified"]
pub fn to_lower_camel_delimited_with<B: Boundary + 'static>(s: &str) -> String {
    handle_conversion(s, |s| {
        crate::str::fmt::as_lower_camel_delimited_with::<B>(s)
    })
}

/// Converts an identifier to lower-hybrid format, using canonical form, with an
/// alternate boundary.
///
/// If you plan on using the default [`Standard`] boundary, use
/// [`to_lower_hybrid`] instead.
///
/// See the [`fmt`] module for more details.
///
/// [`fmt`]: crate::fmt
#[inline]
#[must_use = "formatting operations return displayable types, the original string is unmodified"]
pub fn to_lower_hybrid_with<B: Boundary + 'static>(
    s: &str,
    default_delim: AsciiFlatLine,
) -> String {
    handle_conversion(s, |s| {
        crate::str::fmt::as_lower_hybrid_with::<B>(s, default_delim)
    })
}

/// Converts an identifier to lower-hybrid format, using decorated form, with an
/// alternate boundary.
///
/// If you plan on using the default [`Standard`] boundary, use
/// [`to_lower_hybrid_decorated`] instead.
///
/// See the [`fmt`] module for more details.
///
/// [`fmt`]: crate::fmt
#[inline]
#[must_use = "formatting operations return displayable types, the original string is unmodified"]
pub fn to_lower_hybrid_decorated_with<B: Boundary + 'static>(
    s: &str,
    default_delim: AsciiFlatLine,
) -> String {
    handle_conversion(s, |s| {
        crate::str::fmt::as_lower_hybrid_decorated_with::<B>(s, default_delim)
    })
}

/// Converts an identifier to lower-hybrid format, using delimited form, with an
/// alternate boundary.
///
/// If you plan on using the default [`Standard`] boundary, use
/// [`to_lower_hybrid_delimited`] instead.
///
/// See the [`fmt`] module for more details.
///
/// [`fmt`]: crate::fmt
#[inline]
#[must_use = "formatting operations return displayable types, the original string is unmodified"]
pub fn to_lower_hybrid_delimited_with<B: Boundary + 'static>(
    s: &str,
    default_delim: AsciiFlatLine,
) -> String {
    handle_conversion(s, |s| {
        crate::str::fmt::as_lower_hybrid_delimited_with::<B>(s, default_delim)
    })
}

/// Converts an identifier to lower-kebab format, using canonical form, with an
/// alternate boundary.
///
/// If you plan on using the default [`Standard`] boundary, use
/// [`to_lower_kebab`] instead.
///
/// See the [`fmt`] module for more details.
///
/// [`fmt`]: crate::fmt
#[inline]
#[must_use = "formatting operations return displayable types, the original string is unmodified"]
pub fn to_lower_kebab_with<B: Boundary + 'static>(s: &str) -> String {
    handle_conversion(s, |s| crate::str::fmt::as_lower_kebab_with::<B>(s))
}

/// Converts an identifier to lower-kebab format, using decorated form, with an
/// alternate boundary.
///
/// If you plan on using the default [`Standard`] boundary, use
/// [`to_lower_kebab_decorated`] instead.
///
/// See the [`fmt`] module for more details.
///
/// [`fmt`]: crate::fmt
#[inline]
#[must_use = "formatting operations return displayable types, the original string is unmodified"]
pub fn to_lower_kebab_decorated_with<B: Boundary + 'static>(s: &str) -> String {
    handle_conversion(s, |s| {
        crate::str::fmt::as_lower_kebab_decorated_with::<B>(s)
    })
}

/// Converts an identifier to lower-snake format, using canonical form, with an
/// alternate boundary.
///
/// If you plan on using the default [`Standard`] boundary, use
/// [`to_lower_snake`] instead.
///
/// See the [`fmt`] module for more details.
///
/// [`fmt`]: crate::fmt
#[inline]
#[must_use = "formatting operations return displayable types, the original string is unmodified"]
pub fn to_lower_snake_with<B: Boundary + 'static>(s: &str) -> String {
    handle_conversion(s, |s| crate::str::fmt::as_lower_snake_with::<B>(s))
}

/// Converts an identifier to lower-snake format, using decorated form, with an
/// alternate boundary.
///
/// If you plan on using the default [`Standard`] boundary, use
/// [`to_lower_snake_decorated`] instead.
///
/// See the [`fmt`] module for more details.
///
/// [`fmt`]: crate::fmt
#[inline]
#[must_use = "formatting operations return displayable types, the original string is unmodified"]
pub fn to_lower_snake_decorated_with<B: Boundary + 'static>(s: &str) -> String {
    handle_conversion(s, |s| {
        crate::str::fmt::as_lower_snake_decorated_with::<B>(s)
    })
}

/// Converts an identifier to upper-camel format, using canonical form, with an
/// alternate boundary.
///
/// If you plan on using the default [`Standard`] boundary, use
/// [`to_upper_camel`] instead.
///
/// See the [`fmt`] module for more details.
///
/// [`fmt`]: crate::fmt
#[inline]
#[must_use = "formatting operations return displayable types, the original string is unmodified"]
pub fn to_upper_camel_with<B: Boundary + 'static>(s: &str) -> String {
    handle_conversion(s, |s| crate::str::fmt::as_upper_camel_with::<B>(s))
}

/// Converts an identifier to upper-camel format, using decorated form, with an
/// alternate boundary.
///
/// If you plan on using the default [`Standard`] boundary, use
/// [`to_upper_camel_decorated`] instead.
///
/// See the [`fmt`] module for more details.
///
/// [`fmt`]: crate::fmt
#[inline]
#[must_use = "formatting operations return displayable types, the original string is unmodified"]
pub fn to_upper_camel_decorated_with<B: Boundary + 'static>(s: &str) -> String {
    handle_conversion(s, |s| {
        crate::str::fmt::as_upper_camel_decorated_with::<B>(s)
    })
}

/// Converts an identifier to upper-camel format, using delimited form, with an
/// alternate boundary.
///
/// If you plan on using the default [`Standard`] boundary, use
/// [`to_upper_camel_delimited`] instead.
///
/// See the [`fmt`] module for more details.
///
/// [`fmt`]: crate::fmt
#[inline]
#[must_use = "formatting operations return displayable types, the original string is unmodified"]
pub fn to_upper_camel_delimited_with<B: Boundary + 'static>(s: &str) -> String {
    handle_conversion(s, |s| {
        crate::str::fmt::as_upper_camel_delimited_with::<B>(s)
    })
}

/// Converts an identifier to upper-hybrid format, using canonical form, with an
/// alternate boundary.
///
/// If you plan on using the default [`Standard`] boundary, use
/// [`to_upper_hybrid`] instead.
///
/// See the [`fmt`] module for more details.
///
/// [`fmt`]: crate::fmt
#[inline]
#[must_use = "formatting operations return displayable types, the original string is unmodified"]
pub fn to_upper_hybrid_with<B: Boundary + 'static>(
    s: &str,
    default_delim: AsciiFlatLine,
) -> String {
    handle_conversion(s, |s| {
        crate::str::fmt::as_upper_hybrid_with::<B>(s, default_delim)
    })
}

/// Converts an identifier to upper-hybrid format, using decorated form, with an
/// alternate boundary.
///
/// If you plan on using the default [`Standard`] boundary, use
/// [`to_upper_hybrid_decorated`] instead.
///
/// See the [`fmt`] module for more details.
///
/// [`fmt`]: crate::fmt
#[inline]
#[must_use = "formatting operations return displayable types, the original string is unmodified"]
pub fn to_upper_hybrid_decorated_with<B: Boundary + 'static>(
    s: &str,
    default_delim: AsciiFlatLine,
) -> String {
    handle_conversion(s, |s| {
        crate::str::fmt::as_upper_hybrid_decorated_with::<B>(s, default_delim)
    })
}

/// Converts an identifier to upper-hybrid format, using delimited form, with an
/// alternate boundary.
///
/// If you plan on using the default [`Standard`] boundary, use
/// [`to_upper_hybrid_delimited`] instead.
///
/// See the [`fmt`] module for more details.
///
/// [`fmt`]: crate::fmt
#[inline]
#[must_use = "formatting operations return displayable types, the original string is unmodified"]
pub fn to_upper_hybrid_delimited_with<B: Boundary + 'static>(
    s: &str,
    default_delim: AsciiFlatLine,
) -> String {
    handle_conversion(s, |s| {
        crate::str::fmt::as_upper_hybrid_delimited_with::<B>(s, default_delim)
    })
}

/// Converts an identifier to upper-kebab format, using canonical form, with an
/// alternate boundary.
///
/// If you plan on using the default [`Standard`] boundary, use
/// [`to_upper_kebab`] instead.
///
/// See the [`fmt`] module for more details.
///
/// [`fmt`]: crate::fmt
#[inline]
#[must_use = "formatting operations return displayable types, the original string is unmodified"]
pub fn to_upper_kebab_with<B: Boundary + 'static>(s: &str) -> String {
    handle_conversion(s, |s| crate::str::fmt::as_upper_kebab_with::<B>(s))
}

/// Converts an identifier to upper-kebab format, using decorated form, with an
/// alternate boundary.
///
/// If you plan on using the default [`Standard`] boundary, use
/// [`to_upper_kebab_decorated`] instead.
///
/// See the [`fmt`] module for more details.
///
/// [`fmt`]: crate::fmt
#[inline]
#[must_use = "formatting operations return displayable types, the original string is unmodified"]
pub fn to_upper_kebab_decorated_with<B: Boundary + 'static>(s: &str) -> String {
    handle_conversion(s, |s| {
        crate::str::fmt::as_upper_kebab_decorated_with::<B>(s)
    })
}

/// Converts an identifier to upper-snake format, using canonical form, with an
/// alternate boundary.
///
/// If you plan on using the default [`Standard`] boundary, use
/// [`to_upper_snake`] instead.
///
/// See the [`fmt`] module for more details.
///
/// [`fmt`]: crate::fmt
#[inline]
#[must_use = "formatting operations return displayable types, the original string is unmodified"]
pub fn to_upper_snake_with<B: Boundary + 'static>(s: &str) -> String {
    handle_conversion(s, |s| crate::str::fmt::as_upper_snake_with::<B>(s))
}

/// Converts an identifier to upper-snake format, using decorated form, with an
/// alternate boundary.
///
/// If you plan on using the default [`Standard`] boundary, use
/// [`to_upper_snake_decorated`] instead.
///
/// See the [`fmt`] module for more details.
///
/// [`fmt`]: crate::fmt
#[inline]
#[must_use = "formatting operations return displayable types, the original string is unmodified"]
pub fn to_upper_snake_decorated_with<B: Boundary + 'static>(s: &str) -> String {
    handle_conversion(s, |s| {
        crate::str::fmt::as_upper_snake_decorated_with::<B>(s)
    })
}
