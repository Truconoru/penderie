//! Les dates du planning.
//!
//! Partout dans Penderie, un jour s'écrit « AAAA-MM-JJ » (ex. « 2026-12-14 »).
//! Avantage de ce format : l'ordre alphabétique est aussi l'ordre des dates,
//! on peut donc comparer deux jours comme deux textes.

use rusqlite::Connection;

use crate::error::AppError;

/// La date du jour, selon l'horloge et le fuseau horaire de l'ordinateur.
/// (SQLite sait la calculer : inutile d'ajouter une bibliothèque de dates.)
pub fn today(connection: &Connection) -> Result<String, AppError> {
    Ok(connection.query_row("SELECT date('now', 'localtime')", [], |row| row.get(0))?)
}

/// La date et l'heure actuelles, à l'heure de l'ordinateur :
/// « 2026-12-15 09:30:12 » (pour dater les sauvegardes).
/// Demandées à SQLite : une base vide, en mémoire, suffit pour lire
/// l'horloge (même quand le fichier des données est illisible).
pub fn local_now() -> Result<String, AppError> {
    let clock = Connection::open_in_memory()?;
    Ok(clock.query_row("SELECT datetime('now', 'localtime')", [], |row| row.get(0))?)
}

/// Vérifie qu'un jour est une vraie date au format « AAAA-MM-JJ ».
pub fn check_day(day: &str) -> Result<(), AppError> {
    if is_valid_day(day) {
        Ok(())
    } else {
        Err(AppError::Invalid(format!(
            "La date « {day} » est invalide."
        )))
    }
}

/// Vrai si `day` est une date qui existe, écrite « AAAA-MM-JJ »
/// (« 2026-02-30 » est refusé : février n'a pas 30 jours).
pub fn is_valid_day(day: &str) -> bool {
    let bytes = day.as_bytes();
    if bytes.len() != 10 || bytes[4] != b'-' || bytes[7] != b'-' {
        return false;
    }
    // Lit un morceau du texte comme un nombre (seulement des chiffres).
    let number = |start: usize, end: usize| -> Option<u32> {
        let part = day.get(start..end)?;
        if part.bytes().all(|byte| byte.is_ascii_digit()) {
            part.parse().ok()
        } else {
            None
        }
    };
    let (Some(year), Some(month), Some(date)) = (number(0, 4), number(5, 7), number(8, 10)) else {
        return false;
    };
    // Année bissextile : divisible par 4, sauf les siècles non divisibles par 400.
    let leap_year = (year % 4 == 0 && year % 100 != 0) || year % 400 == 0;
    let days_in_month = match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if leap_year => 29,
        2 => 28,
        _ => return false,
    };
    year >= 1900 && (1..=days_in_month).contains(&date)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db;

    #[test]
    fn reconnait_les_vraies_dates() {
        assert!(is_valid_day("2026-12-14"));
        assert!(is_valid_day("2028-02-29")); // 2028 est bissextile
        assert!(!is_valid_day("2026-02-29")); // 2026 ne l'est pas
        assert!(!is_valid_day("2026-13-01"));
        assert!(!is_valid_day("2026-04-31"));
        assert!(!is_valid_day("2026-12-1"));
        assert!(!is_valid_day("14/12/2026"));
        assert!(!is_valid_day("2026-1a-01"));
        assert!(!is_valid_day("+026-12-14"));
        assert!(!is_valid_day(""));
    }

    #[test]
    fn la_date_du_jour_est_au_bon_format() {
        let connection = db::open_in_memory().unwrap();
        assert!(is_valid_day(&today(&connection).unwrap()));
    }
}
