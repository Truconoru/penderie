//! Petits outils pour comparer des textes.

/// Met un texte en minuscules et retire les accents, pour que la recherche
/// trouve « Été » quand on tape « ete ».
pub fn fold(text: &str) -> String {
    let mut result = String::with_capacity(text.len());
    // `to_lowercase` transforme chaque lettre en minuscule (É -> é).
    for letter in text.chars().flat_map(char::to_lowercase) {
        match letter {
            'à' | 'â' | 'ä' | 'á' | 'ã' | 'å' => result.push('a'),
            'ç' => result.push('c'),
            'é' | 'è' | 'ê' | 'ë' => result.push('e'),
            'î' | 'ï' | 'í' | 'ì' => result.push('i'),
            'ô' | 'ö' | 'ó' | 'ò' | 'õ' => result.push('o'),
            'ù' | 'û' | 'ü' | 'ú' => result.push('u'),
            'ÿ' | 'ý' => result.push('y'),
            'ñ' => result.push('n'),
            'œ' => result.push_str("oe"),
            'æ' => result.push_str("ae"),
            '’' => result.push('\''), // apostrophe typographique -> apostrophe simple
            other => result.push(other),
        }
    }
    result
}

/// Transforme un texte en morceau de nom de fichier : minuscules, sans
/// accents, des tirets à la place des espaces et des signes
/// (« Pull col roulé » donne « pull-col-roule »). `max_len` : longueur maximale.
/// Si rien ne reste (« ??? »), le résultat est « vetement ».
pub fn slug(text: &str, max_len: usize) -> String {
    slug_or(text, max_len, "vetement")
}

/// Comme `slug`, avec le mot à utiliser si rien ne reste (`fallback`).
pub fn slug_or(text: &str, max_len: usize, fallback: &str) -> String {
    let mut result = String::new();
    for letter in fold(text).chars() {
        if result.len() >= max_len {
            break;
        }
        if letter.is_ascii_alphanumeric() {
            result.push(letter);
        } else if !result.is_empty() && !result.ends_with('-') {
            result.push('-');
        }
    }
    let result = result.trim_end_matches('-');
    if result.is_empty() {
        fallback.to_string()
    } else {
        result.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::{fold, slug, slug_or};

    #[test]
    fn retire_accents_et_majuscules() {
        assert_eq!(fold("Été"), "ete");
        assert_eq!(fold("Pull Col Roulé"), "pull col roule");
        assert_eq!(fold("CŒUR d’Hiver"), "coeur d'hiver");
    }

    #[test]
    fn laisse_le_reste_intact() {
        assert_eq!(fold("t-shirt 100% coton"), "t-shirt 100% coton");
    }

    #[test]
    fn fabrique_des_noms_de_fichiers_sages() {
        assert_eq!(slug("Pull col roulé", 40), "pull-col-roule");
        assert_eq!(slug("  T-shirt 100% coton !! ", 40), "t-shirt-100-coton");
        assert_eq!(slug("Écharpe d’hiver", 40), "echarpe-d-hiver");
        assert_eq!(slug("??? ", 40), "vetement");
        assert_eq!(slug("abcdefghij klmnop", 12), "abcdefghij-k");
        assert_eq!(slug_or("!!!", 40, "look"), "look");
    }
}
