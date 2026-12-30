//! Hebrew Presentation Forms (U+FB1D–U+FB4F).
//!
//! These are part of the Alphabetic Presentation Forms block (U+FB00–U+FB4F).
//!
//! Unicode Version 18.0
//!
//! Hebrew Presentation Forms split by role:
//!
//! | Submodule                    | Codepoints |
//! |------------------------------|------------|
//! |[`hpf_consonant_with_vowel`]  |(U+FB1D, U+FB2A .. U+FB4E combos)|
//! |[`hpf_consonant_wide`]        |(U+FB21 .. U+FB28)|
//! |[`hpf_consonant_alternative`] |U+FB20|
//! |[`hpf_ligature`]              |(U+FB1F, U+FB4F)|
//! |[`hpf_point`]                 |U+FB1E|
//! |[`hpf_sign`]                  |U+FB29)|
//!
//! Each predicate checks a single scalar value.
//!
//! **Note!**
//! The following codepoints are **unassigned**:
//! U+FB37, FB3D, FB3F, FB42, FB45

/// contains all consonants that are indicated as **wide**
pub mod hpf_consonant_wide {
    /// Checks if the given character is an HPF consonant: wide alef.
    ///
    /// # Example
    /// ```
    /// use hebrew_unicode_script::is_hpf_consonant_wide_alef;
    ///
    /// let consonant = 'ﬡ';
    /// assert!(is_hpf_consonant_wide_alef(consonant));
    /// ```
    pub fn is_hpf_consonant_wide_alef(c: char) -> bool {
        // U+FB21
        matches!(c, '\u{FB21}')
    }
    /// Checks if the given character is an HPF consonant: wide dalet.
    ///
    /// # Example
    /// ```
    /// use hebrew_unicode_script::is_hpf_consonant_wide_dalet;
    ///
    /// let consonant = 'ﬢ';
    /// assert!(is_hpf_consonant_wide_dalet(consonant));
    /// ```
    pub fn is_hpf_consonant_wide_dalet(c: char) -> bool {
        // U+FB22
        matches!(c, '\u{FB22}')
    }
    /// Checks if the given character is an HPF consonant: wide he.
    ///
    /// # Example
    /// ```
    /// use hebrew_unicode_script::is_hpf_consonant_wide_he;
    ///
    /// let consonant = 'ﬣ';
    /// assert!(is_hpf_consonant_wide_he(consonant));
    /// ```
    pub fn is_hpf_consonant_wide_he(c: char) -> bool {
        // U+FB23
        matches!(c, '\u{FB23}')
    }
    /// Checks if the given character is an HPF consonant: wide kaf.
    ///
    /// # Example
    /// ```
    /// use hebrew_unicode_script::is_hpf_consonant_wide_kaf;
    ///
    /// let consonant = 'ﬤ';
    /// assert!(is_hpf_consonant_wide_kaf(consonant));
    /// ```
    pub fn is_hpf_consonant_wide_kaf(c: char) -> bool {
        // U+FB24
        matches!(c, '\u{FB24}')
    }
    /// Checks if the given character is an HPF consonant: wide lamed.
    ///
    /// # Example
    /// ```
    /// use hebrew_unicode_script::is_hpf_consonant_wide_lamed;
    ///
    /// let consonant = 'ﬥ';
    /// assert!(is_hpf_consonant_wide_lamed(consonant));
    /// ```
    pub fn is_hpf_consonant_wide_lamed(c: char) -> bool {
        // U+FB25
        matches!(c, '\u{FB25}')
    }
    /// Checks if the given character is an HPF consonant wide: final-mem.
    ///
    /// # Example
    /// ```
    /// use hebrew_unicode_script::is_hpf_consonant_wide_final_mem;
    ///
    /// let consonant = 'ﬦ';
    /// assert!(is_hpf_consonant_wide_final_mem(consonant));
    /// ```
    pub fn is_hpf_consonant_wide_final_mem(c: char) -> bool {
        // U+FB26
        matches!(c, '\u{FB26}')
    }
    /// Checks if the given character is an HPF consonant: wide resh.
    ///
    /// # Example
    /// ```
    /// use hebrew_unicode_script::is_hpf_consonant_wide_resh;
    ///
    /// let consonant = 'ﬧ';
    /// assert!(is_hpf_consonant_wide_resh(consonant));
    /// ```
    pub fn is_hpf_consonant_wide_resh(c: char) -> bool {
        // U+FB27
        matches!(c, '\u{FB27}')
    }
    /// Checks if the given character is an HPF consonant: wide tav.
    ///
    /// # Example
    /// ```
    /// use hebrew_unicode_script::is_hpf_consonant_wide_tav;
    ///
    /// let consonant = 'ﬨ';
    /// assert!(is_hpf_consonant_wide_tav(consonant));
    /// ```
    pub fn is_hpf_consonant_wide_tav(c: char) -> bool {
        // U+FB28
        matches!(c, '\u{FB28}')
    }
}

/// contains all consonants that are includes a **vowel**
pub mod hpf_consonant_with_vowel {
    /// Checks if the character is an HPF consonant with vowel: yod & hiriq.
    ///
    /// # Example
    /// ```
    /// use hebrew_unicode_script::is_hpf_consonant_vowel_yod_hiriq;
    ///
    /// let consonant = 'יִ';
    /// assert!(is_hpf_consonant_vowel_yod_hiriq(consonant));
    /// ```
    pub fn is_hpf_consonant_vowel_yod_hiriq(c: char) -> bool {
        // U+FB1D
        matches!(c, '\u{FB1D}')
    }
    /// Checks if the character is an HPF consonant with vowel: shin & shin dot.
    ///
    /// # Example
    /// ```
    /// use hebrew_unicode_script::is_hpf_consonant_vowel_shin_shin_dot;
    ///
    /// let consonant = 'שׁ';
    /// assert!(is_hpf_consonant_vowel_shin_shin_dot(consonant));
    /// ```
    pub fn is_hpf_consonant_vowel_shin_shin_dot(c: char) -> bool {
        // U+FB2A
        matches!(c, '\u{FB2A}')
    }
    /// Checks if the character is an HPF consonant with vowel: shin & sin dot.
    ///
    /// # Example
    /// ```
    /// use hebrew_unicode_script::is_hpf_consonant_vowel_shin_sin_dot;
    ///
    /// let consonant = 'שׂ';
    /// assert!(is_hpf_consonant_vowel_shin_sin_dot(consonant));
    /// ```
    pub fn is_hpf_consonant_vowel_shin_sin_dot(c: char) -> bool {
        // U+FB2B
        matches!(c, '\u{FB2B}')
    }
    /// Checks if the character is an HPF consonant with vowel: shin & dagesh & shin dot.
    ///
    /// # Example
    /// ```
    /// use hebrew_unicode_script::is_hpf_consonant_vowel_shin_dagesh_shin_dot;
    ///
    /// let consonant = 'שּׁ';
    /// assert!(is_hpf_consonant_vowel_shin_dagesh_shin_dot(consonant));
    /// ```
    pub fn is_hpf_consonant_vowel_shin_dagesh_shin_dot(c: char) -> bool {
        // U+FB2C
        matches!(c, '\u{FB2C}')
    }
    /// Checks if the character is an HPF consonant with vowel: shin & dagesh & sin dot.
    ///
    /// # Example
    /// ```
    /// use hebrew_unicode_script::is_hpf_consonant_vowel_shin_dagesh_sin_dot;
    ///
    /// let consonant = 'שּׂ';
    /// assert!(is_hpf_consonant_vowel_shin_dagesh_sin_dot(consonant));
    /// ```
    pub fn is_hpf_consonant_vowel_shin_dagesh_sin_dot(c: char) -> bool {
        // U+FB2D
        matches!(c, '\u{FB2D}')
    }
    /// Checks if the given character is an HPF consonant with vowel: alef & patah.
    ///
    /// # Example
    /// ```
    /// use hebrew_unicode_script::is_hpf_consonant_vowel_alef_patah;
    ///
    /// let consonant = 'אַ';
    /// assert!(is_hpf_consonant_vowel_alef_patah(consonant));
    /// ```
    pub fn is_hpf_consonant_vowel_alef_patah(c: char) -> bool {
        // U+FB2E
        matches!(c, '\u{FB2E}')
    }
    /// Checks if the given character is an HPF consonant with vowel: alef & qamats.
    ///
    /// # Example
    /// ```
    /// use hebrew_unicode_script::is_hpf_consonant_vowel_alef_qamats;
    ///
    /// let consonant = 'אָ';
    /// assert!(is_hpf_consonant_vowel_alef_qamats(consonant));
    /// ```
    pub fn is_hpf_consonant_vowel_alef_qamats(c: char) -> bool {
        // U+FB2F
        matches!(c, '\u{FB2F}')
    }
    /// Checks if the given character is an HPF consonant with vowel: alef & mapiq.
    ///
    /// # Example
    /// ```
    /// use hebrew_unicode_script::is_hpf_consonant_vowel_alef_mapiq;
    ///
    /// let consonant = 'אּ';
    /// assert!(is_hpf_consonant_vowel_alef_mapiq(consonant));
    /// ```
    pub fn is_hpf_consonant_vowel_alef_mapiq(c: char) -> bool {
        // U+FB30
        matches!(c, '\u{FB30}')
    }
    /// Checks if the given character is an HPF consonant with vowel: bet & dagesh.
    ///
    /// # Example
    /// ```
    /// use hebrew_unicode_script::is_hpf_consonant_vowel_bet_dagesh;
    ///
    /// let consonant = 'בּ';
    /// assert!(is_hpf_consonant_vowel_bet_dagesh(consonant));
    /// ```
    pub fn is_hpf_consonant_vowel_bet_dagesh(c: char) -> bool {
        // U+FB31
        matches!(c, '\u{FB31}')
    }
    /// Checks if the given character is an HPF consonant with vowel: gimel & dagesh.
    ///
    /// # Example
    /// ```
    /// use hebrew_unicode_script::is_hpf_consonant_vowel_gimmel_dagesh;
    ///
    /// let consonant = 'גּ';
    /// assert!(is_hpf_consonant_vowel_gimmel_dagesh(consonant));
    /// ```
    pub fn is_hpf_consonant_vowel_gimmel_dagesh(c: char) -> bool {
        // U+FB32
        matches!(c, '\u{FB32}')
    }
    /// Checks if the given character is an HPF consonant with vowel: dalet & dagesh.
    ///
    /// # Example
    /// ```
    /// use hebrew_unicode_script::is_hpf_consonant_vowel_dalet_dagesh;
    ///
    /// let consonant = 'דּ';
    /// assert!(is_hpf_consonant_vowel_dalet_dagesh(consonant));
    /// ```
    pub fn is_hpf_consonant_vowel_dalet_dagesh(c: char) -> bool {
        // U+FB33
        matches!(c, '\u{FB33}')
    }
    /// Checks if the given character is an HPF consonant with vowel: he & mapiq.
    ///
    /// # Example
    /// ```
    /// use hebrew_unicode_script::is_hpf_consonant_vowel_he_mapiq;
    ///
    /// let consonant = 'הּ';
    /// assert!(is_hpf_consonant_vowel_he_mapiq(consonant));
    /// ```
    pub fn is_hpf_consonant_vowel_he_mapiq(c: char) -> bool {
        // U+FB34
        matches!(c, '\u{FB34}')
    }
    /// Checks if the given character is an HPF consonant with vowel: vav & dagesh.
    ///
    /// # Example
    /// ```
    /// use hebrew_unicode_script::is_hpf_consonant_vowel_vav_dagesh;
    ///
    /// let consonant = 'וּ';
    /// assert!(is_hpf_consonant_vowel_vav_dagesh(consonant));
    /// ```
    pub fn is_hpf_consonant_vowel_vav_dagesh(c: char) -> bool {
        // U+FB35
        matches!(c, '\u{FB35}')
    }
    /// Checks if the given character is an HPF consonant with vowel: zayin & dagesh.
    ///
    /// # Example
    /// ```
    /// use hebrew_unicode_script::is_hpf_consonant_vowel_zayin_dagesh;
    ///
    /// let consonant = 'זּ';
    /// assert!(is_hpf_consonant_vowel_zayin_dagesh(consonant));
    /// ```
    pub fn is_hpf_consonant_vowel_zayin_dagesh(c: char) -> bool {
        // U+FB36
        matches!(c, '\u{FB36}')
    }
    /// Checks if the given character is an HPF consonant with vowel: tet & dagesh.
    ///
    /// # Example
    /// ```
    /// use hebrew_unicode_script::is_hpf_consonant_vowel_tet_dagesh;
    ///
    /// let consonant = 'טּ';
    /// assert!(is_hpf_consonant_vowel_tet_dagesh(consonant));
    /// ```
    pub fn is_hpf_consonant_vowel_tet_dagesh(c: char) -> bool {
        // U+FB38
        matches!(c, '\u{FB38}')
    }
    /// Checks if the given character is an HPF consonant with vowel: yod & dagesh.
    ///
    /// # Example
    /// ```
    /// use hebrew_unicode_script::is_hpf_consonant_vowel_yod_dagesh;
    ///
    /// let consonant = 'יּ';
    /// assert!(is_hpf_consonant_vowel_yod_dagesh(consonant));
    /// ```
    pub fn is_hpf_consonant_vowel_yod_dagesh(c: char) -> bool {
        // U+FB39
        matches!(c, '\u{FB39}')
    }
    /// Checks if the given character is an HPF consonant with vowel: final-kaf & dagesh.
    ///
    /// # Example
    /// ```
    /// use hebrew_unicode_script::is_hpf_consonant_vowel_final_kaf_dagesh;
    ///
    /// let consonant = 'ךּ';
    /// assert!(is_hpf_consonant_vowel_final_kaf_dagesh(consonant));
    /// ```
    pub fn is_hpf_consonant_vowel_final_kaf_dagesh(c: char) -> bool {
        // U+FB3A
        matches!(c, '\u{FB3A}')
    }
    /// Checks if the given character is an HPF consonant with vowel: kaf & dagesh.
    ///
    /// # Example
    /// ```
    /// use hebrew_unicode_script::is_hpf_consonant_vowel_kaf_dagesh;
    ///
    /// let consonant = 'כּ';
    /// assert!(is_hpf_consonant_vowel_kaf_dagesh(consonant));
    /// ```
    pub fn is_hpf_consonant_vowel_kaf_dagesh(c: char) -> bool {
        // U+FB3B
        matches!(c, '\u{FB3B}')
    }
    /// Checks if the given character is an HPF consonant with vowel: lamed & dagesh.
    ///
    /// # Example
    /// ```
    /// use hebrew_unicode_script::is_hpf_consonant_vowel_lamed_dagesh;
    ///
    /// let consonant = 'לּ';
    /// assert!(is_hpf_consonant_vowel_lamed_dagesh(consonant));
    ///
    /// ```
    pub fn is_hpf_consonant_vowel_lamed_dagesh(c: char) -> bool {
        // U+FB3C
        matches!(c, '\u{FB3C}')
    }
    /// Checks if the given character is an HPF consonant with vowel: mem & dagesh.
    ///
    /// # Example
    /// ```
    /// use hebrew_unicode_script::is_hpf_consonant_vowel_mem_dagesh;
    ///
    /// let consonant = 'מּ';
    /// assert!(is_hpf_consonant_vowel_mem_dagesh(consonant));
    /// ```
    pub fn is_hpf_consonant_vowel_mem_dagesh(c: char) -> bool {
        // U+FB3E
        matches!(c, '\u{FB3E}')
    }
    /// Checks if the given character is an HPF consonant with vowel: nun & dagesh.
    ///
    /// # Example
    /// ```
    /// use hebrew_unicode_script::is_hpf_consonant_vowel_nun_dagesh;
    ///
    /// let consonant = 'נּ';
    /// assert!(is_hpf_consonant_vowel_nun_dagesh(consonant));
    /// ```
    pub fn is_hpf_consonant_vowel_nun_dagesh(c: char) -> bool {
        // U+FB40
        matches!(c, '\u{FB40}')
    }
    /// Checks if the given character is an HPF consonant with vowel: samekh & dagesh.
    ///
    /// # Example
    /// ```
    /// use hebrew_unicode_script::is_hpf_consonant_vowel_samekh_dagesh;
    ///
    /// let consonant = 'סּ';
    /// assert!(is_hpf_consonant_vowel_samekh_dagesh(consonant));
    /// ```
    pub fn is_hpf_consonant_vowel_samekh_dagesh(c: char) -> bool {
        // U+FB41
        matches!(c, '\u{FB41}')
    }
    /// Checks if the given character is an HPF consonant with vowel: final-pe & dagesh.
    ///
    /// # Example
    /// ```
    /// use hebrew_unicode_script::is_hpf_consonant_vowel_final_pe_dagesh;
    ///
    /// let consonant = 'ףּ';
    /// assert!(is_hpf_consonant_vowel_final_pe_dagesh(consonant));
    /// ```
    pub fn is_hpf_consonant_vowel_final_pe_dagesh(c: char) -> bool {
        // U+FB43
        matches!(c, '\u{FB43}')
    }
    /// Checks if the given character is an HPF consonant with vowel: pe & dagesh.
    ///
    /// # Example
    /// ```
    /// use hebrew_unicode_script::is_hpf_consonant_vowel_pe_dagesh;
    ///
    /// let consonant = 'פּ';
    /// assert!(is_hpf_consonant_vowel_pe_dagesh(consonant));
    /// ```
    pub fn is_hpf_consonant_vowel_pe_dagesh(c: char) -> bool {
        // U+FB44
        matches!(c, '\u{FB44}')
    }
    /// Checks if the given character is an HPF consonant with vowel: tsadi & dagesh.
    ///
    /// # Example
    /// ```
    /// use hebrew_unicode_script::is_hpf_consonant_vowel_tsadi_dagesh;
    ///
    /// let consonant = 'צּ';
    /// assert!(is_hpf_consonant_vowel_tsadi_dagesh(consonant));
    /// ```
    pub fn is_hpf_consonant_vowel_tsadi_dagesh(c: char) -> bool {
        // U+FB46
        matches!(c, '\u{FB46}')
    }
    /// Checks if the given character is an HPF consonant with vowel: qof & dagesh.
    ///
    /// # Example
    /// ```
    /// use hebrew_unicode_script::is_hpf_consonant_vowel_qof_dagesh;
    ///
    /// let consonant = 'קּ';
    /// assert!(is_hpf_consonant_vowel_qof_dagesh(consonant));
    /// ```
    pub fn is_hpf_consonant_vowel_qof_dagesh(c: char) -> bool {
        // U+FB47
        matches!(c, '\u{FB47}')
    }
    /// Checks if the given character is an HPF consonant with vowel: resh & dagesh.
    ///
    /// # Example
    /// ```
    /// use hebrew_unicode_script::is_hpf_consonant_vowel_resh_dagesh;
    ///
    /// let consonant = 'רּ';
    /// assert!(is_hpf_consonant_vowel_resh_dagesh(consonant));
    /// ```
    pub fn is_hpf_consonant_vowel_resh_dagesh(c: char) -> bool {
        // U+FB48
        matches!(c, '\u{FB48}')
    }
    /// Checks if the given character is an HPF consonant with vowel: shin & dagesh.
    ///
    /// # Example
    /// ```
    /// use hebrew_unicode_script::is_hpf_consonant_vowel_shin_dagesh;
    ///
    /// let consonant = 'שּ';
    /// assert!(is_hpf_consonant_vowel_shin_dagesh(consonant));
    /// ```
    pub fn is_hpf_consonant_vowel_shin_dagesh(c: char) -> bool {
        // U+FB49
        matches!(c, '\u{FB49}')
    }
    /// Checks if the given character is an HPF consonant with vowel: tav & dagesh.
    ///
    /// # Example
    /// ```
    /// use hebrew_unicode_script::is_hpf_consonant_vowel_tav_dagesh;
    ///
    /// let consonant = 'תּ';
    /// assert!(is_hpf_consonant_vowel_tav_dagesh(consonant));
    /// ```
    pub fn is_hpf_consonant_vowel_tav_dagesh(c: char) -> bool {
        // U+FB4A
        matches!(c, '\u{FB4A}')
    }
    /// Checks if the given character is an HPF consonant with vowel: vav & holam.
    ///
    /// # Example
    /// ```
    /// use hebrew_unicode_script::is_hpf_consonant_vowel_vav_holam;
    ///
    /// let consonant = 'וֹ';
    /// assert!(is_hpf_consonant_vowel_vav_holam(consonant));
    /// ```
    pub fn is_hpf_consonant_vowel_vav_holam(c: char) -> bool {
        // U+FB4B
        matches!(c, '\u{FB4B}')
    }
    /// Checks if the given character is an HPF consonant with vowel: bet & rafe.
    ///
    /// # Example
    /// ```
    /// use hebrew_unicode_script::is_hpf_consonant_vowel_bet_rafe;
    ///
    /// let consonant = 'בֿ';
    /// assert!(is_hpf_consonant_vowel_bet_rafe(consonant));
    /// ```
    pub fn is_hpf_consonant_vowel_bet_rafe(c: char) -> bool {
        // U+FB4C
        matches!(c, '\u{FB4C}')
    }
    /// Checks if the given character is an HPF consonant with vowel: kaf & rafe.
    ///
    /// # Example
    /// ```
    /// use hebrew_unicode_script::is_hpf_consonant_vowel_kaf_rafe;
    ///
    /// let consonant = 'כֿ';
    /// assert!(is_hpf_consonant_vowel_kaf_rafe(consonant));
    /// ```
    pub fn is_hpf_consonant_vowel_kaf_rafe(c: char) -> bool {
        // U+FB4D
        matches!(c, '\u{FB4D}')
    }
    /// Checks if the given character is an HPF consonant with vowel: pe & rafe.
    ///
    /// # Example
    /// ```
    /// use hebrew_unicode_script::is_hpf_consonant_vowel_pe_rafe;
    ///
    /// let consonant = 'פֿ';
    /// assert!(is_hpf_consonant_vowel_pe_rafe(consonant));
    /// ```
    pub fn is_hpf_consonant_vowel_pe_rafe(c: char) -> bool {
        // U+FB4E
        matches!(c, '\u{FB4E}')
    }
}

/// The alternative ayin (U+FB20), a `<font>` variant of U+05E2.
pub mod hpf_consonant_alternative {
    /// Checks if the given character is an HPF consonant: alternative ayin.
    ///
    /// # Example
    /// ```
    /// use hebrew_unicode_script::is_hpf_consonant_alternative_ayin;
    ///
    /// let consonant = 'ﬠ';
    /// assert!(is_hpf_consonant_alternative_ayin(consonant));
    /// ```
    pub fn is_hpf_consonant_alternative_ayin(c: char) -> bool {
        // U+FB20
        matches!(c, '\u{FB20}')
    }
}

/// contains all consonants that are indicated as **ligature**
pub mod hpf_ligature {
    /// Checks if the given character is an HPF ligature: yiddish yod-yod-patah.
    ///
    /// # Example
    /// ```
    /// use hebrew_unicode_script::is_hpf_ligature_yiddish_yod_yod_patah;
    ///
    /// let consonant = 'ײַ';
    /// assert!(is_hpf_ligature_yiddish_yod_yod_patah(consonant));
    /// ```
    pub fn is_hpf_ligature_yiddish_yod_yod_patah(c: char) -> bool {
        // U+FB1F
        matches!(c, '\u{FB1F}')
    }
    /// Checks if the given character is an HPF ligature: alef-lamed.
    ///
    /// # Example
    /// ```
    /// use hebrew_unicode_script::is_hpf_ligature_alef_lamed;
    ///
    /// let consonant = 'ﭏ';
    /// assert!(is_hpf_ligature_alef_lamed(consonant));
    /// ```
    pub fn is_hpf_ligature_alef_lamed(c: char) -> bool {
        // U+FB4F
        matches!(c, '\u{FB4F}')
    }
}

/// contains all consonants that are indicated as **point**
pub mod hpf_point {
    /// Checks if the given character is an HPF point: judeo-spanish_varika.
    ///
    /// # Example
    /// ```
    /// use hebrew_unicode_script::is_hpf_point_judeo_spanish_varika;
    ///
    /// let consonant = 'ﬞ';
    /// assert!(is_hpf_point_judeo_spanish_varika(consonant));
    /// ```
    pub fn is_hpf_point_judeo_spanish_varika(c: char) -> bool {
        // U+FB1E
        matches!(c, '\u{FB1E}')
    }
}

/// The alternative plus sign (U+FB29).
///
/// The only non-letter in the Hebrew presentation forms: general category
/// `Sm` (Math Symbol), bidi class `ES`, compatibility decomposition
/// `<font> 002B`. Unicode's name, HEBREW LETTER ALTERNATIVE PLUS SIGN,
/// is a naming artifact of Unicode 1.1 and is reflected nowhere in this
/// API on purpose.
pub mod hpf_sign {
    /// Checks if the given character is the alternative plus sign, U+FB29.
    ///
    /// (Doc note about the misleading Unicode name lives on the module.)
    ///
    /// # Example
    /// ```
    /// use hebrew_unicode_script::is_hpf_alternative_plus_sign;
    ///
    /// let sign = '﬩';
    /// assert!(is_hpf_alternative_plus_sign(sign));
    /// ```
    pub fn is_hpf_alternative_plus_sign(c: char) -> bool {
        // U+FB29
        matches!(c, '\u{FB29}')
    }
}

#[cfg(test)]
mod tests {

    use super::hpf_consonant_alternative::*;
    use super::hpf_consonant_wide::*;
    use super::hpf_consonant_with_vowel::*;
    use super::hpf_ligature::*;
    use super::hpf_point::*;
    use super::hpf_sign::*;

    /// Every predicate defined in this file, paired with the single codepoint
    /// its doc example asserts and a short Unicode name. Kept in codepoint
    /// order so the coverage test below is easy to read.
    const ALL: &[(char, fn(char) -> bool, &str)] = &[
        (
            '\u{FB1D}',
            is_hpf_consonant_vowel_yod_hiriq,
            "U+FB1D yod + hiriq",
        ),
        (
            '\u{FB1E}',
            is_hpf_point_judeo_spanish_varika,
            "U+FB1E judeo-spanish varika",
        ),
        (
            '\u{FB1F}',
            is_hpf_ligature_yiddish_yod_yod_patah,
            "U+FB1F yiddish yod-yod-patah",
        ),
        (
            '\u{FB20}',
            is_hpf_consonant_alternative_ayin,
            "U+FB20 alternative ayin",
        ),
        ('\u{FB21}', is_hpf_consonant_wide_alef, "U+FB21 wide alef"),
        ('\u{FB22}', is_hpf_consonant_wide_dalet, "U+FB22 wide dalet"),
        ('\u{FB23}', is_hpf_consonant_wide_he, "U+FB23 wide he"),
        ('\u{FB24}', is_hpf_consonant_wide_kaf, "U+FB24 wide kaf"),
        ('\u{FB25}', is_hpf_consonant_wide_lamed, "U+FB25 wide lamed"),
        (
            '\u{FB26}',
            is_hpf_consonant_wide_final_mem,
            "U+FB26 wide final mem",
        ),
        ('\u{FB27}', is_hpf_consonant_wide_resh, "U+FB27 wide resh"),
        ('\u{FB28}', is_hpf_consonant_wide_tav, "U+FB28 wide tav"),
        (
            '\u{FB29}',
            is_hpf_alternative_plus_sign,
            "U+FB29 alternative plus sign",
        ),
        (
            '\u{FB2A}',
            is_hpf_consonant_vowel_shin_shin_dot,
            "U+FB2A shin + shin dot",
        ),
        (
            '\u{FB2B}',
            is_hpf_consonant_vowel_shin_sin_dot,
            "U+FB2B shin + sin dot",
        ),
        (
            '\u{FB2C}',
            is_hpf_consonant_vowel_shin_dagesh_shin_dot,
            "U+FB2C shin + dagesh + shin dot",
        ),
        (
            '\u{FB2D}',
            is_hpf_consonant_vowel_shin_dagesh_sin_dot,
            "U+FB2D shin + dagesh + sin dot",
        ),
        (
            '\u{FB2E}',
            is_hpf_consonant_vowel_alef_patah,
            "U+FB2E alef + patah",
        ),
        (
            '\u{FB2F}',
            is_hpf_consonant_vowel_alef_qamats,
            "U+FB2F alef + qamats",
        ),
        (
            '\u{FB30}',
            is_hpf_consonant_vowel_alef_mapiq,
            "U+FB30 alef + mapiq",
        ),
        (
            '\u{FB31}',
            is_hpf_consonant_vowel_bet_dagesh,
            "U+FB31 bet + dagesh",
        ),
        (
            '\u{FB32}',
            is_hpf_consonant_vowel_gimmel_dagesh,
            "U+FB32 gimel + dagesh",
        ),
        (
            '\u{FB33}',
            is_hpf_consonant_vowel_dalet_dagesh,
            "U+FB33 dalet + dagesh",
        ),
        (
            '\u{FB34}',
            is_hpf_consonant_vowel_he_mapiq,
            "U+FB34 he + mapiq",
        ),
        (
            '\u{FB35}',
            is_hpf_consonant_vowel_vav_dagesh,
            "U+FB35 vav + dagesh",
        ),
        (
            '\u{FB36}',
            is_hpf_consonant_vowel_zayin_dagesh,
            "U+FB36 zayin + dagesh",
        ),
        (
            '\u{FB38}',
            is_hpf_consonant_vowel_tet_dagesh,
            "U+FB38 tet + dagesh",
        ),
        (
            '\u{FB39}',
            is_hpf_consonant_vowel_yod_dagesh,
            "U+FB39 yod + dagesh",
        ),
        (
            '\u{FB3A}',
            is_hpf_consonant_vowel_final_kaf_dagesh,
            "U+FB3A final kaf + dagesh",
        ),
        (
            '\u{FB3B}',
            is_hpf_consonant_vowel_kaf_dagesh,
            "U+FB3B kaf + dagesh",
        ),
        (
            '\u{FB3C}',
            is_hpf_consonant_vowel_lamed_dagesh,
            "U+FB3C lamed + dagesh",
        ),
        (
            '\u{FB3E}',
            is_hpf_consonant_vowel_mem_dagesh,
            "U+FB3E mem + dagesh",
        ),
        (
            '\u{FB40}',
            is_hpf_consonant_vowel_nun_dagesh,
            "U+FB40 nun + dagesh",
        ),
        (
            '\u{FB41}',
            is_hpf_consonant_vowel_samekh_dagesh,
            "U+FB41 samekh + dagesh",
        ),
        (
            '\u{FB43}',
            is_hpf_consonant_vowel_final_pe_dagesh,
            "U+FB43 final pe + dagesh",
        ),
        (
            '\u{FB44}',
            is_hpf_consonant_vowel_pe_dagesh,
            "U+FB44 pe + dagesh",
        ),
        (
            '\u{FB46}',
            is_hpf_consonant_vowel_tsadi_dagesh,
            "U+FB46 tsadi + dagesh",
        ),
        (
            '\u{FB47}',
            is_hpf_consonant_vowel_qof_dagesh,
            "U+FB47 qof + dagesh",
        ),
        (
            '\u{FB48}',
            is_hpf_consonant_vowel_resh_dagesh,
            "U+FB48 resh + dagesh",
        ),
        (
            '\u{FB49}',
            is_hpf_consonant_vowel_shin_dagesh,
            "U+FB49 shin + dagesh",
        ),
        (
            '\u{FB4A}',
            is_hpf_consonant_vowel_tav_dagesh,
            "U+FB4A tav + dagesh",
        ),
        (
            '\u{FB4B}',
            is_hpf_consonant_vowel_vav_holam,
            "U+FB4B vav + holam",
        ),
        (
            '\u{FB4C}',
            is_hpf_consonant_vowel_bet_rafe,
            "U+FB4C bet + rafe",
        ),
        (
            '\u{FB4D}',
            is_hpf_consonant_vowel_kaf_rafe,
            "U+FB4D kaf + rafe",
        ),
        (
            '\u{FB4E}',
            is_hpf_consonant_vowel_pe_rafe,
            "U+FB4E pe + rafe",
        ),
        (
            '\u{FB4F}',
            is_hpf_ligature_alef_lamed,
            "U+FB4F alef-lamed ligature",
        ),
    ];

    /// Unassigned codepoints inside U+FB1D–U+FB4F.
    const UNASSIGNED: [u32; 5] = [0xFB37, 0xFB3D, 0xFB3F, 0xFB42, 0xFB45];

    /// Each predicate accepts exactly the codepoint its doc example names.
    #[test]
    fn accepts_its_own_codepoint() {
        for &(c, f, name) in ALL {
            assert!(f(c), "{} must accept U+{:04X}", name, c as u32);
        }
    }

    /// No predicate accepts any other codepoint of the block, so the 46
    /// predicates are pairwise disjoint and cover the range exactly once.
    #[test]
    fn rejects_every_other_codepoint_in_range() {
        for &(c, f, name) in ALL {
            for cp in 0xFB1D..=0xFB4F {
                let ch = char::from_u32(cp).expect("valid scalar value");
                if ch == c {
                    continue;
                }
                assert!(!f(ch), "{} must reject U+{:04X}", name, cp);
            }
        }
    }

    #[test]
    fn accepts_nothing_outside_the_range() {
        // start of the HPF block, last Hebrew-block codepoint, 'a',
        // first codepoint after the Hebrew subset of HPF, U+10FFFF
        let outsiders = ['\u{FB00}', '\u{05D0}', 'a', '\u{FB50}', '\u{10FFFF}'];
        for &(_, f, name) in ALL {
            for ch in outsiders {
                assert!(!f(ch), "{} must reject U+{:04X}", name, ch as u32);
            }
        }
    }

    #[test]
    fn unassigned_codepoints_are_rejected() {
        for cp in UNASSIGNED {
            let ch = char::from_u32(cp).expect("valid scalar value");
            for &(_, f, name) in ALL {
                assert!(!f(ch), "{} must reject unassigned U+{:04X}", name, cp);
            }
        }
    }

    // / Guards against a predicate being added to the modules but forgotten in
    // / `ALL`, and against a wrong codepoint in `ALL`: every assigned codepoint
    // / of U+FB1D .. U+FB4F must be accepted by at least one predicate, and the
    // / table must have one entry per assigned codepoint.
    #[test]
    fn table_covers_the_whole_block() {
        assert_eq!(ALL.len(), 46, "one predicate per assigned codepoint");

        // 0xFB1D..=0xFB4F is 51 codepoints, so this can never overflow.
        let mut uncovered = [0u32; 51];
        let mut n = 0usize;
        for cp in 0xFB1D..=0xFB4F {
            if UNASSIGNED.contains(&cp) {
                continue;
            }
            let ch = char::from_u32(cp).expect("valid scalar value");
            if !ALL.iter().any(|&(_, f, _)| f(ch)) {
                uncovered[n] = cp;
                n += 1;
            }
        }
        assert_eq!(
            n,
            0,
            "assigned codepoints with no accepting predicate: {:#X?}",
            &uncovered[..n]
        );
    }
}
