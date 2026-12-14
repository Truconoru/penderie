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

#[cfg(test)]
mod tests {
    use super::fold;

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
}
