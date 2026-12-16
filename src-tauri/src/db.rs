//! La base de données SQLite : ouverture et mise à jour de sa structure.
//!
//! SQLite range toute la base dans UN fichier (`data/penderie.db`), sans
//! serveur. La structure (les tables) est créée par des « migrations » :
//! des scripts SQL numérotés, rangés dans `src-tauri/migrations/`.

use std::path::Path;
use std::time::Duration;

use rusqlite::Connection;

use crate::error::AppError;

/// Les migrations, dans l'ordre : la première de la liste est la n° 1.
/// `include_str!` copie le texte du fichier SQL dans l'exécutable.
/// Pour faire évoluer la base, on AJOUTE une migration à la fin de la liste.
const MIGRATIONS: &[&str] = &[
    include_str!("../migrations/001_garde_robe.sql"),
    include_str!("../migrations/002_tenues.sql"),
    include_str!("../migrations/003_galerie.sql"),
];

/// Le numéro de version de la structure de la base pour cette version de
/// l'application (le nombre de migrations).
pub fn latest_version() -> i64 {
    MIGRATIONS.len() as i64
}

/// Ouvre (ou crée) la base de données, puis applique les migrations qui manquent.
pub fn open(path: &Path) -> Result<Connection, AppError> {
    let connection = Connection::open(path)?;
    prepare(&connection)?;
    Ok(connection)
}

/// Base de données temporaire, en mémoire : utilisée par les tests automatiques.
#[cfg(test)]
pub fn open_in_memory() -> Result<Connection, AppError> {
    let connection = Connection::open_in_memory()?;
    prepare(&connection)?;
    Ok(connection)
}

fn prepare(connection: &Connection) -> Result<(), AppError> {
    // SQLite ne vérifie les liens entre tables (les « clés étrangères »)
    // que si on le lui demande, à chaque ouverture.
    connection.pragma_update(None, "foreign_keys", true)?;
    // Si la base est occupée, patienter jusqu'à 3 secondes avant d'abandonner.
    connection.busy_timeout(Duration::from_secs(3))?;
    migrate(connection)
}

/// Le numéro de version de la structure de la base (0 = base neuve).
pub fn schema_version(connection: &Connection) -> Result<i64, AppError> {
    Ok(connection.pragma_query_value(None, "user_version", |row| row.get(0))?)
}

/// Applique, dans l'ordre, les migrations pas encore appliquées.
fn migrate(connection: &Connection) -> Result<(), AppError> {
    let current = schema_version(connection)?;
    let latest = latest_version();

    // Base créée par une version plus récente de l'application : on n'y touche pas.
    if current > latest {
        return Err(AppError::DatabaseTooNew);
    }

    for (index, script) in MIGRATIONS.iter().enumerate() {
        let version = index as i64 + 1;
        if version <= current {
            continue; // déjà appliquée
        }
        // Une transaction : soit toute la migration réussit, soit rien ne change.
        let transaction = connection.unchecked_transaction()?;
        transaction.execute_batch(script)?;
        transaction.pragma_update(None, "user_version", version)?;
        transaction.commit()?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn une_base_neuve_recoit_toutes_les_migrations() {
        let connection = open_in_memory().unwrap();
        assert_eq!(
            schema_version(&connection).unwrap(),
            MIGRATIONS.len() as i64
        );
        let categories: i64 = connection
            .query_row("SELECT COUNT(*) FROM categories", [], |row| row.get(0))
            .unwrap();
        assert_eq!(categories, 5);
    }

    #[test]
    fn rouvrir_la_base_ne_rejoue_pas_les_migrations() {
        let connection = open_in_memory().unwrap();
        // Une deuxième passe ne doit rien faire (sinon CREATE TABLE échouerait).
        migrate(&connection).unwrap();
        assert_eq!(
            schema_version(&connection).unwrap(),
            MIGRATIONS.len() as i64
        );
    }

    #[test]
    fn une_ancienne_base_est_mise_a_jour_sans_perte() {
        // Une base comme celle de l'étape 2 : seulement la migration n° 1.
        let connection = Connection::open_in_memory().unwrap();
        connection.execute_batch(MIGRATIONS[0]).unwrap();
        connection.pragma_update(None, "user_version", 1).unwrap();
        connection
            .execute_batch(
                "INSERT INTO garments (id, name, category, color_name, color_hex)
                 VALUES (1, 'Jean', 'bottom', 'Bleu marine', '#1F2A44');
                 INSERT INTO garment_wears (garment_id, worn_on) VALUES (1, '2026-12-01');",
            )
            .unwrap();

        // À l'ouverture, les migrations suivantes s'appliquent…
        prepare(&connection).unwrap();
        assert_eq!(
            schema_version(&connection).unwrap(),
            MIGRATIONS.len() as i64
        );
        // …et le vêtement est toujours là, à côté des nouvelles tables.
        let count = |table: &str| -> i64 {
            connection
                .query_row(&format!("SELECT COUNT(*) FROM {table}"), [], |row| {
                    row.get(0)
                })
                .unwrap()
        };
        assert_eq!(count("garments"), 1);
        assert_eq!(count("outfits"), 0);
        // Son historique aussi, marqué « noté sans tenue » (from_outfit = 0) :
        // annuler une tenue ne pourra jamais l'effacer.
        let from_outfit: i64 = connection
            .query_row("SELECT from_outfit FROM garment_wears", [], |row| {
                row.get(0)
            })
            .unwrap();
        assert_eq!(count("garment_wears"), 1);
        assert_eq!(from_outfit, 0);
    }

    #[test]
    fn une_base_de_l_etape_4_recoit_la_galerie() {
        // Une base comme celle de l'étape 4 : migrations n° 1 et 2, avec une
        // tenue portée le 1er décembre.
        let connection = Connection::open_in_memory().unwrap();
        connection.execute_batch(MIGRATIONS[0]).unwrap();
        connection.execute_batch(MIGRATIONS[1]).unwrap();
        connection.pragma_update(None, "user_version", 2).unwrap();
        connection
            .execute_batch(
                "INSERT INTO garments (id, name, category, color_name, color_hex)
                 VALUES (1, 'Jean', 'bottom', 'Bleu marine', '#1F2A44');
                 INSERT INTO outfits (id) VALUES (1);
                 INSERT INTO outfit_items (outfit_id, garment_id, slot) VALUES (1, 1, 'bottom');
                 INSERT INTO outfit_days (day, outfit_id, worn) VALUES ('2026-12-01', 1, 1);",
            )
            .unwrap();

        prepare(&connection).unwrap();
        assert_eq!(
            schema_version(&connection).unwrap(),
            MIGRATIONS.len() as i64
        );
        let count = |table: &str| -> i64 {
            connection
                .query_row(&format!("SELECT COUNT(*) FROM {table}"), [], |row| {
                    row.get(0)
                })
                .unwrap()
        };
        // La tenue et son jour sont intacts ; la galerie est vide, prête à servir.
        assert_eq!(count("outfits"), 1);
        assert_eq!(count("outfit_days"), 1);
        assert_eq!(count("looks"), 0);
        assert_eq!(count("moodboards"), 0);
        assert_eq!(count("occasions"), 4);
    }

    #[test]
    fn une_tenue_n_a_qu_un_vetement_par_emplacement() {
        // Garde-fou de la base elle-même, en plus des vérifications de outfits.rs.
        let connection = open_in_memory().unwrap();
        connection
            .execute_batch(
                "INSERT INTO garments (id, name, category, color_name, color_hex) VALUES
                     (1, 'Pull', 'top', 'Vert sapin', '#2F5D50'),
                     (2, 'Chemise', 'top', 'Blanc', '#F5F5F0'),
                     (3, 'Écharpe', 'accessory', 'Jaune moutarde', '#D4A017'),
                     (4, 'Sac', 'accessory', 'Camel', '#C19A6B');
                 INSERT INTO outfits (id) VALUES (1);
                 INSERT INTO outfit_items (outfit_id, garment_id, slot) VALUES
                     (1, 1, 'top'), (1, 3, 'accessory'), (1, 4, 'accessory');",
            )
            .unwrap();
        // Deux accessoires : permis (ci-dessus). Un deuxième haut : refusé.
        assert!(connection
            .execute(
                "INSERT INTO outfit_items (outfit_id, garment_id, slot) VALUES (1, 2, 'top')",
                [],
            )
            .is_err());
    }

    #[test]
    fn refuse_une_base_venue_du_futur() {
        let connection = open_in_memory().unwrap();
        connection.pragma_update(None, "user_version", 999).unwrap();
        assert!(matches!(
            migrate(&connection),
            Err(AppError::DatabaseTooNew)
        ));
    }
}
