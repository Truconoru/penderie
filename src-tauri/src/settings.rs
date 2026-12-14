//! Les réglages de l'application (table `settings` : clé = valeur).
//! Ils sont rangés avec les données : une sauvegarde les emporte aussi.

use std::collections::HashMap;

use rusqlite::{params, Connection};

use crate::error::AppError;

/// Réglages autorisés, avec leurs valeurs possibles.
const ALLOWED: &[(&str, &[&str])] = &[
    // Thème de l'interface : clair, sombre, ou comme le système.
    ("theme", &["light", "dark", "system"]),
];

/// Tous les réglages enregistrés.
pub fn all(connection: &Connection) -> Result<HashMap<String, String>, AppError> {
    let mut statement = connection.prepare("SELECT key, value FROM settings")?;
    let rows = statement.query_map([], |row| Ok((row.get(0)?, row.get(1)?)))?;
    Ok(rows.collect::<Result<_, _>>()?)
}

/// Enregistre un réglage, après avoir vérifié qu'il est autorisé.
pub fn set(connection: &Connection, key: &str, value: &str) -> Result<(), AppError> {
    let allowed_values = ALLOWED
        .iter()
        .find(|(name, _)| *name == key)
        .map(|(_, values)| *values)
        .ok_or_else(|| AppError::Invalid(format!("Réglage inconnu : « {key} ».")))?;
    if !allowed_values.contains(&value) {
        return Err(AppError::Invalid(format!(
            "Valeur refusée pour le réglage « {key} »."
        )));
    }
    // « UPSERT » : ajoute la ligne, ou la remplace si la clé existe déjà.
    connection.execute(
        "INSERT INTO settings (key, value) VALUES (?1, ?2)
         ON CONFLICT (key) DO UPDATE SET value = excluded.value",
        params![key, value],
    )?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db;

    #[test]
    fn enregistre_et_relit_le_theme() {
        let connection = db::open_in_memory().unwrap();
        set(&connection, "theme", "dark").unwrap();
        set(&connection, "theme", "light").unwrap(); // remplace l'ancienne valeur
        assert_eq!(
            all(&connection).unwrap().get("theme").map(String::as_str),
            Some("light")
        );
    }

    #[test]
    fn refuse_les_reglages_inconnus() {
        let connection = db::open_in_memory().unwrap();
        assert!(set(&connection, "theme", "fluo").is_err());
        assert!(set(&connection, "couleur_du_ciel", "bleu").is_err());
    }
}
