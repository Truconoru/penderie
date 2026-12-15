//! Les exemples : 13 vêtements, 4 looks et un moodboard, pour découvrir
//! l'application avant d'avoir numérisé ses propres vêtements.
//!
//! - Ils sont ajoutés automatiquement au tout premier lancement (une seule fois).
//! - On peut les retirer d'un clic (bouton « Retirer les exemples ») :
//!   ils ne reviennent plus, sauf si on clique sur « Charger des exemples ».
//! - Ils sont marqués dans la base (`is_sample = 1`), ce qui permet de les
//!   retirer sans jamais toucher à tes vrais vêtements ni à tes looks.

use std::path::Path;

use rusqlite::{params, Connection, OptionalExtension};

use crate::colors;
use crate::error::AppError;
use crate::garments::{self, GarmentInput};
use crate::looks::{self, LookInput};
use crate::moodboards;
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

/// Un look d'exemple (étape 5), formé de vêtements d'exemple.
struct SampleLook {
    name: &'static str,
    /// Ses vêtements, désignés par le nom de leur image (champ `file` ci-dessus).
    pieces: &'static [&'static str],
    /// Codes des occasions (table `occasions`).
    occasions: &'static [&'static str],
    is_favorite: bool,
    /// Il y a combien de jours il a été porté (vide = jamais : c'est une « idée »).
    worn_days_ago: &'static [u32],
    /// Vrai s'il est rangé dans le moodboard d'exemple.
    in_moodboard: bool,
}

/// Les looks d'exemple, dans l'ordre d'affichage de la galerie.
const SAMPLE_LOOKS: &[SampleLook] = &[
    SampleLook {
        name: "Bureau chic",
        pieces: &[
            "blazer-gris",
            "chemise-en-jean",
            "chino-kaki",
            "bottines-marron",
            "sac-cuir-camel",
        ],
        occasions: &["office"],
        is_favorite: true,
        worn_days_ago: &[5, 12],
        in_moodboard: false,
    },
    SampleLook {
        name: "Balade au marché",
        pieces: &[
            "trench-beige",
            "t-shirt-blanc",
            "jean-brut",
            "baskets-blanches",
        ],
        occasions: &["weekend"],
        is_favorite: false,
        worn_days_ago: &[30],
        in_moodboard: false,
    },
    SampleLook {
        name: "Dîner en ville",
        pieces: &[
            "blazer-gris",
            "pull-col-roule",
            "pantalon-velours",
            "bottines-marron",
        ],
        occasions: &["evening"],
        is_favorite: true,
        worn_days_ago: &[],
        in_moodboard: true,
    },
    SampleLook {
        name: "Week-end au chalet",
        pieces: &[
            "manteau-camel",
            "pull-col-roule",
            "jean-brut",
            "bottines-marron",
            "echarpe-moutarde",
        ],
        occasions: &["weekend"],
        is_favorite: false,
        worn_days_ago: &[],
        in_moodboard: true,
    },
];

/// Le nom du moodboard d'exemple (il regroupe les looks marqués `in_moodboard`).
const SAMPLE_MOODBOARD: &str = "Envies d'hiver";

/// Réglage interne qui retient que les exemples ont déjà été proposés.
const OFFERED_KEY: &str = "samples_offered";
/// Même chose pour les looks d'exemple (ajoutés à l'étape 5).
const LOOKS_OFFERED_KEY: &str = "sample_looks_offered";
/// Retient que les images d'exemple recadrées (étape 5) ont remplacé les anciennes.
const PHOTOS_UPDATED_KEY: &str = "sample_photos_cropped";

/// Nom du fichier photo d'un exemple dans data/photos/ (ex. « exemple-jean-brut.png »).
fn photo_file_name(file: &str) -> String {
    format!("exemple-{file}.png")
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
        add_sample_looks(&transaction)?;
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

/// Retire tous les exemples : vêtements (fiches, historiques et images),
/// looks et moodboard d'exemple. Renvoie le nombre de vêtements retirés.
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
    // Les tenues qui contenaient des exemples sont rangées (voir outfits::tidy) :
    // les looks d'exemple disparaissent avec leurs vêtements.
    outfits::tidy(&transaction)?;
    // Le moodboard d'exemple disparaît s'il est vide. Si tu y as rangé tes
    // propres looks, il est gardé et devient le tien.
    transaction.execute(
        "DELETE FROM moodboards
         WHERE is_sample = 1 AND id NOT IN (SELECT moodboard_id FROM moodboard_looks)",
        [],
    )?;
    transaction.execute(
        "UPDATE moodboards SET is_sample = 0 WHERE is_sample = 1",
        [],
    )?;
    transaction.commit()?;

    for file_name in photo_files {
        garments::delete_photo_quietly(photos_dir, &file_name);
    }
    Ok(removed)
}

/// Au tout premier lancement (garde-robe vide), ajoute les exemples.
/// Ne le fait qu'une fois : si on retire les exemples, ils ne reviennent pas.
pub fn load_on_first_launch(connection: &Connection, photos_dir: &Path) -> Result<(), AppError> {
    // Depuis l'étape 5, les images d'exemple sont recadrées (voir
    // samples/LISEZMOI.md) : celles qu'une version précédente a déjà écrites
    // dans data/photos/ sont remplacées, une seule fois.
    if !is_marked(connection, PHOTOS_UPDATED_KEY)? {
        refresh_sample_photos(connection, photos_dir)?;
        mark(connection, PHOTOS_UPDATED_KEY)?;
    }
    if !is_marked(connection, OFFERED_KEY)? {
        let wardrobe_is_empty: bool =
            connection.query_row("SELECT NOT EXISTS (SELECT 1 FROM garments)", [], |row| {
                row.get(0)
            })?;
        if wardrobe_is_empty {
            load(connection, photos_dir)?;
        }
        mark(connection, OFFERED_KEY)?;
    }
    // Une garde-robe créée avant l'étape 5 a peut-être déjà les vêtements
    // d'exemple, mais pas encore les looks : ils sont ajoutés, une seule fois.
    if !is_marked(connection, LOOKS_OFFERED_KEY)? {
        let transaction = connection.unchecked_transaction()?;
        add_sample_looks(&transaction)?;
        mark(&transaction, LOOKS_OFFERED_KEY)?;
        transaction.commit()?;
    }
    Ok(())
}

/// Réécrit les images des vêtements d'exemple encore présents avec celles de
/// l'application. Ce ne sont que nos images (« exemple-….png »), jamais tes
/// photos ; une image qui ne peut pas être écrite reste telle quelle.
fn refresh_sample_photos(connection: &Connection, photos_dir: &Path) -> Result<(), AppError> {
    for sample in SAMPLES {
        let file_name = photo_file_name(sample.file);
        let present: bool = connection.query_row(
            "SELECT EXISTS (SELECT 1 FROM garments WHERE is_sample = 1 AND photo_file = ?1)",
            [&file_name],
            |row| row.get(0),
        )?;
        if present {
            if let Err(error) = std::fs::write(photos_dir.join(&file_name), sample.image) {
                eprintln!("Image d'exemple {file_name} non mise à jour : {error}");
            }
        }
    }
    Ok(())
}

/// Vrai si ce réglage interne a déjà été noté (voir OFFERED_KEY).
fn is_marked(connection: &Connection, key: &str) -> Result<bool, AppError> {
    Ok(connection.query_row(
        "SELECT EXISTS (SELECT 1 FROM settings WHERE key = ?1)",
        [key],
        |row| row.get(0),
    )?)
}

/// Note ce réglage interne (avec la valeur « 1 »).
fn mark(connection: &Connection, key: &str) -> Result<(), AppError> {
    connection.execute(
        "INSERT INTO settings (key, value) VALUES (?1, '1') ON CONFLICT (key) DO NOTHING",
        [key],
    )?;
    Ok(())
}

fn write_images(photos_dir: &Path, written: &mut Vec<String>) -> Result<(), AppError> {
    for sample in SAMPLES {
        let file_name = photo_file_name(sample.file);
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
    let id = garments::insert(
        connection,
        &input,
        Some(&photo_file_name(sample.file)),
        true,
    )?;

    // Dates de création décalées d'une minute : l'ordre d'affichage reste
    // celui de la liste SAMPLES (le plus récent est affiché en premier).
    connection.execute(
        "UPDATE garments
         SET created_at = datetime('now', 'localtime', ?1), updated_at = datetime('now', 'localtime', ?1)
         WHERE id = ?2",
        params![format!("-{position} minutes"), id],
    )?;

    // Historique : les jours où il a été porté (voir history_days_ago).
    for days_ago in history_days_ago(sample) {
        connection.execute(
            "INSERT OR IGNORE INTO garment_wears (garment_id, worn_on)
             VALUES (?1, date('now', 'localtime', ?2))",
            params![id, format!("-{days_ago} days")],
        )?;
    }
    Ok(())
}

/// Les jours où un exemple a été porté, comptés en « il y a N jours » :
/// espacés régulièrement sur environ six mois, le plus récent il y a
/// `last_worn_days_ago` jours. `checked_div` évite la division par zéro :
/// un vêtement jamais porté n'a pas d'historique.
fn history_days_ago(sample: &Sample) -> Vec<u32> {
    let Some(spacing) = 180_u32.checked_div(sample.wears) else {
        return Vec::new();
    };
    let spacing = spacing.max(3);
    (0..sample.wears)
        .map(|index| sample.last_worn_days_ago + index * spacing)
        .collect()
}

/// Ajoute les looks d'exemple et le moodboard d'exemple, sauf s'il y a déjà
/// des looks d'exemple. Un look n'est ajouté que si tous ses vêtements
/// d'exemple sont là (on a pu en supprimer). Les jours où il a été porté sont
/// notés dans le planning, comme si tu l'avais fait toi-même.
/// N'ouvre pas de transaction : l'appelant le fait. Renvoie le nombre de looks ajoutés.
fn add_sample_looks(connection: &Connection) -> Result<usize, AppError> {
    let already_there: bool = connection.query_row(
        "SELECT EXISTS (SELECT 1 FROM looks WHERE is_sample = 1)",
        [],
        |row| row.get(0),
    )?;
    if already_there {
        return Ok(0);
    }

    let mut added = 0;
    let mut moodboard_looks: Vec<i64> = Vec::new();
    for (position, sample) in SAMPLE_LOOKS.iter().enumerate() {
        let Some(garment_ids) = sample_garment_ids(connection, sample.pieces)? else {
            continue; // un de ses vêtements a été supprimé
        };
        let pieces = match outfits::check_pieces(connection, &garment_ids) {
            Ok(pieces) => pieces,
            // Un vêtement a changé de catégorie (il y aurait deux hauts…) : on passe.
            Err(AppError::Invalid(_)) => continue,
            Err(error) => return Err(error),
        };
        let outfit_id = outfits::find_or_create(connection, &pieces)?;
        if looks::look_of_outfit(connection, outfit_id)?.is_some() {
            continue; // tu as déjà enregistré cette tenue dans la galerie
        }
        let input = LookInput {
            name: sample.name.to_string(),
            occasions: sample
                .occasions
                .iter()
                .map(|code| code.to_string())
                .collect(),
            is_favorite: sample.is_favorite,
            moodboard_ids: Vec::new(),
        };
        let look_id = looks::insert(connection, outfit_id, &input, true)?;
        // Dates décalées d'une minute, comme pour les vêtements : la galerie
        // affiche les looks dans l'ordre de la liste SAMPLE_LOOKS.
        connection.execute(
            "UPDATE looks SET created_at = datetime('now', 'localtime', ?1) WHERE id = ?2",
            params![format!("-{position} minutes"), look_id],
        )?;

        for days_ago in sample.worn_days_ago {
            let day: String = connection.query_row(
                "SELECT date('now', 'localtime', ?1)",
                [format!("-{days_ago} days")],
                |row| row.get(0),
            )?;
            // Porté ce jour-là : dans le planning, et dans l'historique de ses
            // vêtements (sans compter deux fois un jour déjà noté).
            connection.execute(
                "INSERT INTO outfit_days (day, outfit_id, worn) VALUES (?1, ?2, 1)
                 ON CONFLICT (day, outfit_id) DO UPDATE SET worn = 1",
                params![day, outfit_id],
            )?;
            outfits::record_wears(connection, outfit_id, &day)?;
        }
        if sample.in_moodboard {
            moodboard_looks.push(look_id);
        }
        added += 1;
    }

    if !moodboard_looks.is_empty() {
        match moodboards::insert(connection, SAMPLE_MOODBOARD, true) {
            Ok(moodboard_id) => {
                // Dates d'ajout décalées : le premier de la liste est affiché en premier.
                for (position, look_id) in moodboard_looks.iter().enumerate() {
                    connection.execute(
                        "INSERT INTO moodboard_looks (moodboard_id, look_id, added_at)
                         VALUES (?1, ?2, datetime('now', 'localtime', ?3))",
                        params![moodboard_id, look_id, format!("-{position} minutes")],
                    )?;
                }
            }
            // Un de tes moodboards porte déjà ce nom : on n'en crée pas un deuxième.
            Err(AppError::Invalid(_)) => {}
            Err(error) => return Err(error),
        }
    }
    Ok(added)
}

/// Les numéros des vêtements d'exemple désignés par le nom de leur image
/// (il ne change jamais, même si tu renommes le vêtement), ou rien s'il en
/// manque un.
fn sample_garment_ids(
    connection: &Connection,
    files: &[&str],
) -> Result<Option<Vec<i64>>, AppError> {
    let mut ids = Vec::new();
    for file in files {
        let id: Option<i64> = connection
            .query_row(
                "SELECT id FROM garments WHERE is_sample = 1 AND photo_file = ?1",
                [photo_file_name(file)],
                |row| row.get(0),
            )
            .optional()?;
        match id {
            Some(id) => ids.push(id),
            None => return Ok(None),
        }
    }
    Ok(Some(ids))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{dates, db};
    use std::collections::BTreeSet;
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
        // La date d'il y a N jours.
        let day = |days_ago: u32| -> String {
            connection
                .query_row(
                    "SELECT date('now', 'localtime', ?1)",
                    [format!("-{days_ago} days")],
                    |row| row.get(0),
                )
                .unwrap()
        };

        for sample in SAMPLES {
            let garment = list
                .iter()
                .find(|garment| garment.name == sample.name)
                .unwrap();
            // Les jours de son historique, plus ceux des looks d'exemple portés
            // où il figure. Un jour présent des deux côtés ne compte qu'une fois.
            let mut days: BTreeSet<u32> = history_days_ago(sample).into_iter().collect();
            for look in SAMPLE_LOOKS {
                if look.pieces.contains(&sample.file) {
                    days.extend(look.worn_days_ago);
                }
            }
            assert_eq!(garment.wear_count, days.len() as i64, "{}", sample.name);
            // Le plus petit « il y a N jours » est le dernier jour porté.
            assert_eq!(
                garment.last_worn_on,
                days.first().map(|&days_ago| day(days_ago)),
                "{}",
                sample.name
            );
        }
        // Les baskets ont été portées aujourd'hui ; l'écharpe, jamais.
        let worn = |name: &str| list.iter().find(|garment| garment.name == name).unwrap();
        assert_eq!(worn("Baskets blanches").last_worn_on, Some(day(0)));
        assert_eq!(worn("Écharpe moutarde").wear_count, 0);
        std::fs::remove_dir_all(&photos).unwrap();
    }

    #[test]
    fn les_looks_d_exemple() {
        let connection = db::open_in_memory().unwrap();
        let photos = temp_photos("looks");
        load(&connection, &photos).unwrap();
        let today = dates::today(&connection).unwrap();

        let list = looks::list(&connection, &photos, &today).unwrap();
        assert_eq!(list.len(), SAMPLE_LOOKS.len()); // aucun n'a été sauté
        for (look, sample) in list.iter().zip(SAMPLE_LOOKS) {
            assert_eq!(look.name, sample.name); // même ordre que SAMPLE_LOOKS
            assert!(look.is_sample);
            assert_eq!(look.is_favorite, sample.is_favorite);
            assert_eq!(look.pieces.len(), sample.pieces.len());
            assert_eq!(look.wear_count, sample.worn_days_ago.len() as i64);
            // Les images des exemples sont là : leur taille est connue.
            assert!(look.pieces.iter().all(|piece| piece.photo_width.is_some()));
        }
        // De quoi essayer chaque filtre : des favoris, des idées, plusieurs occasions.
        assert!(list.iter().any(|look| look.is_favorite));
        assert!(list.iter().any(|look| look.wear_count == 0));

        let boards = moodboards::list(&connection).unwrap();
        assert_eq!(boards.len(), 1);
        assert_eq!(boards[0].name, SAMPLE_MOODBOARD);
        assert!(boards[0].is_sample);
        let names: Vec<&str> = boards[0]
            .look_ids
            .iter()
            .map(|id| {
                list.iter()
                    .find(|look| look.id == *id)
                    .unwrap()
                    .name
                    .as_str()
            })
            .collect();
        let expected: Vec<&str> = SAMPLE_LOOKS
            .iter()
            .filter(|look| look.in_moodboard)
            .map(|look| look.name)
            .collect();
        assert_eq!(names, expected);
        std::fs::remove_dir_all(&photos).unwrap();
    }

    #[test]
    fn retirer_les_exemples_retire_leurs_looks() {
        let connection = db::open_in_memory().unwrap();
        let photos = temp_photos("retirer-looks");
        load(&connection, &photos).unwrap();
        let today = dates::today(&connection).unwrap();
        remove(&connection, &photos).unwrap();
        // Plus de looks, de moodboard, ni de tenues dans le planning.
        let count = |table: &str| -> i64 {
            connection
                .query_row(&format!("SELECT COUNT(*) FROM {table}"), [], |row| {
                    row.get(0)
                })
                .unwrap()
        };
        assert_eq!(count("looks"), 0);
        assert_eq!(count("moodboards"), 0);
        assert_eq!(count("outfits"), 0);
        assert_eq!(count("outfit_days"), 0);

        // On recharge, et on range un look à toi dans le moodboard d'exemple.
        load(&connection, &photos).unwrap();
        let mine = GarmentInput {
            name: "Mon pull".into(),
            category: "top".into(),
            brand: None,
            color_name: "Noir".into(),
            color_hex: "#1E1E1E".into(),
            seasons: vec![],
            tags: vec![],
        };
        let mine = garments::create(&connection, &mine, None).unwrap();
        let board = moodboards::list(&connection).unwrap()[0].id;
        let details = LookInput {
            name: "Mon look".into(),
            occasions: vec![],
            is_favorite: false,
            moodboard_ids: vec![board],
        };
        looks::save(&connection, &photos, &[mine], &details, &today).unwrap();

        // Ton look reste ; le moodboard aussi, et il devient le tien.
        remove(&connection, &photos).unwrap();
        let list = looks::list(&connection, &photos, &today).unwrap();
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].name, "Mon look");
        let boards = moodboards::list(&connection).unwrap();
        assert_eq!(boards.len(), 1);
        assert!(!boards[0].is_sample);
        assert_eq!(boards[0].look_ids, vec![list[0].id]);
        std::fs::remove_dir_all(&photos).unwrap();
    }

    #[test]
    fn les_images_d_exemple_sont_remplacees_une_fois() {
        let connection = db::open_in_memory().unwrap();
        let photos = temp_photos("images");
        // Comme avant l'étape 5 : les exemples sont là, avec une ancienne image.
        load(&connection, &photos).unwrap();
        let jean = photos.join(photo_file_name("jean-brut"));
        std::fs::write(&jean, b"ancienne image").unwrap();

        load_on_first_launch(&connection, &photos).unwrap();
        let sample = SAMPLES
            .iter()
            .find(|sample| sample.file == "jean-brut")
            .unwrap();
        assert_eq!(std::fs::read(&jean).unwrap(), sample.image);

        // Une seule fois : au lancement suivant, on ne touche plus à rien.
        std::fs::write(&jean, b"ancienne image").unwrap();
        load_on_first_launch(&connection, &photos).unwrap();
        assert_eq!(std::fs::read(&jean).unwrap(), b"ancienne image");
        std::fs::remove_dir_all(&photos).unwrap();
    }

    #[test]
    fn une_garde_robe_de_l_etape_4_recoit_les_looks_d_exemple() {
        let connection = db::open_in_memory().unwrap();
        let photos = temp_photos("etape4");
        // Comme à l'étape 4 : les vêtements d'exemple, déjà proposés, mais
        // ni looks ni moodboard.
        load(&connection, &photos).unwrap();
        connection
            .execute_batch(
                "DELETE FROM moodboards;
                 DELETE FROM outfits;
                 INSERT INTO settings (key, value) VALUES ('samples_offered', '1');",
            )
            .unwrap();

        load_on_first_launch(&connection, &photos).unwrap();
        let today = dates::today(&connection).unwrap();
        let list = looks::list(&connection, &photos, &today).unwrap();
        assert_eq!(list.len(), SAMPLE_LOOKS.len());

        // Une seule fois : un look retiré ne revient pas au lancement suivant.
        looks::delete(&connection, list[0].id).unwrap();
        load_on_first_launch(&connection, &photos).unwrap();
        assert_eq!(
            looks::list(&connection, &photos, &today).unwrap().len(),
            SAMPLE_LOOKS.len() - 1
        );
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
