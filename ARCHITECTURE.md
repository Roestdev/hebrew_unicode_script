# Introduction

This library contains a number of layered functions.

The first layer contains control of individual Unicode code points as listed
in the Unicode blocks `Hebrew` (HBR) and `Alphabetic Presentation Forms`
(APF). This crate uses the abbreviation **HPF** (Hebrew Presentation Forms)
for the Hebrew subset of the latter block.

Within each **Unicode block** there are a number of collections to be named.
These collections consist of related Unicode code points. There are also a
number of collections of collections — for example, the Hebrew-block point
collection is itself composed of the vowel, semi-vowel and reading-sign
sub-collections.

Within the **Unicode script Hebrew**, there are a number of
[collections](doc/images/architecture.png), which contain items from both the
Unicode block `Hebrew` and the Hebrew presentation forms.

> Note: the relative links in this file (`src/…`, `doc/…`) resolve on GitHub,
> not on docs.rs.

# Crate layout

The layout of the crate is as follows:

- [unicode_block_hbr.rs](src/unicode_block_hbr.rs)

  > Contains all functions for testing individual characters (that are
  > applicable) within the Unicode block: *Hebrew*.

- [hebrew_presentation_forms.rs](src/hebrew_presentation_forms.rs)

  > Contains all functions for testing individual characters (that are
  > applicable) within the Hebrew subset (U+FB1D–U+FB4F) of the Unicode
  > block: *Alphabetic Presentation Forms*.

- [collections.rs](src/collections.rs)

  > Contains all functions related to collections of individual characters or
  > collections of collections.

- [trait_def.rs](src/trait_def.rs)

  > Contains the trait definitions for all functions.

- [trait_impl.rs](src/trait_impl.rs)

  > Contains the trait implementation for all functions.

## Function hierarchy

Each grouping predicate is a plain OR over the predicates one level below it;
the level-4 functions each test exactly one code point. The lists below are
**excerpts** — level 4 alone has around 100 single-codepoint functions.

### Unicode script 'Hebrew' (top level)

``` sh
  - is_script_hbr(c: char) -> bool
  - is_script_hbr_consonant(c: char) -> bool
  - is_script_hbr_point(c: char) -> bool
  - is_script_hbr_point_reading_sign(c: char) -> bool
  - is_script_hbr_ligature(c: char) -> bool
  - is_script_hbr_ligature_yiddish(c: char) -> bool
```
### Examples

| code points (level 4)          | ⊂ | block (level3)            | ⊂ | block (level2)   | ⊂ |script (level1)       |
| ------------------------------ | - | ------------------------- | - | -----------------| - | -------------------- |
| hbr_consonant_alef             | ⊂ | hbr_consonant_normal      | ⊂ | hbr_consonant    | ⊂ | script_hbr_consonant |
| hbr_consonant_final_mem        | ⊂ | hbr_consonant_final       | ⊂ | hbr_consonant    | ⊂ | script_hbr_consonant |
| hpf_consonant_wide_alef        | ⊂ | hpf_consonant_wide        | ⊂ | hpf_consonant    | ⊂ | script_hbr_consonant |
| hbr_point_qubuts               | ⊂ | hbr_point_vowel           | ⊂ | hbr_point        | ⊂ | script_hbr_point     |
| hbr_point_sheva                | ⊂ | hbr_point_semi_vowel      | ⊂ | hbr_point        | ⊂ | script_hbr_point     |
| hbr_point_meteg                | ⊂ | hbr_point_reading_sign    | ⊂ | hbr_point        | ⊂ | script_hbr_point     |
| hpf_point_judeo_spanish_varika | ⊂ | afp_point_reading_sign    |   |                  | ⊂ | script_hbr_point     |
| hbr_point_meteg                | ⊂ | hbr_point_reading_sign    |   |                  | ⊂ | script_hbr_point_reading_sign |
| hpf_point_judeo_spanish_varika | ⊂ | afp_point_reading_sign    |   |                  | ⊂ | script_hbr_point_reading_sign |
| hbr_ligature_yiddish_vav_yod   | ⊂ | is_hbr_ligature_yiddish   |   |                  | ⊂ | script_hbr_ligature |
| hpf_ligature_alef_lamed        | ⊂ | is_hpf_ligature           |   |                  | ⊂ | script_hbr_ligature |
| hbr_ligature_yiddish_vav_yod   | ⊂ | is_hbr_ligature_yiddish   |   |                  | ⊂ | script_hbr_ligature_yiddish |
| hpf_ligature_yiddish_yod_yod_patah |   |                       |   |                  | ⊂ | script_hbr_ligature_yiddish |
