//! La palette des couleurs de vêtements.
//!
//! Chaque vêtement reçoit une couleur de cette liste. Avoir une liste fixe
//! permet de chercher par couleur (« bleu ») et, à l'étape 6, de faire des
//! statistiques par couleur. À l'étape 3, la couleur détectée sur la photo
//! sera rapprochée de la couleur la plus proche de cette palette.

use serde::Serialize;

/// Une couleur avec son nom en français et son code (#RRVVBB).
#[derive(Debug, Clone, Copy, Serialize)]
pub struct NamedColor {
    pub name: &'static str,
    pub hex: &'static str,
}

/// La palette, des couleurs claires aux couleurs foncées, puis les couleurs vives.
// (`rustfmt::skip` : l'outil de mise en forme garde ce tableau sur une ligne par couleur.)
#[rustfmt::skip]
pub const PALETTE: &[NamedColor] = &[
    NamedColor { name: "Blanc", hex: "#F5F5F0" },
    NamedColor { name: "Écru", hex: "#EDE6D6" },
    NamedColor { name: "Beige", hex: "#D9C3A0" },
    NamedColor { name: "Camel", hex: "#B9834F" },
    NamedColor { name: "Marron", hex: "#6B4A32" },
    NamedColor { name: "Gris clair", hex: "#BDBDBD" },
    NamedColor { name: "Gris anthracite", hex: "#4A4A4A" },
    NamedColor { name: "Noir", hex: "#1E1E1E" },
    NamedColor { name: "Bleu marine", hex: "#1F2A44" },
    NamedColor { name: "Bleu jean", hex: "#4A6A8C" },
    NamedColor { name: "Bleu ciel", hex: "#9CC3E0" },
    NamedColor { name: "Vert sapin", hex: "#2F5D50" },
    NamedColor { name: "Kaki", hex: "#7A7A4A" },
    NamedColor { name: "Vert sauge", hex: "#A3B18A" },
    NamedColor { name: "Jaune moutarde", hex: "#D9A53A" },
    NamedColor { name: "Orange", hex: "#E07B39" },
    NamedColor { name: "Rouge", hex: "#B83A3A" },
    NamedColor { name: "Bordeaux", hex: "#6D1F2F" },
    NamedColor { name: "Rose poudré", hex: "#E3B5B5" },
    NamedColor { name: "Violet", hex: "#6E4C8E" },
];

/// Cherche une couleur de la palette par son nom.
pub fn find(name: &str) -> Option<&'static NamedColor> {
    PALETTE.iter().find(|color| color.name == name)
}

/// Vrai si le texte est un code couleur valide, comme « #2F5D50 ».
pub fn is_hex_color(text: &str) -> bool {
    text.len() == 7
        && text.starts_with('#')
        && text[1..]
            .chars()
            .all(|character| character.is_ascii_hexdigit())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn la_palette_est_valide() {
        for color in PALETTE {
            assert!(is_hex_color(color.hex), "code invalide pour {}", color.name);
        }
        assert_eq!(find("Vert sapin").unwrap().hex, "#2F5D50");
        assert!(find("Fuchsia fluo").is_none());
    }

    #[test]
    fn reconnait_les_codes_couleur() {
        assert!(is_hex_color("#a1B2c3"));
        assert!(!is_hex_color("2F5D50"));
        assert!(!is_hex_color("#2F5D5"));
        assert!(!is_hex_color("#GGGGGG"));
    }
}
