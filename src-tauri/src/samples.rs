//! Les vêtements d'exemple : 13 fiches pour découvrir l'application avant
//! d'avoir numérisé ses propres vêtements.
//!
//! - Ils sont ajoutés automatiquement au tout premier lancement (une seule fois).
//! - On peut les retirer d'un clic (bouton « Retirer les exemples ») :
//!   ils ne reviennent plus, sauf si on clique sur « Charger des exemples ».
//! - Ils sont marqués dans la base (`is_sample = 1`), ce qui permet de les
//!   retirer sans jamais toucher à tes vrais vêtements.

use std::path::Path;

use rusqlite::{params, Connection};

use crate::colors;
use crate::error::AppError;
use crate::garments::{self, GarmentInput};
use crate::outfits;

/// La description d'un vêtement d'exemple.
struct Sample {
    /// Nom de l'image, sans extension (dans src-tauri/samples/).
    file: &'static str,
    /// L'image elle-même : `include_bytes!` la copie dans l'exécutable.
    image: &'static [u8],
    name: &'static str,
    category: &'static str,
    /// Nom d'une couleur de la palette (colors.rs).
    color: &'static str,
    seasons: &'static [&'static str],
    tags: &'static [&'static str],
    /// Nombre de jours où il a été porté (0 = jamais).
    wears: u32,
    /// Il y a combien de jours il a été porté pour la dernière fois.
    last_worn_days_ago: u32,
}

const ALL_SEASONS: &[&str] = &["spring", "summer", "autumn", "winter"];

/// Les exemples, dans l'ordre d'affichage.
const SAMPLES: &[Sample] = &[
    Sample {
        file: "t-shirt-blanc",
        image: include_bytes!("../samples/t-shirt-blanc.png"),
        name: "T-shirt blanc",
        category: "top",
        color: "Blanc",
        seasons: &["spring", "summer"],
        tags: &["basique", "coton"],
        wears: 14,
        last_worn_days_ago: 2,
    },
    Sample {
        file: "chemise-en-jean",
        image: include_bytes!("../samples/chemise-en-jean.png"),
        name: "Chemise en jean",
        category: "top",
        color: "Bleu jean",
        seasons: &["spring", "autumn", "winter"],
        tags: &["décontracté", "denim"],
        wears: 7,
        last_worn_days_ago: 9,
    },
    Sample {
        file: "pull-col-roule",
        image: include_bytes!("../samples/pull-col-roule.png"),
        name: "Pull col roulé",
        category: "top",
        color: "Vert sapin",
        seasons: &["autumn", "winter"],
        tags: &["laine", "chaud"],
        wears: 6,
        last_worn_days_ago: 4,
    },
    Sample {
        file: "jean-brut",
        image: include_bytes!("../samples/jean-brut.png"),
        name: "Jean brut",
        category: "bottom",
        color: "Bleu marine",
        seasons: ALL_SEASONS,
        tags: &["basique", "denim"],
        wears: 22,
        last_worn_days_ago: 1,
    },
    Sample {
        file: "chino-kaki",
        image: include_bytes!("../samples/chino-kaki.png"),
        name: "Chino kaki",
        category: "bottom",
        color: "Kaki",
        seasons: &["spring", "summer"],
        tags: &["bureau"],
        wears: 5,
        last_worn_days_ago: 45,
    },
    Sample {
        file: "pantalon-velours",
        image: include_bytes!("../samples/pantalon-velours.png"),
        name: "Pantalon en velours",
        category: "bottom",
        color: "Bordeaux",
        seasons: &["autumn", "winter"],
        tags: &["velours", "chaud"],
        wears: 3,
        last_worn_days_ago: 20,
    },
    Sample {
        file: "blazer-gris",
        image: include_bytes!("../samples/blazer-gris.png"),
        name: "Blazer gris",
        category: "outerwear",
        color: "Gris anthracite",
        seasons: &["spring", "autumn", "winter"],
        tags: &["bureau", "habillé"],
        wears: 3,
        last_worn_days_ago: 12,
    },
    Sample {
        file: "trench-beige",
        image: include_bytes!("../samples/trench-beige.png"),
        name: "Trench beige",
        category: "outerwear",
        color: "Beige",
        seasons: &["spring", "autumn"],
        tags: &["pluie"],
        wears: 8,
        last_worn_days_ago: 30,
    },
    Sample {
        file: "manteau-camel",
        image: include_bytes!("../samples/manteau-camel.png"),
        name: "Manteau en laine",
        category: "outerwear",
        color: "Camel",
        seasons: &["autumn", "winter"],
        tags: &["laine", "chaud"],
        wears: 10,
        last_worn_days_ago: 1,
    },
    Sample {
        file: "baskets-blanches",
        image: include_bytes!("../samples/baskets-blanches.png"),
        name: "Baskets blanches",
        category: "shoes",
        color: "Blanc",
        seasons: &["spring", "summer", "autumn"],
        tags: &["confort", "basique"],
        wears: 30,
        last_worn_days_ago: 0,
    },
    Sample {
        file: "bottines-marron",
        image: include_bytes!("../samples/bottines-marron.png"),
        name: "Bottines Chelsea",
        category: "shoes",
        color: "Marron",
        seasons: &["autumn", "winter"],
        tags: &["cuir"],
        wears: 9,
        last_worn_days_ago: 5,
    },
    Sample {
        file: "echarpe-moutarde",
        image: include_bytes!("../samples/echarpe-moutarde.png"),
        name: "Écharpe moutarde",
        category: "accessory",
        color: "Jaune moutarde",
        seasons: &["autumn", "winter"],
        tags: &["laine"],
        wears: 0,
        last_worn_days_ago: 0,
    },
    Sample {
        file: "sac-cuir-camel",
        image: include_bytes!("../samples/sac-cuir-camel.png"),
        name: "Sac en cuir",
        category: "accessory",
        color: "Camel",
        seasons: ALL_SEASONS,
        tags: &["cuir", "bureau"],
        wears: 11,
        last_worn_days_ago: 3,
    },
];

/// Réglage interne qui retient que les exemples ont déjà été proposés.
const OFFERED_KEY: &str = "samples_offered";

/// Nom du fichier photo d'un exemple dans data/photos/ (ex. « exemple-jean-brut.png »).
fn photo_file_name(sample: &Sample) -> String {
    format!("exemple-{}.png", sample.file)
}

/// Vrai si des vêtements d'exemple sont présents.
pub fn has_samples(connection: &Connection) -> Result<bool, AppError> {
    Ok(connection.query_row(
        "SELECT EXISTS (SELECT 1 FROM garments WHERE is_sample = 1)",
        [],
        |row| row.get(0),
    )?)
}

/// Ajoute les vêtements d'exemple (sauf s'ils sont déjà là).
/// Renvoie le nombre de vêtements ajoutés.
pub fn load(connection: &Connection, photos_dir: &Path) -> Result<usize, AppError> {
    if has_samples(connection)? {
        return Ok(0);
    }
    std::fs::create_dir_all(photos_dir)?;

    // 1) Écrire les images dans data/photos/.
    let mut written: Vec<String> = Vec::new();
    let result = write_images(photos_dir, &mut written).and_then(|()| {
        // 2) Ajouter les fiches, toutes dans UNE transaction : en cas de
        //    problème, aucune fiche n'est ajoutée.
        let transaction = connection.unchecked_transaction()?;
        for (position, sample) in SAMPLES.iter().enumerate() {
            insert_sample(&transaction, position, sample)?;
        }
        transaction.commit()?;
        Ok(())
    });

    // En cas d'échec, on retire les images déjà écrites : on ne laisse rien à moitié.
    if let Err(error) = result {
        for file_name in &written {
            let _ = std::fs::remove_file(photos_dir.join(file_name));
        }
        return Err(error);
    }
    Ok(SAMPLES.len())
}

/// Retire tous les vêtements d'exemple (fiches, historiques et images).
/// Renvoie le nombre de vêtements retirés.
pub fn remove(connection: &Connection, photos_dir: &Path) -> Result<usize, AppError> {
    let photo_files: Vec<String> = {
        let mut statement = connection.prepare(
            "SELECT photo_file FROM garments WHERE is_sample = 1 AND photo_file IS NOT NULL",
        )?;
        let rows = statement.query_map([], |row| row.get(0))?;
        rows.collect::<Result<_, _>>()?
    };

    let transaction = connection.unchecked_transaction()?;
    let removed = transaction.execute("DELETE FROM garments WHERE is_sample = 1", [])?;
    garments::remove_unused_tags(&transaction)?;
    // Les tenues qui contenaient des exemples sont rangées (voir outfits::tidy).
    outfits::tidy(&transaction)?;
    transaction.commit()?;

    for file_name in photo_files {
        garments::delete_photo_quietly(photos_dir, &file_name);
    }
    Ok(removed)
}

/// Au tout premier lancement (garde-robe vide), ajoute les exemples.
/// Ne le fait qu'une fois : si on retire les exemples, ils ne reviennent pas.
pub fn load_on_first_launch(connection: &Connection, photos_dir: &Path) -> Result<(), AppError> {
    let already_offered: bool = connection.query_row(
        "SELECT EXISTS (SELECT 1 FROM settings WHERE key = ?1)",
        [OFFERED_KEY],
        |row| row.get(0),
    )?;
    if already_offered {
        return Ok(());
    }
    let wardrobe_is_empty: bool =
        connection.query_row("SELECT NOT EXISTS (SELECT 1 FROM garments)", [], |row| {
            row.get(0)
        })?;
    if wardrobe_is_empty {
        load(connection, photos_dir)?;
    }
    connection.execute(
        "INSERT INTO settings (key, value) VALUES (?1, '1') ON CONFLICT (key) DO NOTHING",
        [OFFERED_KEY],
    )?;
    Ok(())
}

fn write_images(photos_dir: &Path, written: &mut Vec<String>) -> Result<(), AppError> {
    for sample in SAMPLES {
        let file_name = photo_file_name(sample);
        std::fs::write(photos_dir.join(&file_name), sample.image)?;
        written.push(file_name);
    }
    Ok(())
}

/// Ajoute la fiche d'un exemple, avec ses dates et son historique.
fn insert_sample(
    connection: &Connection,
    position: usize,
    sample: &Sample,
) -> Result<(), AppError> {
    let color = colors::find(sample.color).ok_or_else(|| {
        AppError::Invalid(format!("Couleur d'exemple inconnue : {}", sample.color))
    })?;
    let input = GarmentInput {
        name: sample.name.to_string(),
        category: sample.category.to_string(),
        brand: None,
        color_name: color.name.to_string(),
        color_hex: color.hex.to_string(),
        seasons: sample
            .seasons
            .iter()
            .map(|season| season.to_string())
            .collect(),
        tags: sample.tags.iter().map(|tag| tag.to_string()).collect(),
    };
    let id = garments::insert(connection, &input, Some(&photo_file_name(sample)), true)?;

    // Dates de création décalées d'une minute : l'ordre d'affichage reste
    // celui de la liste SAMPLES (le plus récent est affiché en premier).
    connection.execute(
        "UPDATE garments
         SET created_at = datetime('now', 'localtime', ?1), updated_at = datetime('now', 'localtime', ?1)
         WHERE id = ?2",
        params![format!("-{position} minutes"), id],
    )?;

    // Historique : des jours portés espacés régulièrement (sur environ six mois),
    // le plus récent il y a `last_worn_days_ago` jours. `checked_div` évite la
    // division par zéro : pour un vêtement jamais porté, il n'y a rien à ajouter.
    if let Some(spacing) = 180_u32.checked_div(sample.wears) {
        let spacing = spacing.max(3);
        for index in 0..sample.wears {
            let days_ago = sample.last_worn_days_ago + index * spacing;
            connection.execute(
                "INSERT OR IGNORE INTO garment_wears (garment_id, worn_on)
                 VALUES (?1, date('now', 'localtime', ?2))",
                params![id, format!("-{days_ago} days")],
            )?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db;
    use std::path::PathBuf;

    /// Un dossier photos temporaire, propre à chaque test.
    fn temp_photos(test_name: &str) -> PathBuf {
        let folder =
            std::env::temp_dir().join(format!("penderie-test-{}-{test_name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&folder);
        folder
    }

    #[test]
    fn charge_les_exemples_une_seule_fois() {
        let connection = db::open_in_memory().unwrap();
        let photos = temp_photos("charge");
        assert_eq!(load(&connection, &photos).unwrap(), SAMPLES.len());
        assert_eq!(load(&connection, &photos).unwrap(), 0); // déjà là : rien n'est ajouté

        let list = garments::list(&connection, &photos, None).unwrap();
        assert_eq!(list.len(), SAMPLES.len());
        assert!(list.iter().all(|garment| garment.is_sample));
        // Même ordre que la liste SAMPLES.
        assert_eq!(list[0].name, SAMPLES[0].name);
        // Chaque image a bien été écrite.
        for garment in &list {
            assert!(Path::new(garment.photo_path.as_ref().unwrap()).is_file());
        }
        std::fs::remove_dir_all(&photos).unwrap();
    }

    #[test]
    fn les_compteurs_des_exemples_sont_justes() {
        let connection = db::open_in_memory().unwrap();
        let photos = temp_photos("compteurs");
        load(&connection, &photos).unwrap();
        let list = garments::list(&connection, &photos, None).unwrap();
        let today: String = connection
            .query_row("SELECT date('now', 'localtime')", [], |row| row.get(0))
            .unwrap();

        for sample in SAMPLES {
            let garment = list
                .iter()
                .find(|garment| garment.name == sample.name)
                .unwrap();
            assert_eq!(
                garment.wear_count,
                i64::from(sample.wears),
                "{}",
                sample.name
            );
            if sample.wears == 0 {
                assert_eq!(garment.last_worn_on, None);
            }
        }
        let baskets = list
            .iter()
            .find(|garment| garment.name == "Baskets blanches")
            .unwrap();
        assert_eq!(baskets.last_worn_on.as_deref(), Some(today.as_str()));
        std::fs::remove_dir_all(&photos).unwrap();
    }

    #[test]
    fn retirer_les_exemples_ne_touche_pas_aux_vrais_vetements() {
        let connection = db::open_in_memory().unwrap();
        let photos = temp_photos("retirer");
        load(&connection, &photos).unwrap();
        let mine = GarmentInput {
            name: "Mon manteau".into(),
            category: "outerwear".into(),
            brand: None,
            color_name: "Noir".into(),
            color_hex: "#1E1E1E".into(),
            seasons: vec!["winter".into()],
            tags: vec!["laine".into()], // étiquette aussi utilisée par un exemple
        };
        garments::create(&connection, &mine, None).unwrap();

        assert_eq!(remove(&connection, &photos).unwrap(), SAMPLES.len());
        let list = garments::list(&connection, &photos, None).unwrap();
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].name, "Mon manteau");
        assert_eq!(list[0].tags, vec!["laine"]); // l'étiquette partagée est conservée
        assert!(!has_samples(&connection).unwrap());
        // Les images des exemples ont été effacées.
        assert_eq!(std::fs::read_dir(&photos).unwrap().count(), 0);
        std::fs::remove_dir_all(&photos).unwrap();
    }

    #[test]
    fn premier_lancement_une_seule_fois() {
        let connection = db::open_in_memory().unwrap();
        let photos = temp_photos("premier");
        load_on_first_launch(&connection, &photos).unwrap();
        assert!(has_samples(&connection).unwrap());

        // On retire les exemples, puis on « relance » : ils ne reviennent pas.
        remove(&connection, &photos).unwrap();
        load_on_first_launch(&connection, &photos).unwrap();
        assert!(!has_samples(&connection).unwrap());
        std::fs::remove_dir_all(&photos).unwrap();
    }
}
