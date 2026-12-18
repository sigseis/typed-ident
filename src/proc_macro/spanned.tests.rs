// =============================================================================
// USES
// =============================================================================

// -----------------------------------------------------------------------------
use super::*;
use crate::TypedIdent;
use crate::presets::{ascii, strict, unicode};
use std_alloc::vec::Vec;

// =============================================================================
// CONSTANTS
// =============================================================================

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

// -----------------------------------------------------------------------------
const RESERVED_RAW_IDENTIFIERS: &[&str] = &["Self", "_", "crate", "self", "super"];

// -----------------------------------------------------------------------------
const TEST_NON_KEYWORD_IDENTIFIERS: &[&str] = &["CamelCase", "_test_ident", "snake_case"];

// =============================================================================
// HELPERS
// =============================================================================

// -----------------------------------------------------------------------------
macro_rules! test_reserved_raw_panic {
    (
        module=$module:ident,
        test_value=$test_value:literal,
    ) => {
        mod $module {
            use super::*;

            #[test]
            #[cfg(feature = "quote")]
            #[should_panic]
            fn quoted_typed_ident_panics() {
                let ident = ascii::CamelIdent::new_spanned_raw($test_value, Span::call_site()).unwrap();
                let _ = quote::quote!(#ident);
            }

            #[test]
            #[should_panic]
            fn to_proc_ident_panics() {
                let ident = ascii::CamelIdent::new_spanned_raw($test_value, Span::call_site()).unwrap();
                let _ = ident.to_proc_ident();
            }
        }
    };
}

// -----------------------------------------------------------------------------
#[track_caller]
#[cfg(feature = "quote")]
fn quoted_typed_ident<I: TypedIdent + ?Sized>(test_value: &str)
where
    I::Delimiter: crate::syntax::SubsetOf<crate::syntax::delimiter::LowLine>,
    I::Profile:
        crate::syntax::SubsetOf<crate::syntax::profile::Mixed<crate::syntax::profile::Unicode>>,
{
    if RESERVED_RAW_IDENTIFIERS.contains(&test_value) {
        return;
    }
    let Ok(typed_ident) = I::new_spanned(test_value, Span::call_site()) else {
        return;
    };
    let expected = proc_macro2::Ident::new(test_value, Span::call_site());

    // Automatic conversion back to proc_macro2 (quote).
    let quoted = quote::quote!(#typed_ident);
    let Some(TokenTree::Ident(destructured_ident)) = quoted.into_iter().next() else {
        panic!("Unexpected TokenTree variant");
    };
    assert_eq!(destructured_ident, expected);
}

// -----------------------------------------------------------------------------
#[track_caller]
#[cfg(feature = "quote")]
fn quoted_typed_ident_raw<I: TypedIdent + ?Sized>(test_value: &str)
where
    I::Delimiter: crate::syntax::SubsetOf<crate::syntax::delimiter::LowLine>,
    I::Profile:
        crate::syntax::SubsetOf<crate::syntax::profile::Mixed<crate::syntax::profile::Unicode>>,
{
    if RESERVED_RAW_IDENTIFIERS.contains(&test_value) {
        return;
    }
    let Ok(typed_ident) = I::new_spanned_raw(test_value, Span::call_site()) else {
        return;
    };
    let expected = proc_macro2::Ident::new_raw(test_value, Span::call_site());

    // Automatic conversion back to proc_macro2 (quote).
    let quoted = quote::quote!(#typed_ident);
    let Some(TokenTree::Ident(destructured_ident)) = quoted.into_iter().next() else {
        panic!("Unexpected TokenTree variant");
    };
    assert_eq!(destructured_ident, expected);
}

// -----------------------------------------------------------------------------
#[track_caller]
fn to_proc_ident<I: TypedIdent + ?Sized>(test_value: &str)
where
    I::Delimiter: crate::syntax::SubsetOf<crate::syntax::delimiter::LowLine>,
    I::Profile:
        crate::syntax::SubsetOf<crate::syntax::profile::Mixed<crate::syntax::profile::Unicode>>,
{
    if RESERVED_RAW_IDENTIFIERS.contains(&test_value) {
        return;
    }
    let Ok(typed_ident) = I::new_spanned(test_value, Span::call_site()) else {
        return;
    };
    let expected = proc_macro2::Ident::new(test_value, Span::call_site());

    // Explicit conversion back to proc_macro2.
    let proc_ident = typed_ident.to_proc_ident();
    assert_eq!(proc_ident, expected);

    // Automatic conversion back to proc_macro2 (Ident).
    let auto_ident: proc_macro2::Ident = (&typed_ident).into();
    assert_eq!(auto_ident, expected);

    // Automatic conversion back to proc_macro2 (TokenTree).
    let token_tree: TokenTree = typed_ident.into();
    let TokenTree::Ident(destructured_ident) = token_tree else {
        panic!("Unexpected TokenTree variant");
    };
    assert_eq!(destructured_ident, expected);
}

// -----------------------------------------------------------------------------
#[track_caller]
fn to_proc_ident_raw<I: TypedIdent + ?Sized>(test_value: &str)
where
    I::Delimiter: crate::syntax::SubsetOf<crate::syntax::delimiter::LowLine>,
    I::Profile:
        crate::syntax::SubsetOf<crate::syntax::profile::Mixed<crate::syntax::profile::Unicode>>,
{
    if RESERVED_RAW_IDENTIFIERS.contains(&test_value) {
        return;
    }
    let Ok(typed_ident) = I::new_spanned_raw(test_value, Span::call_site()) else {
        return;
    };
    let expected = proc_macro2::Ident::new_raw(test_value, Span::call_site());

    // Explicit conversion back to proc_macro2.
    let proc_ident = typed_ident.to_proc_ident();
    assert_eq!(proc_ident, expected);

    // Automatic conversion back to proc_macro2 (Ident).
    let auto_ident: proc_macro2::Ident = (&typed_ident).into();
    assert_eq!(auto_ident, expected);

    // Automatic conversion back to proc_macro2 (TokenTree).
    let token_tree: TokenTree = typed_ident.into();
    let TokenTree::Ident(destructured_ident) = token_tree else {
        panic!("Unexpected TokenTree variant");
    };
    assert_eq!(destructured_ident, expected);
}

// =============================================================================
// TESTS
// =============================================================================

// -----------------------------------------------------------------------------
test_reserved_raw_panic! {
    module=raw_reserved__,
    test_value="_",
}
test_reserved_raw_panic! {
    module=raw_reserved_self,
    test_value="self",
}
test_reserved_raw_panic! {
    module=raw_reserved_self_upper,
    test_value="Self",
}
test_reserved_raw_panic! {
    module=raw_reserved_crate,
    test_value="crate",
}
test_reserved_raw_panic! {
    module=raw_reserved_super,
    test_value="super",
}

// -----------------------------------------------------------------------------
#[test]
fn validate_baked_constant_ordering() {
    fn sorted<'a>(slice: &[&'a str]) -> Vec<&'a str> {
        let mut vec = slice.to_vec();
        vec.sort();
        vec
    }
    assert!(
        RESERVED_IDENTIFIERS.is_sorted(),
        "expected: {:?}",
        sorted(RESERVED_IDENTIFIERS)
    );
    assert!(
        RESERVED_RAW_IDENTIFIERS.is_sorted(),
        "expected: {:?}",
        sorted(RESERVED_RAW_IDENTIFIERS)
    );
    assert!(
        STRICT_IDENTIFIERS.is_sorted(),
        "expected: {:?}",
        sorted(STRICT_IDENTIFIERS)
    );
}

// -----------------------------------------------------------------------------
#[test]
#[cfg(feature = "quote")]
fn quoted_typed_ident_non_keyword() {
    for test_value in TEST_NON_KEYWORD_IDENTIFIERS {
        quoted_typed_ident::<ascii::CamelIdent>(test_value);
        quoted_typed_ident::<ascii::CasedCamelIdent>(test_value);
        quoted_typed_ident::<ascii::UpperCamelIdent>(test_value);
        quoted_typed_ident::<ascii::LowerCamelIdent>(test_value);
        quoted_typed_ident::<ascii::SnakeIdent>(test_value);
        quoted_typed_ident::<ascii::CasedSnakeIdent>(test_value);
        quoted_typed_ident::<ascii::UpperSnakeIdent>(test_value);
        quoted_typed_ident::<ascii::LowerSnakeIdent>(test_value);

        quoted_typed_ident::<strict::CamelIdent>(test_value);
        quoted_typed_ident::<strict::CasedCamelIdent>(test_value);
        quoted_typed_ident::<strict::UpperCamelIdent>(test_value);
        quoted_typed_ident::<strict::LowerCamelIdent>(test_value);
        quoted_typed_ident::<strict::SnakeIdent>(test_value);
        quoted_typed_ident::<strict::CasedSnakeIdent>(test_value);
        quoted_typed_ident::<strict::UpperSnakeIdent>(test_value);
        quoted_typed_ident::<strict::LowerSnakeIdent>(test_value);

        quoted_typed_ident::<unicode::CamelIdent>(test_value);
        quoted_typed_ident::<unicode::CasedCamelIdent>(test_value);
        quoted_typed_ident::<unicode::UpperCamelIdent>(test_value);
        quoted_typed_ident::<unicode::LowerCamelIdent>(test_value);
        quoted_typed_ident::<unicode::SnakeIdent>(test_value);
        quoted_typed_ident::<unicode::CasedSnakeIdent>(test_value);
        quoted_typed_ident::<unicode::UpperSnakeIdent>(test_value);
        quoted_typed_ident::<unicode::LowerSnakeIdent>(test_value);
    }
}

// -----------------------------------------------------------------------------
#[test]
#[cfg(feature = "quote")]
fn quoted_typed_ident_reserved() {
    for test_value in RESERVED_IDENTIFIERS {
        quoted_typed_ident_raw::<ascii::CamelIdent>(test_value);
        quoted_typed_ident_raw::<ascii::CasedCamelIdent>(test_value);
        quoted_typed_ident_raw::<ascii::UpperCamelIdent>(test_value);
        quoted_typed_ident_raw::<ascii::LowerCamelIdent>(test_value);
        quoted_typed_ident_raw::<ascii::SnakeIdent>(test_value);
        quoted_typed_ident_raw::<ascii::CasedSnakeIdent>(test_value);
        quoted_typed_ident_raw::<ascii::UpperSnakeIdent>(test_value);
        quoted_typed_ident_raw::<ascii::LowerSnakeIdent>(test_value);

        quoted_typed_ident_raw::<strict::CamelIdent>(test_value);
        quoted_typed_ident_raw::<strict::CasedCamelIdent>(test_value);
        quoted_typed_ident_raw::<strict::UpperCamelIdent>(test_value);
        quoted_typed_ident_raw::<strict::LowerCamelIdent>(test_value);
        quoted_typed_ident_raw::<strict::SnakeIdent>(test_value);
        quoted_typed_ident_raw::<strict::CasedSnakeIdent>(test_value);
        quoted_typed_ident_raw::<strict::UpperSnakeIdent>(test_value);
        quoted_typed_ident_raw::<strict::LowerSnakeIdent>(test_value);

        quoted_typed_ident_raw::<unicode::CamelIdent>(test_value);
        quoted_typed_ident_raw::<unicode::CasedCamelIdent>(test_value);
        quoted_typed_ident_raw::<unicode::UpperCamelIdent>(test_value);
        quoted_typed_ident_raw::<unicode::LowerCamelIdent>(test_value);
        quoted_typed_ident_raw::<unicode::SnakeIdent>(test_value);
        quoted_typed_ident_raw::<unicode::CasedSnakeIdent>(test_value);
        quoted_typed_ident_raw::<unicode::UpperSnakeIdent>(test_value);
        quoted_typed_ident_raw::<unicode::LowerSnakeIdent>(test_value);
    }
}

// -----------------------------------------------------------------------------
#[test]
#[cfg(feature = "quote")]
fn quoted_typed_ident_strict() {
    for test_value in STRICT_IDENTIFIERS {
        quoted_typed_ident_raw::<ascii::CamelIdent>(test_value);
        quoted_typed_ident_raw::<ascii::CasedCamelIdent>(test_value);
        quoted_typed_ident_raw::<ascii::UpperCamelIdent>(test_value);
        quoted_typed_ident_raw::<ascii::LowerCamelIdent>(test_value);
        quoted_typed_ident_raw::<ascii::SnakeIdent>(test_value);
        quoted_typed_ident_raw::<ascii::CasedSnakeIdent>(test_value);
        quoted_typed_ident_raw::<ascii::UpperSnakeIdent>(test_value);
        quoted_typed_ident_raw::<ascii::LowerSnakeIdent>(test_value);

        quoted_typed_ident_raw::<strict::CamelIdent>(test_value);
        quoted_typed_ident_raw::<strict::CasedCamelIdent>(test_value);
        quoted_typed_ident_raw::<strict::UpperCamelIdent>(test_value);
        quoted_typed_ident_raw::<strict::LowerCamelIdent>(test_value);
        quoted_typed_ident_raw::<strict::SnakeIdent>(test_value);
        quoted_typed_ident_raw::<strict::CasedSnakeIdent>(test_value);
        quoted_typed_ident_raw::<strict::UpperSnakeIdent>(test_value);
        quoted_typed_ident_raw::<strict::LowerSnakeIdent>(test_value);

        quoted_typed_ident_raw::<unicode::CamelIdent>(test_value);
        quoted_typed_ident_raw::<unicode::CasedCamelIdent>(test_value);
        quoted_typed_ident_raw::<unicode::UpperCamelIdent>(test_value);
        quoted_typed_ident_raw::<unicode::LowerCamelIdent>(test_value);
        quoted_typed_ident_raw::<unicode::SnakeIdent>(test_value);
        quoted_typed_ident_raw::<unicode::CasedSnakeIdent>(test_value);
        quoted_typed_ident_raw::<unicode::UpperSnakeIdent>(test_value);
        quoted_typed_ident_raw::<unicode::LowerSnakeIdent>(test_value);
    }
}

// -----------------------------------------------------------------------------
#[test]
fn to_proc_ident_non_keyword() {
    for test_value in TEST_NON_KEYWORD_IDENTIFIERS {
        to_proc_ident::<ascii::CamelIdent>(test_value);
        to_proc_ident::<ascii::CasedCamelIdent>(test_value);
        to_proc_ident::<ascii::UpperCamelIdent>(test_value);
        to_proc_ident::<ascii::LowerCamelIdent>(test_value);
        to_proc_ident::<ascii::SnakeIdent>(test_value);
        to_proc_ident::<ascii::CasedSnakeIdent>(test_value);
        to_proc_ident::<ascii::UpperSnakeIdent>(test_value);
        to_proc_ident::<ascii::LowerSnakeIdent>(test_value);

        to_proc_ident::<strict::CamelIdent>(test_value);
        to_proc_ident::<strict::CasedCamelIdent>(test_value);
        to_proc_ident::<strict::UpperCamelIdent>(test_value);
        to_proc_ident::<strict::LowerCamelIdent>(test_value);
        to_proc_ident::<strict::SnakeIdent>(test_value);
        to_proc_ident::<strict::CasedSnakeIdent>(test_value);
        to_proc_ident::<strict::UpperSnakeIdent>(test_value);
        to_proc_ident::<strict::LowerSnakeIdent>(test_value);

        to_proc_ident::<unicode::CamelIdent>(test_value);
        to_proc_ident::<unicode::CasedCamelIdent>(test_value);
        to_proc_ident::<unicode::UpperCamelIdent>(test_value);
        to_proc_ident::<unicode::LowerCamelIdent>(test_value);
        to_proc_ident::<unicode::SnakeIdent>(test_value);
        to_proc_ident::<unicode::CasedSnakeIdent>(test_value);
        to_proc_ident::<unicode::UpperSnakeIdent>(test_value);
        to_proc_ident::<unicode::LowerSnakeIdent>(test_value);
    }
}

// -----------------------------------------------------------------------------
#[test]
fn to_proc_ident_reserved() {
    for test_value in RESERVED_IDENTIFIERS {
        to_proc_ident_raw::<ascii::CamelIdent>(test_value);
        to_proc_ident_raw::<ascii::CasedCamelIdent>(test_value);
        to_proc_ident_raw::<ascii::UpperCamelIdent>(test_value);
        to_proc_ident_raw::<ascii::LowerCamelIdent>(test_value);
        to_proc_ident_raw::<ascii::SnakeIdent>(test_value);
        to_proc_ident_raw::<ascii::CasedSnakeIdent>(test_value);
        to_proc_ident_raw::<ascii::UpperSnakeIdent>(test_value);
        to_proc_ident_raw::<ascii::LowerSnakeIdent>(test_value);

        to_proc_ident_raw::<strict::CamelIdent>(test_value);
        to_proc_ident_raw::<strict::CasedCamelIdent>(test_value);
        to_proc_ident_raw::<strict::UpperCamelIdent>(test_value);
        to_proc_ident_raw::<strict::LowerCamelIdent>(test_value);
        to_proc_ident_raw::<strict::SnakeIdent>(test_value);
        to_proc_ident_raw::<strict::CasedSnakeIdent>(test_value);
        to_proc_ident_raw::<strict::UpperSnakeIdent>(test_value);
        to_proc_ident_raw::<strict::LowerSnakeIdent>(test_value);

        to_proc_ident_raw::<unicode::CamelIdent>(test_value);
        to_proc_ident_raw::<unicode::CasedCamelIdent>(test_value);
        to_proc_ident_raw::<unicode::UpperCamelIdent>(test_value);
        to_proc_ident_raw::<unicode::LowerCamelIdent>(test_value);
        to_proc_ident_raw::<unicode::SnakeIdent>(test_value);
        to_proc_ident_raw::<unicode::CasedSnakeIdent>(test_value);
        to_proc_ident_raw::<unicode::UpperSnakeIdent>(test_value);
        to_proc_ident_raw::<unicode::LowerSnakeIdent>(test_value);
    }
}

// -----------------------------------------------------------------------------
#[test]
fn to_proc_ident_strict() {
    for test_value in STRICT_IDENTIFIERS {
        to_proc_ident_raw::<ascii::CamelIdent>(test_value);
        to_proc_ident_raw::<ascii::CasedCamelIdent>(test_value);
        to_proc_ident_raw::<ascii::UpperCamelIdent>(test_value);
        to_proc_ident_raw::<ascii::LowerCamelIdent>(test_value);
        to_proc_ident_raw::<ascii::SnakeIdent>(test_value);
        to_proc_ident_raw::<ascii::CasedSnakeIdent>(test_value);
        to_proc_ident_raw::<ascii::UpperSnakeIdent>(test_value);
        to_proc_ident_raw::<ascii::LowerSnakeIdent>(test_value);

        to_proc_ident_raw::<strict::CamelIdent>(test_value);
        to_proc_ident_raw::<strict::CasedCamelIdent>(test_value);
        to_proc_ident_raw::<strict::UpperCamelIdent>(test_value);
        to_proc_ident_raw::<strict::LowerCamelIdent>(test_value);
        to_proc_ident_raw::<strict::SnakeIdent>(test_value);
        to_proc_ident_raw::<strict::CasedSnakeIdent>(test_value);
        to_proc_ident_raw::<strict::UpperSnakeIdent>(test_value);
        to_proc_ident_raw::<strict::LowerSnakeIdent>(test_value);

        to_proc_ident_raw::<unicode::CamelIdent>(test_value);
        to_proc_ident_raw::<unicode::CasedCamelIdent>(test_value);
        to_proc_ident_raw::<unicode::UpperCamelIdent>(test_value);
        to_proc_ident_raw::<unicode::LowerCamelIdent>(test_value);
        to_proc_ident_raw::<unicode::SnakeIdent>(test_value);
        to_proc_ident_raw::<unicode::CasedSnakeIdent>(test_value);
        to_proc_ident_raw::<unicode::UpperSnakeIdent>(test_value);
        to_proc_ident_raw::<unicode::LowerSnakeIdent>(test_value);
    }
}

// -----------------------------------------------------------------------------
#[test]
fn to_typed_ident_non_keyword() {
    for test_value in TEST_NON_KEYWORD_IDENTIFIERS {
        let proc_ident = proc_macro2::Ident::new(test_value, Span::call_site());
        let typed_ident = proc_ident.to_typed_ident();
        assert_eq!(typed_ident.as_str(), *test_value);

        // Round-Trip
        let round_trip: proc_macro2::Ident = typed_ident.into();
        assert_eq!(round_trip, proc_ident);
    }
}

// -----------------------------------------------------------------------------
#[test]
fn to_typed_ident_reserved() {
    for test_value in RESERVED_IDENTIFIERS {
        if RESERVED_RAW_IDENTIFIERS.contains(test_value) {
            continue;
        }
        let proc_ident = proc_macro2::Ident::new_raw(test_value, Span::call_site());
        let typed_ident = proc_ident.to_typed_ident();
        assert_eq!(typed_ident.as_str(), *test_value);

        // Round-Trip
        let round_trip: proc_macro2::Ident = typed_ident.into();
        assert_eq!(round_trip, proc_ident);
    }
}

// -----------------------------------------------------------------------------
#[test]
fn to_typed_ident_strict() {
    for test_value in STRICT_IDENTIFIERS {
        if RESERVED_RAW_IDENTIFIERS.contains(test_value) {
            continue;
        }
        let proc_ident = proc_macro2::Ident::new_raw(test_value, Span::call_site());
        let typed_ident = proc_ident.to_typed_ident();
        assert_eq!(typed_ident.as_str(), *test_value);

        // Round-Trip
        let round_trip: proc_macro2::Ident = typed_ident.into();
        assert_eq!(round_trip, proc_ident);
    }
}
