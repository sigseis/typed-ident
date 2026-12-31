<div align="center">
    <a href="https://crates.io/crates/typed-ident"><img src="https://img.shields.io/crates/v/typed-ident.svg" alt="crates.io"></a>
    <a href="https://crates.io/crates/typed-ident"><img src="https://img.shields.io/crates/d/typed-ident.svg" alt="Downloads"></a>
    <a href="https://github.com/sigseis/typed-ident/blob/main/CHANGELOG.md"><img src="https://img.shields.io/badge/changelog-view-blue" alt="Changelog"></a>
    <a href="https://docs.rs/typed-ident"><img src="https://docs.rs/typed-ident/badge.svg" alt="docs.rs"></a>
    <a href="https://deps.rs/crate/typed-ident/latest"><img src="https://deps.rs/crate/typed-ident/latest/status.svg" alt="deps.rs"></a>
</div>

# typed-ident

**A Rust crate for type-safe identifier validation, inspection, mutation, and case conversion.**

Configurable to satisfy Unicode standards for identifier formats and boundaries ([#31](https://www.unicode.org/reports/tr31/), [#55](https://www.unicode.org/reports/tr55/#Identifier-Chunks)).

<div class="warning">

**Alpha Software:** This crate is currently in alpha. Until the crate enters beta, it has no stability promise and may contain breaking changes with every update.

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
```

Once constructed, identifiers can be inspected, converted, and mutated through
their methods while preserving the type's validity guarantees. See the
[full documentation](https://docs.rs/typed-ident) for more information.

If the provided presets do not match your requirements, you can
[define your own syntax](https://docs.rs/typed-ident/latest/typed_ident/syntax/index.html).

## Examples

Click the following collapsed sections to explore some simple examples.

<details>
<summary><strong>How to modify or build an <code>Ident</code>.</strong> <em>(requires: <code>alloc</code>)</em></summary>
<hr>

Modification ensures the identifier still satisfies the invariants of the format and casing.

```rust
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
```

</details>

<details>
<summary><strong>How to interop with <code>proc-macro2</code>.</strong> <em>(requires: <code>proc-macro</code>)</em></summary>
<hr>

`proc-macro2` identifiers cannot easily be inspected or manipulated. So you can convert to a `typed-ident` identifier for complex logic.

```rust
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
```

If you only need format conversion, you can use the conversion traits directly.

```rust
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
```

</details>

<details>
<summary><strong>How <code>Ident</code>s can be serialized/deserialized.</strong> <em>(requires: <code>serde</code>)</em></summary>
<hr>

We support borrowed (`&Ident`), owned (`Box<Ident>`), and mixed-ownership (`Cow<'_, Ident>`) serialization and deserialization.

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
```

</details>

<details>
<summary><strong>How to use <code>Ident</code> functionality on a <code>&str</code>.</strong> <em>(requires: <code>unicode</code>)</em></summary>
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
| ------------ | ----------------------------------------------------------------- |
| `alloc`      | Allows you to allocate, own, modify, and build identifiers.       |
| `proc-macro` | Allows you to easily interop with `proc_macro2` identifiers.      |
| `quote`      | Allows `typed-ident` identifiers to be quoted.                    |
| `serde`      | Allows any type from `typed-ident` to be serialized/deserialized. |
| `unicode`    | Allows access to unicode identifiers. _(enabled by default)_      |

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

## License

Licensed under either the **Apache License, Version 2.0** or **MIT license**, at your option.
