//! Classification helpers for the Hebrew script: every character of the
//! Hebrew block (U+0590 .. U+05FF) and the Hebrew presentation forms
//! (U+FB1D .. U+FB4F), exposed both as free functions and as a trait on `char`.
//!
//! The crate is *no_std* (except under *cfg(test)*), allocation-free, and
//! keeps its own character tables in plain source, so it can be used in
//! embedded and WASM builds as well as ordinary binaries.
//!
//! # Two character sets, kept apart
//!
//! Hebrew text can reach you in two encodings that look alike but are not
//! interchangeable:
//!
//! The crate deals with two Unicode constructs:
//!
//! - the **Hebrew block**, U+0590 .. U+05FF: the ordinary letters, points
//!   (niqqud), cantillation accents, marks, punctuation and Yiddish
//!   ligatures. This is what normalised, modern Hebrew text uses.
//!   **Note!**
//!   A few codepoints in that span are **unassigned**
//!   (as of Unicode 18.0): U+0590, U+05CA .. U+05CF, U+05EB .. U+05EE and
//!   U+05F5 .. U+05FF — 22 of the block's 112 slots; the remaining 90 are
//!   assigned.
//!
//! - the **Hebrew Presentation Forms**, U+FB1D .. U+FB4F: a subset of the
//!   Alphabetic Presentation Forms block (U+FB00 .. U+FB4F). These are
//!   legacy compatibility characters produced by precomposed glyph shapes —
//!   shin/sin with their dots, letters with dagesh or rafe, wide letter
//!   variants, and the alef–lamed ligature.
//!   **Note!**
//!   A few codepoints in that span are **unassigned**:
//!   U+FB37, U+FB3D, U+FB3F, U+FB42 and U+FB45.
//!
//! # Presentation forms are not their base letters
//!
//! The wide forms (U+FB21 .. U+FB28) and the alternative plus sign
//! (U+FB29) are **glyph variants only**: they carry no decomposition
//! mapping and are not canonically equal to the letters they resemble.
//!
//! Likewise U+FB1D .. U+FB4E are compatibility characters, not distinct
//! Hebrew letters. Do not treat them as equal to their nominal base
//! letters when comparing, indexing or hashing text; normalise first
//! (for example with [unicode-normalization](https://docs.rs/unicode-normalization/0.1.26/unicode_normalization/)) and then classify.
//!
//! The **is_script_hbr** predicates answer "does this codepoint belong to
//! the Hebrew script?", so they return `true` for presentation forms too.
//!
//! The **is_hbr** predicates are narrower and covers the Hebrew block only,
//! which is why *is_script_hbr_consonant('\u{FB20}')* is true while
//! *is_hbr_consonant('\u{FB20}')* is false.
//!
//! The **is_hpf** predicates are narrower and covers the Hebrew Presentation Forms only,
//! which is why *is_script_hbr_consonant('\u{05D0}')* is true while
//! *is_hpf_consonant('\u{05D0}')* is false.
//!
//! # Three ways to ask
//!
//! - **Free functions** — [`is_script_hbr`], [`is_hbr_consonant`],
//!   [`is_hpf_ligature`], and their many single-codepoint siblings, e.g.
//!   [`is_hbr_consonant_alef`].
//!   Good for *char* values and for use in *const*-like contexts and combinators.
//!
//! - **The [`HebrewUnicodeScript`] trait** — the same predicates as methods
//!   on *char*, so *c.is_hbr_consonant()* reads naturally inside loops and
//!   iterators.
//!
//! - **Metadata** — [`unicode_version`], [`unicode_version_info`] and the
//!   [`HEBREW_BLOCK`] / [`HEBREW_PRESENTATION_FORMS`] slices, for callers
//!   that need to validate a codepoint range or report the Unicode
//!   baseline the tables were checked against.
//!
//! Classification is deliberately flat: each concrete predicate answers
//! about one codepoint, and the grouping predicates (`is_hbr_point`,
//! `is_hbr_accent`, `is_script_hbr_consonant`, …) are plain disjunctions
//! of them. There are no lookup tables and no regular expressions, so
//! behaviour is identical in every build.
//!
//! # Example
//!
//! ```rust
//! use hebrew_unicode_script::{
//!     is_hbr_consonant, is_script_hbr, is_script_hbr_consonant,
//!     HebrewUnicodeScript,
//! };
//!
//! // Ordinary Hebrew letters live in the Hebrew block.
//! assert!(is_script_hbr('ל'));
//! assert!(is_hbr_consonant('ך'));
//!
//! // The same predicates are available as methods.
//! assert!('ל'.is_script_hbr());
//! assert!('ך'.is_hbr_consonant_final());
//!
//! // Presentation forms are Hebrew script, but not Hebrew-block consonants.
//! assert!(is_script_hbr('\u{FB20}'));
//! assert!(is_script_hbr_consonant('\u{FB20}'));
//! assert!(!is_hbr_consonant('\u{FB20}'));
//!
//! // Non-Hebrew text is rejected everywhere.
//! assert!(!is_script_hbr('a'));
//! ```
//!
//! # Unicode version
//!
//! The tables and range constants are validated against Unicode 18.0; see
//! [`unicode_version_info`] for the block name, span and release date.
//! Unicode 18.0 added U+05C8 (HEBREW POINT SHEVA NA MUDGASH) and U+05C9
//! (HEBREW POINT DAGESH HAZAQ MUDGASH) to the block's assigned set; they
//! lie inside [`HEBREW_BLOCK`] and have their own predicates
//! ([`is_hbr_point_sheva_na_mudgash`],
//! [`is_hbr_point_dagesh_hazaq_mudgash`]), but they are not cantillation
//! accents.
//!
//! The cantillation marks themselves (U+0591 .. U+05AF) have been stable for
//! decades, so the version string is a statement about this crate's
//! testing baseline, not a minimum requirement for consumers.
//!
//! # Naming
//!
//! - `hbr` — the Hebrew block.
//! - `hpf` — Hebrew presentation forms
//! - `point` — niqqud and reading signs
//! - `accent` — the cantillation marks

#![deny(missing_docs)]
// the whole crate is no-std, but test is not
#![cfg_attr(not(test), no_std)]
// include README.md with additional tests
#![cfg_attr(doctest, doc = include_str!("../README.md"))]

// contains all function API's
mod collections;
mod hebrew_presentation_forms;
mod unicode_block_hbr;

// re-export
pub use self::collections::hebrew_presentation_forms::*;
pub use self::collections::unicode_block_hebrew::*;
pub use self::collections::unicode_script_hebrew::*;

pub use self::unicode_block_hbr::hebrew_accent::*;
pub use self::unicode_block_hbr::hebrew_consonant::*;
pub use self::unicode_block_hbr::hebrew_ligature::*;
pub use self::unicode_block_hbr::hebrew_mark::*;
pub use self::unicode_block_hbr::hebrew_other::*;
pub use self::unicode_block_hbr::hebrew_point::*;
pub use self::unicode_block_hbr::hebrew_punctuation::*;

pub use self::hebrew_presentation_forms::hpf_consonant_alternative::*;
pub use self::hebrew_presentation_forms::hpf_consonant_wide::*;
pub use self::hebrew_presentation_forms::hpf_consonant_with_vowel::*;
pub use self::hebrew_presentation_forms::hpf_ligature::*;
pub use self::hebrew_presentation_forms::hpf_point::*;
pub use self::hebrew_presentation_forms::hpf_sign::*;

// contains the trait API
mod trait_def;
mod trait_impl;
// re-export
pub use self::trait_def::HebrewUnicodeScript;

// contains Unicode block facts and version metadata
mod version;

// re-export — scoped, so downstream `use hebrew_unicode_script::*` can't
// collide with anything the version module adds later
pub use self::version::{
    unicode_version, unicode_version_info, Block, BlockSubset, CodepointRange, UnicodeBlockSlice,
    UnicodeVersionInfo, HEBREW_BLOCK, HEBREW_PRESENTATION_FORMS, UNICODE_REFERENCE,
    UNICODE_VERSION, UNICODE_VERSION_TUPLE,
};
