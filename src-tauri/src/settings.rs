//! Les réglages de l'application (table `settings` : clé = valeur).
//! Ils sont rangés avec les données : une sauvegarde les emporte aussi.

use std::collections::HashMap;

use rusqlite::{params, Connection, OptionalExtension};

use crate::error::AppError;

/// Réglages autorisés, avec leurs valeurs possibles.
const ALLOWED: &[(&str, &[&str])] = &[
    // Thème de l'interface : clair, sombre, ou comme le système.
    ("theme", &["light", "dark", "system"]),
    // Sauvegarde automatique au démarrage : oui ou non (voir backups.rs).
    ("backup_enabled", &["on", "off"]),
    // Nombre de sauvegardes automatiques gardées (les choix de BACKUP_KEEP_CHOICES).
    ("backup_keep", &["3", "5", "10", "20"]),
];

/// Les choix proposés pour le nombre de sauvegardes automatiques gardées.
pub const BACKUP_KEEP_CHOICES: &[u32] = &[3, 5, 10, 20];

/// Le nombre gardé tant que tu n'as rien choisi.
pub const BACKUP_KEEP_DEFAULT: u32 = 5;

/// Les réglages propres à CET ordinateur : importer les données d'un autre
/// ordinateur ne les change pas (voir restore.rs). Les autres réglages
/// voyagent avec les données.
const LOCAL_KEYS: &[&str] = &["theme", "backup_enabled", "backup_keep"];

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

/// Vrai si la sauvegarde automatique est activée (c'est le cas tant que tu
/// ne l'as pas désactivée).
pub fn backup_enabled(connection: &Connection) -> Result<bool, AppError> {
    Ok(get(connection, "backup_enabled")?.as_deref() != Some("off"))
}

/// Le nombre de sauvegardes automatiques à garder.
pub fn backup_keep(connection: &Connection) -> Result<u32, AppError> {
    Ok(get(connection, "backup_keep")?
        .and_then(|value| value.parse().ok())
        .filter(|keep| BACKUP_KEEP_CHOICES.contains(keep))
        .unwrap_or(BACKUP_KEEP_DEFAULT))
}

/// Les réglages propres à cet ordinateur (thème, sauvegardes), pour les
/// remettre après un import.
pub fn local(connection: &Connection) -> Result<Vec<(String, String)>, AppError> {
    let mut values = Vec::new();
    for key in LOCAL_KEYS {
        if let Some(value) = get(connection, key)? {
            values.push((key.to_string(), value));
        }
    }
    Ok(values)
}

/// Remet les réglages propres à cet ordinateur (voir `local`). Une valeur qui
/// n'est plus permise (un choix retiré depuis) est simplement oubliée, sans
/// empêcher de remettre les autres.
pub fn restore_local(connection: &Connection, values: &[(String, String)]) -> Result<(), AppError> {
    for (key, value) in values {
        match set(connection, key, value) {
            Err(AppError::Invalid(_)) => {} // valeur refusée : celle des données importées reste
            result => result?,
        }
    }
    Ok(())
}

/// La valeur d'un réglage, ou rien s'il n'a jamais été enregistré.
fn get(connection: &Connection, key: &str) -> Result<Option<String>, AppError> {
    Ok(connection
        .query_row("SELECT value FROM settings WHERE key = ?1", [key], |row| {
            row.get(0)
        })
        .optional()?)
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
        assert!(set(&connection, "backup_keep", "7").is_err());
    }

    #[test]
    fn reglages_des_sauvegardes() {
        let connection = db::open_in_memory().unwrap();
        // Rien d'enregistré : activée, 5 gardées.
        assert!(backup_enabled(&connection).unwrap());
        assert_eq!(backup_keep(&connection).unwrap(), BACKUP_KEEP_DEFAULT);
        set(&connection, "backup_enabled", "off").unwrap();
        set(&connection, "backup_keep", "10").unwrap();
        assert!(!backup_enabled(&connection).unwrap());
        assert_eq!(backup_keep(&connection).unwrap(), 10);
        // Seuls les réglages de cet ordinateur sont repris après un import.
        set(&connection, "theme", "dark").unwrap();
        connection
            .execute(
                "INSERT INTO settings (key, value) VALUES ('samples_offered', '1')
                 ON CONFLICT (key) DO NOTHING",
                [],
            )
            .unwrap();
        let mut local = local(&connection).unwrap();
        local.sort();
        assert_eq!(
            local,
            [
                ("backup_enabled".to_string(), "off".to_string()),
                ("backup_keep".to_string(), "10".to_string()),
                ("theme".to_string(), "dark".to_string()),
            ]
        );
        let other = db::open_in_memory().unwrap();
        restore_local(&other, &local).unwrap();
        assert_eq!(backup_keep(&other).unwrap(), 10);
        assert_eq!(
            all(&other).unwrap().get("theme").map(String::as_str),
            Some("dark")
        );
        // Une valeur qui n'est plus permise est oubliée, les autres sont remises.
        let third = db::open_in_memory().unwrap();
        let old_values = [
            ("backup_keep".to_string(), "1000".to_string()),
            ("theme".to_string(), "dark".to_string()),
        ];
        restore_local(&third, &old_values).unwrap();
        assert_eq!(backup_keep(&third).unwrap(), BACKUP_KEEP_DEFAULT);
        assert_eq!(
            all(&third).unwrap().get("theme").map(String::as_str),
            Some("dark")
        );
    }
}
