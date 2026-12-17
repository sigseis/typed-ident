Generic string-based operations for typed-ident.

One of the primary features that this crate adds to the Rust ecosystem is the ability to break apart an identifier based on a standard-compliant boundary definition ([Unicode Technical Standard #55](https://www.unicode.org/reports/tr55/#Identifier-Chunks)).

Not all folks looking for this functionality will want the type-safe features that `typed-ident` also offers (e.g. [`UpperCamelIdent`], [`LowerSnakeIdent`], etc). So if all you want is to do operations on a string that is vaguely identifier shaped, you can use these `&str`-based functions instead.

[`LowerSnakeIdent`]: crate::presets::unicode::LowerSnakeIdent
[`UpperCamelIdent`]: crate::presets::unicode::UpperCamelIdent

# Identifier Profile

Strings in this module act as-if they are an [`Ident`] with the following configuration:

- **[`Boundary`]**: [`Standard`] (though, this is configurable)
- **[`Delimiter`]**: [`AsciiFlatLine`]
- **[`Profile`]**: [`Unicode`]

[`AsciiFlatLine`]: crate::syntax::delimiter::AsciiFlatLine
[`Boundary`]: crate::syntax::Boundary
[`Delimiter`]: crate::syntax::Delimiter
[`Ident`]: crate::Ident
[`Profile`]: crate::syntax::Profile
[`Standard`]: crate::syntax::boundary::Standard
[`Unicode`]: crate::syntax::profile::Unicode

The difference between these functions and their `Ident` counterparts is just that the format is not *actually* validated. As such, invalid characters can be passed through these functions.

# What About Out-of-Profile Characters (Like Whitespace)?

Since these functions bypass validation, all characters are treated as-if they were valid.

However, functions like [`trim_decorative_delims`] and any canonical-form conversion/formatting operation have checks to ensue they don't leave "invalid" characters at the front of the string.

Functions that trim decorative delimiters will act as-though the invalid character is in-profile, but not allowed at the start of an identifier.

```rust
assert_eq!(typed_ident::str::trim_decorative_delims("__ __"), "_ ");
assert_eq!(typed_ident::str::trim_leading_decorative_delims("__ __"), "_ __");
assert_eq!(typed_ident::str::trim_trailing_decorative_delims("__ __"), "__ ");
```

Functions that iterate over segments of an identifier, will treat invalid characters as-though they were valid. But, regardless of the function, it will *always* introduce a boundary split point on a transition to/from invalid characters.

```rust
# use typed_ident::Segment;
// Forward example:
let mut segments = typed_ident::str::segments("  Some sentence here.");
assert_eq!(segments.next(), Some(Segment::Chunk("  ")));
assert_eq!(segments.next(), Some(Segment::Chunk("Some")));
assert_eq!(segments.next(), Some(Segment::Chunk(" ")));
assert_eq!(segments.next(), Some(Segment::Chunk("sentence")));
assert_eq!(segments.next(), Some(Segment::Chunk(" ")));
assert_eq!(segments.next(), Some(Segment::Chunk("here")));
assert_eq!(segments.next(), Some(Segment::Chunk(".")));
assert_eq!(segments.next(), None);

// Reverse example:
let mut segments = typed_ident::str::segments("  Some sentence here.");
assert_eq!(segments.next_back(), Some(Segment::Chunk(".")));
assert_eq!(segments.next_back(), Some(Segment::Chunk("here")));
assert_eq!(segments.next_back(), Some(Segment::Chunk(" ")));
assert_eq!(segments.next_back(), Some(Segment::Chunk("sentence")));
assert_eq!(segments.next_back(), Some(Segment::Chunk(" ")));
assert_eq!(segments.next_back(), Some(Segment::Chunk("Some")));
assert_eq!(segments.next_back(), Some(Segment::Chunk("  ")));
assert_eq!(segments.next_back(), None);
```

Functions for formatting (and conversion), will treat invalid characters as a part of the string it cannot handle, so it chunks past it (the format operation runs over all separate valid chunks of the string).

```rust
assert_eq!(
    typed_ident::str::convert::to_lower_camel(" OneIdent  another_ident  Even-Another "),
    " oneIdent  anotherIdent  evenAnother ",
);
assert_eq!(
    typed_ident::str::convert::to_upper_kebab(" OneIdent  another_ident  Even-Another "),
    " ONE-IDENT  ANOTHER-IDENT  EVEN-ANOTHER ",
);
```

This can be used to (for example) reformat a colon-delimited list of identifiers.

```rust
assert_eq!(
    typed_ident::str::convert::to_lower_snake("ATypeName:AnotherType:OtherType"),
    "a_type_name:another_type:other_type",
);
```

# Configuring a Boundary

Not all functions react to `Boundary` information.

The functions that do depend on `Boundary` will have alternate forms of each of the functions that will accept a templated boundary implementation. These functions will be named with a common suffix, `_with`.

For example, [`words`] is a function that depends on your boundary implementation.

```rust
// Using the default configuration (`Standard`):
let mut words = typed_ident::str::words("Aes256Key");
assert_eq!(words.next(), Some("Aes256"));
assert_eq!(words.next(), Some("Key"));
assert_eq!(words.next(), None);

// Using a specialized configuration (`AllBoundaries`):
use typed_ident::syntax::boundary::Standard;
use typed_ident::syntax::boundary::options::AllBoundaries;
let mut words = typed_ident::str::words_with::<Standard<AllBoundaries>>("Aes256Key");
assert_eq!(words.next(), Some("Aes"));
assert_eq!(words.next(), Some("256"));
assert_eq!(words.next(), Some("Key"));
assert_eq!(words.next(), None);
```
