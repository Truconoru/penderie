//! Un petit générateur de nombres « au hasard », pour « Surprends-moi ».
//!
//! Un ordinateur ne sait pas vraiment tirer au hasard : il calcule. Un
//! générateur « pseudo-aléatoire » part d'un nombre, la « graine », et en tire
//! une suite de nombres qui ont l'air pris au hasard. Même graine = même suite :
//! c'est pratique pour les tests, qui choisissent leur graine. Dans
//! l'application, la graine vient de l'horloge : elle change à chaque clic.
//!
//! L'algorithme s'appelle SplitMix64 (Sebastiano Vigna, 2015, domaine public).
//! Il tient en quelques lignes ; il ne convient pas pour des secrets
//! (mots de passe…), mais il est parfait pour choisir un pull.

use std::time::{SystemTime, UNIX_EPOCH};

pub struct Random {
    state: u64,
}

impl Random {
    /// Un générateur qui part de la graine donnée (utilisé par les tests).
    pub fn with_seed(seed: u64) -> Random {
        Random { state: seed }
    }

    /// Un générateur dont la graine est l'heure actuelle, en nanosecondes.
    pub fn from_clock() -> Random {
        let nanoseconds = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|elapsed| elapsed.as_nanos() as u64)
            .unwrap_or(0);
        Random::with_seed(nanoseconds)
    }

    /// Le nombre suivant de la suite (entre 0 et 2⁶⁴ − 1).
    pub fn next_u64(&mut self) -> u64 {
        // On avance d'un grand nombre fixe, puis on « mélange » les bits par des
        // multiplications et des décalages : la sortie n'a plus l'air de suivre
        // l'entrée. Les constantes viennent de l'article de l'auteur.
        // `wrapping_…` : si le calcul dépasse la capacité, il repart de zéro
        // (comme un compteur kilométrique), ce qui est voulu ici.
        self.state = self.state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut mixed = self.state;
        mixed = (mixed ^ (mixed >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        mixed = (mixed ^ (mixed >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        mixed ^ (mixed >> 31)
    }

    /// Un nombre entier au hasard, de 0 à `count - 1` (`count` doit valoir au moins 1).
    pub fn below(&mut self, count: usize) -> usize {
        (self.next_u64() % count.max(1) as u64) as usize
    }

    /// Pile ou face : vrai une fois sur deux.
    pub fn coin_flip(&mut self) -> bool {
        self.next_u64() >> 63 == 1
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn meme_graine_meme_suite() {
        let mut first = Random::with_seed(42);
        let mut second = Random::with_seed(42);
        for _ in 0..100 {
            assert_eq!(first.next_u64(), second.next_u64());
        }
        let mut other = Random::with_seed(43);
        assert_ne!(Random::with_seed(42).next_u64(), other.next_u64());
    }

    #[test]
    fn les_tirages_couvrent_toutes_les_valeurs() {
        let mut random = Random::with_seed(7);
        let mut seen = [0_u32; 5];
        for _ in 0..5_000 {
            seen[random.below(5)] += 1;
        }
        // Chaque valeur sort environ 1 000 fois sur 5 000 (à 15 % près).
        for count in seen {
            assert!((850..=1150).contains(&count), "{seen:?}");
        }
        let heads = (0..1_000).filter(|_| random.coin_flip()).count();
        assert!((430..=570).contains(&heads), "{heads}");
    }
}
