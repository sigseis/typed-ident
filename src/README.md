# Overview

**A Rust crate for type-safe identifier validation, inspection, and mutation.**

Configurable to satisfy Unicode standards for identifier formats and boundaries ([#31](https://www.unicode.org/reports/tr31/), [#55](https://www.unicode.org/reports/tr55/#Identifier-Chunks)).

<div class="warning">

**Alpha Software:** This crate is currently in alpha. Until the crate enters beta, the crate has no stability promise and may contain breaking changes with every update.

</div>

## Usage

Typed identifiers are easily constructed through
[predefined identifier presets](https://docs.rs/typed-ident/latest/typed_ident/presets/index.html). You can choose the preset that matches the syntax you want to enforce.

```rust
use typed_ident::fmt::AsLowerSnake;
use typed_ident::presets::unicode::*;

// Validate the format of input to see that it matches expectations.
let upper_camel = UpperCamelIdent::new("HTTPServer")?;

// Inspect all of the delimiters and words of the identifier.
println!("identifier segments:");
for segment in upper_camel.segments() {
    println!("- {segment:?}"); // [Chunk("HTTP"), Chunk("Server")]
}

// Interpret as a different displayable format ("http_server").
// (This simply reformats for display purposes, no allocation.)
println!("as lower_snake: {}", upper_camel.as_lower_snake());

// Zero-cost cast to any format that represents a superset.
// (This does not do any work, so it's basically a type cast.)
let cased_camel: &CasedCamelIdent = upper_camel.cast();
let mixed_camel: &CamelIdent = upper_camel.cast();
# Ok::<(), typed_ident::Error>(())
```

Once constructed, identifiers can be inspected, converted, and mutated through
their methods while preserving the type's validity guarantees. See the
[full documentation](https://docs.rs/typed-ident) for more information.

If the provided presets do not match your requirements, you can
[define your own syntax](https://docs.rs/typed-ident/latest/typed_ident/syntax/index.html).

## Examples

This crate aims to implement anything you could need relating to programming identifiers.

<details>
<summary><strong>Click to see how to modify or build an <code>Ident</code>.</strong> <em>(requires feature: <code>alloc</code>)</em></summary>
<hr>

Modification ensures the identifier still satisfies the invariants of the format and casing.

```rust
# use typed_ident::presets::unicode::*;
use typed_ident::convert::ToLowerKebab;
let upper_camel = UpperCamelIdent::new("HTTPServer")?;

// Convert to a different identifier preset format.
let lower_kebab: String = upper_camel.to_lower_kebab()?;
assert_eq!(lower_kebab, "http-server");

// The conversion result adapts to the target variable.
let lower_kebab: Box<LowerKebabIdent> = upper_camel.to_lower_kebab()?;
assert_eq!(lower_kebab, "http-server");

// Attach a new word to the end of an identifier.
let lower_kebab_joined = lower_kebab.join("context")?;
assert_eq!(lower_kebab_joined, "http-server-context");

// Decorate an identifier with some affixed strings.
let decorated = upper_camel.with_circumfix("__", "__")?;
assert_eq!(decorated, "__HTTPServer__");
# Ok::<(), typed_ident::Error>(())
```

You can build identifiers from fragments dynamically, again checking format and casing.

```rust
use typed_ident::presets::unicode::lower_snake::*;
let mut custom_ident = LowerSnakeFragmentBuf::new();

// Try attaching words to the identifier (checking format).
// "" -> "my" -> "my_custom" -> "my_custom_ident"
custom_ident.push_bounded("my")?;
custom_ident.push_bounded("custom")?;
custom_ident.push_bounded("ident")?;
assert_eq!(custom_ident, "my_custom_ident");

// Then, you can convert back to an ident.
// (Checking if the final fragment can be an identifier.)
let custom_ident = custom_ident.into_boxed_ident()?;
# Ok::<(), typed_ident::Error>(())
```
</details>

<details>
<summary><strong>Click to see how to interop with <code>proc-macro2</code>.</strong> <em>(requires feature: <code>proc-macro</code>)</em></summary>
<hr>

`proc-macro2` identifiers cannot easily be inspected or manipulated. So you can convert to a `typed-ident` identifier for complex logic.

```rust
# use proc_macro2::Span;
# use crate::typed_ident::fmt::AsUpperSnake;
# use crate::typed_ident::convert::ToLowerSnake;
use typed_ident::{Spanned, ToProcIdent, ToTypedIdent};
use typed_ident::presets::unicode::*;

// Our initial ident; usually gotten from some token input.
let original_ident = proc_macro2::Ident::new(
    "__3WordIdent__",
    Span::call_site(),
);

// You can easily convert to a typed-ident types!
// Either to a default ident configuration or a specific one.
let default_config: Spanned<CamelIdent> = original_ident.to_typed_ident();
let specific_config: Spanned<UpperCamelIdent> = original_ident.try_into()?;

// After you have your typed-ident, you can use it like normal.
let ident = specific_config;
assert_eq!(
    ident.words().type_erased().collect::<Vec<_>>(),
    ["3", "Word", "Ident"],
);
assert_eq!(
    ident.trim_decorative_delims().label(),
    "_3WordIdent", // Note: Doesn't trim required _
);
assert_eq!(
    ident.to_lower_snake_decorated::<String>()?,
    "__3_word_ident__", // Note: Keeps "decorative" delims.
);
println!(
    "snake: {}", // Result: "snake: _3_WORD_IDENT"
    ident.label().as_upper_snake(),
);

// The span and rawness follow the `Spanned` identifier.
assert_eq!(
    proc_macro2::Ident::new("a", Span::call_site()).to_typed_ident().is_raw(),
    false,
);
assert_eq!(
    proc_macro2::Ident::new_raw("a", Span::mixed_site()).to_typed_ident().is_raw(),
    true,
);

// When you're done, you can either `quote!` it or convert back.
// (Note: `quote!` requires an additional feature: `quote`)
let trimmed = ident.trim_decorative_delims();
let quoted = quote::quote!(#trimmed); // _3WordIdent
let converted_back = ident.to_proc_ident();
# Ok::<(), typed_ident::Error>(())
```

If you only need format conversion, you can use the conversion traits directly.

```rust
# use proc_macro2::Span;
use crate::typed_ident::convert::ToLowerSnake;
use typed_ident::presets::unicode::*;

// Our initial ident; usually gotten from some token input.
let original_ident = proc_macro2::Ident::new(
    "__3WordIdent__",
    Span::call_site(),
);

// Simple as:
let converted_ident: proc_macro2::Ident =
    original_ident.to_lower_snake_decorated()?;
assert_eq!(converted_ident.to_string(), "__3_word_ident__");
# Ok::<(), typed_ident::Error>(())
```

</details>

<details>
<summary><strong>Click to see how <code>Ident</code>s can be serialized/deserialized.</strong> <em>(requires feature: <code>serde</code>)</em></summary>
<hr>

We support both borrowed (`&Ident`), owned (`Box<Ident>`), and mixed (`Cow<'_, Ident>`).

```rust
use serde::{Deserialize, Serialize};
use typed_ident::presets::unicode::*;

// Say you have a schema that you want to enforce.
// You can use specific types for format/case restrictions.
#[derive(Debug, Deserialize, PartialEq, Serialize)]
pub struct Schema {
    ident: Box<LowerSnakeIdent>,
    ty: Box<UpperCamelIdent>,
}

// Then, if you have some schema data you've constructed,
// you can serialize and deserialize them using serde!
let example = Schema {
    ident: LowerSnakeIdent::new_boxed("field_name")?,
    ty: UpperCamelIdent::new_boxed("TypeName")?,
};
let serialized = serde_json::to_string(&example)?;
assert_eq!(serialized, r#"{"ident":"field_name","ty":"TypeName"}"#);
let deserialized = serde_json::from_str(&serialized)?;
assert_eq!(example, deserialized);
# Ok::<(), Box<dyn std::error::Error>>(())
```
</details>

<details>
<summary><strong>Click to see how to use <code>Ident</code> functionality <em>without</em> strong types.</strong> <em>(requires feature: <code>unicode</code>)</em></summary>
<hr>

The "typed" part of `typed-ident` is where identifier format and casing validation lives.

This can be a pain, because you may want the formatting or inspection operations, but may not want to deal with the type-safe layer. (Maybe you just have a single string to operate on.)

There's a special module just for this! It wraps the type-safe `Ident`s, and exposes a simpler `str` interface (taking some documented actions when running into invalid characters).

```rust
assert_eq!(
    typed_ident::str::words("__3WordIdent__").collect::<Vec<_>>(),
    ["3", "Word", "Ident"],
);
assert_eq!(
    typed_ident::str::trim_decorative_delims("__3WordIdent__"),
    "_3WordIdent",
);
assert_eq!(
    typed_ident::str::convert::to_lower_snake_decorated("__3WordIdent__"),
    "__3_word_ident__",
);
println!(
    "kebab: {}", // Result: "kebab: 3-WORD-IDENT"
    typed_ident::str::fmt::as_upper_kebab("__3WordIdent__"),
);
```
</details>

## Features

| **Name**     | **Description**                                                   |
|--------------|-------------------------------------------------------------------|
| `alloc`      | Allows you to allocate, own, modify, and build identifiers.       |
| `proc-macro` | Allows you to easily interop with `proc_macro2` identifiers.      |
| `quote`      | Allows `typed-ident` identifiers to be quoted.                    |
| `serde`      | Allows any type from `typed-ident` to be serialized/deserialized. |
| `unicode`    | Allows access to unicode identifiers. *(enabled by default)*      |

## When to Use

`typed-ident` is intended for use with programming identifiers that must obey a defined syntax.

Use it when you need to:

- Check that an input is a valid identifier
- Distinguish between different identifier casing conventions at the type level
- Inspect identifier boundaries, delimiters, or segments
- Convert between different identifier casing conventions while preserving identifier semantics
- Safely build or modify identifiers without accidentally producing invalid values

Typical use cases include:

- Programming language implementations
- Procedural macros and code generation
- Compiler, formatter, or linter tooling
- Schema, API, or serialization code that generates fields, types, or methods
- Refactoring and rename tools

For ordinary string conversion, use a general-purpose crate such as [`convert_case`](https://crates.io/crates/convert_case/).

# Crate Details

## Main Types

The presets are type aliases to more complex generic types provided by this crate.

| **Type**        | **Brief Description**                                                            |
|-----------------|----------------------------------------------------------------------------------|
| [`Ident`]       | An immutable, syntax-validated UTF-8 string slice representing an identifier.    |
| [`Fragment`]    | An immutable slice of an identifier, which itself may not be an identifier.      |
| [`FragmentBuf`] | A mutable, owned buffer for constructing or modifying fragments and identifiers. |
| [`Chunk`]       | An immutable slice of a [`Fragment`] which contains no delimiters.               |
| [`Segment`]     | A single chunk or delimiter from an [`Ident`] or [`Fragment`].                   |

> **HINT:** You almost always want to start with an `Ident`, usually through some predefined identifier [`presets`].

There is no `IdentBuf` type. Since you can clear a buffer, and since an empty string is not a valid identifier, it's too easy for mutable buffers to form invalid identifiers. You should use `FragmentBuf` to build an identifier from nothing, and use one of its helper functions to fallibly convert to an `Ident` of some form.

For an owned, dynamically-produced `Ident`; use `Box<Ident>` (requires "alloc" feature).

- [`Ident::to_boxed_ident`] to construct a boxed identifier from an immutable identifier reference
- [`Ident::new_boxed`] to fallibly construct a boxed identifier from a plain string buffer
- [`FragmentBuf::into_boxed_ident`] to fallibly construct a boxed identifier from a fragment buffer

[`Chunk`]: crate::Chunk
[`Fragment`]: crate::Fragment
[`FragmentBuf`]: crate::FragmentBuf
[`FragmentBuf::into_boxed_ident`]: crate::FragmentBuf::into_boxed_ident
[`Ident`]: crate::Ident
[`Ident::new_boxed`]: crate::Ident::new_boxed
[`Ident::to_boxed_ident`]: crate::Ident::to_boxed_ident
[`Segment`]: crate::Segment

## Identifier Parts

Identifiers can be loosely defined as having the following parts:

- **Chunks** which are the parts of the identifier which satisfy some character profile.
- **Delimiters** which are additional valid characters that force separation between chunks.
- **Words** which are the largest subslices of a chunk that contain no obvious boundaries.

**Example:**

```text
                 Chunk    Chunk
                ___|___   __|__
               /       \ /     \
Identifier -> "SQLServer_context"
               \_/\____/|\_____/
                |    |  |   |
              Word Word |  Word
                        |
                    Delimiter
```

## Boundary Definition

**A boundary says how a single chunk should break into words.**

Boundaries are used in types like [`CamelIdent`] and [`HybridIdent`], which prefer using casing to separate words instead of solely relying on delimiters (in comparison to [`KebabIdent`] and [`SnakeIdent`]).

This crate provides a configurable [`Standard`] implementation with defaults based on [Unicode Technical Standard #55](https://www.unicode.org/reports/tr55/#Identifier-Chunks). The provided implementation can be configured if you disagree with the defaults.

See the [`boundary`] module documentation for information on configuring the provided boundary implementation, or how to create your own boundary implementation.

[`CamelIdent`]: crate::presets::unicode::CamelIdent
[`HybridIdent`]: crate::presets::unicode::HybridIdent
[`KebabIdent`]: crate::presets::unicode::KebabIdent
[`SnakeIdent`]: crate::presets::unicode::SnakeIdent
[`Standard`]: crate::syntax::boundary::Standard
[`boundary`]: crate::syntax::boundary

## Delimiter Types

**Delimiters are special characters that *force* word separation.**

You don't always need to be aware of these types, just know that they are ways to configure identifiers to say what a valid syntax may be. For most presets, the types [`LowLine`] (`_`) and [`HyphenMinus`] (`-`) are used.

It is possible to say an identifier allows no valid delimiter ([`NotDelimited`]), but it is of the opinion of the author of this crate that you avoid that unless dealing with some already set syntax. Having a special character which is able to force word separation in otherwise ambiguous cases is very important.

See the [`delimiter`] module documentation for information for more provided delimiter types, or how to create your own delimiter types.

[`HyphenMinus`]: crate::syntax::delimiter::HyphenMinus
[`LowLine`]: crate::syntax::delimiter::LowLine
[`NotDelimited`]: crate::syntax::delimiter::NotDelimited
[`delimiter`]: crate::syntax::delimiter

## Character Profiles

**Character profiles define the set of characters that are valid within a chunk.**

This crate provides a predefined [`Unicode`] character profile based on [Unicode Standard Annex #31](http://www.unicode.org/reports/tr31/). It also provides an [`Ascii`] profile that restrict the Unicode profile to only ASCII characters.

A character profile on its own is not enough to define a valid identifier syntax, it needs to be adapted by a case adapter to limit the character profile to a subset of characters based on casing rules. The [`Mixed`] case adapter says not to limit by casing at all, but other adapters (like [`Lower`] or [`Upper`]) will limit the valid characters by their casing as named.

See the [`profile`] module documentation for other provided case profiles, or how to create your own case and character profiles.

[`Ascii`]: crate::syntax::profile::chars::Ascii
[`Lower`]: crate::syntax::profile::case::Lower
[`Mixed`]: crate::syntax::profile::case::Mixed
[`Unicode`]: crate::syntax::profile::chars::Unicode
[`Upper`]: crate::syntax::profile::case::Upper
[`profile`]: crate::syntax::profile

## Normalization

This crate *does not* provide utilities for [Unicode normalization](https://www.unicode.org/faq/normalization.html).

Normalization is optional, but it can be useful to normalize text before processing them as identifiers, especially if the input is from some text that you or the rust compiler has no control over (like user provided text from a command-line tool, for instance).

A brief explanation of the different forms is provided for those who are unfamiliar with it.

**NFC Normalized** *(for storage and general use)*

NFC composes canonically equivalent sequences into a standard canonical form. It is commonly useful for storing and comparing text when canonical equivalence should be treated as equality. It *does not* resolve case differences, compatibility equivalences, or visually confusable characters.

For example, NFC would map `CaféPatron` to `CaféPatron` - these appear identical, but are different on a binary level (and thus would not satisfy an equality check).

**NFKC Normalized** *(for compatibility normalization)*

NFKC converts text to a canonical form while also removing compatibility distinctions. Because this can discard distinctions that may matter, it should be used only when compatibility equivalence is desired. For caseless, compatibility-insensitive matching, use Unicode’s `NFKC_Casefold` operation, preferably through a library API that implements it directly.

For example, NFKC would map `Magic⑧Ball` to `Magic8Ball` - this demonstrates the obvious visual lossiness.
