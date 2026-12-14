//! Lire une photo : vérifier son format, la décoder, la remettre à l'endroit
//! et la réduire à une taille de travail raisonnable.
//!
//! La photo arrive sous forme d'octets (le contenu brut du fichier) : depuis
//! un fichier choisi, un glisser-déposer ou la webcam. Penderie ne reçoit
//! jamais le chemin du fichier, seulement son contenu.

use std::io::Cursor;

use image::metadata::Orientation;
use image::{
    imageops::FilterType, DynamicImage, GrayImage, ImageDecoder, ImageError, ImageFormat,
    ImageReader, Limits, Luma, RgbImage,
};

use crate::error::AppError;

/// Poids maximal d'une photo (50 Mo). Une photo de téléphone pèse 2 à 8 Mo.
pub const MAX_BYTES: usize = 50 * 1024 * 1024;

/// Plus grand côté de l'image de travail, en pixels. Une photo de téléphone
/// (4000 × 3000) est réduite à 1280 × 960 : c'est assez pour un beau
/// détourage, et bien plus rapide à traiter.
pub const WORKING_SIZE: u32 = 1280;

/// En dessous, la photo est trop petite pour être détourée correctement.
const MIN_SIZE: u32 = 64;

/// Au-delà, ce n'est sans doute pas une photo (ou c'est un fichier piégé
/// pour remplir la mémoire) : on refuse avant de lire les pixels.
const MAX_DIMENSION: u32 = 20_000;

const UNSUPPORTED: &str = "Ce fichier n'est pas une photo que Penderie sait lire. \
                           Formats acceptés : JPEG, PNG et WebP.";

const HEIC: &str = "Cette photo est au format HEIC (le format des iPhone), que Penderie \
                    ne sait pas lire. Enregistre-la en JPEG (ou fais une capture d'écran), \
                    ou règle l'iPhone sur « Le plus compatible » : Réglages, Appareil photo, Formats.";

const AVIF: &str = "Cette photo est au format AVIF, que Penderie ne sait pas lire. \
                    Enregistre-la en JPEG ou en PNG, puis réessaie.";

/// Une photo lue et prête à être détourée.
pub struct Photo {
    /// L'image de travail, à l'endroit, en couleurs (rouge, vert, bleu).
    pub rgb: RgbImage,
    /// La transparence de la photo, si elle en avait déjà une
    /// (une image déjà détourée, par exemple). Sinon `None`.
    pub alpha: Option<GrayImage>,
}

/// Lit une photo à partir du contenu de son fichier.
pub fn read(bytes: &[u8]) -> Result<Photo, AppError> {
    if bytes.is_empty() {
        return Err(invalid("Le fichier est vide."));
    }
    if bytes.len() > MAX_BYTES {
        return Err(invalid("Cette photo est trop lourde (plus de 50 Mo)."));
    }
    let format = detect_format(bytes)?;
    let (image, orientation) = decode(bytes, format)?;
    if image.width() < MIN_SIZE || image.height() < MIN_SIZE {
        return Err(invalid(
            "Cette photo est trop petite (moins de 64 pixels de côté).",
        ));
    }

    // On réduit d'abord (c'est plus rapide de tourner une petite image),
    // puis on remet la photo à l'endroit.
    let mut image = shrink(image, WORKING_SIZE);
    image.apply_orientation(orientation);

    let alpha = existing_transparency(&image);
    Ok(Photo {
        rgb: image.to_rgb8(),
        alpha,
    })
}

/// Reconnaît le format d'après les premiers octets du fichier (sa « signature »),
/// sans se fier à l'extension du nom (qui peut mentir).
fn detect_format(bytes: &[u8]) -> Result<ImageFormat, AppError> {
    // Les fichiers HEIC et AVIF commencent par une « boîte » nommée `ftyp`,
    // suivie d'une marque de 4 lettres qui indique le format exact.
    if bytes.len() >= 12 && &bytes[4..8] == b"ftyp" {
        let brand = &bytes[8..12];
        let heif_brands: [&[u8]; 10] = [
            b"heic", b"heix", b"hevc", b"hevx", b"heim", b"heis", b"hevm", b"hevs", b"mif1",
            b"msf1",
        ];
        if heif_brands.contains(&brand) {
            return Err(invalid(HEIC));
        }
        if brand == b"avif" || brand == b"avis" {
            return Err(invalid(AVIF));
        }
    }
    match image::guess_format(bytes) {
        Ok(format @ (ImageFormat::Jpeg | ImageFormat::Png | ImageFormat::WebP)) => Ok(format),
        _ => Err(invalid(UNSUPPORTED)),
    }
}

/// Décode les pixels, en refusant les images démesurées.
fn decode(bytes: &[u8], format: ImageFormat) -> Result<(DynamicImage, Orientation), AppError> {
    let mut reader = ImageReader::with_format(Cursor::new(bytes), format);
    let mut limits = Limits::default();
    limits.max_image_width = Some(MAX_DIMENSION);
    limits.max_image_height = Some(MAX_DIMENSION);
    reader.limits(limits);

    let mut decoder = reader.into_decoder().map_err(read_error)?;
    // L'appareil photo note dans le fichier comment il était tenu (l'« orientation
    // EXIF ») au lieu de tourner les pixels : on en tient compte.
    let orientation = decoder.orientation().unwrap_or(Orientation::NoTransforms);
    let image = DynamicImage::from_decoder(decoder).map_err(read_error)?;
    Ok((image, orientation))
}

/// Traduit une erreur de lecture en message compréhensible.
fn read_error(error: ImageError) -> AppError {
    match error {
        ImageError::Limits(_) => {
            invalid("Cette photo est trop grande (plus de 20 000 pixels de côté).")
        }
        ImageError::Unsupported(_) => invalid(UNSUPPORTED),
        _ => invalid("Cette photo est illisible : le fichier est peut-être abîmé ou incomplet."),
    }
}

/// Réduit l'image pour que son plus grand côté ne dépasse pas `size` pixels
/// (les proportions sont gardées). Une image plus petite est laissée telle quelle.
pub fn shrink(image: DynamicImage, size: u32) -> DynamicImage {
    if image.width() <= size && image.height() <= size {
        return image;
    }
    // « Triangle » mélange les pixels voisins : l'image réduite reste douce,
    // sans effet d'escalier.
    image.resize(size, size, FilterType::Triangle)
}

/// La transparence de l'image, si une partie notable est transparente
/// (au moins 1 % des pixels). Sinon `None`.
fn existing_transparency(image: &DynamicImage) -> Option<GrayImage> {
    if !image.color().has_alpha() {
        return None;
    }
    let rgba = image.to_rgba8();
    let alpha = GrayImage::from_fn(rgba.width(), rgba.height(), |x, y| {
        Luma([rgba.get_pixel(x, y)[3]])
    });
    let total = alpha.len();
    let transparent = alpha.pixels().filter(|pixel| pixel[0] < 128).count();
    // Entièrement transparente : il n'y a rien à garder, on laisse le modèle décider.
    let useful = transparent * 100 >= total && transparent < total;
    useful.then_some(alpha)
}

fn invalid(message: &str) -> AppError {
    AppError::Invalid(message.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::{ImageEncoder, Rgb, RgbImage, Rgba, RgbaImage};

    /// Fabrique un PNG en mémoire.
    fn png(image: &DynamicImage) -> Vec<u8> {
        let mut bytes = Vec::new();
        image
            .write_to(&mut Cursor::new(&mut bytes), ImageFormat::Png)
            .unwrap();
        bytes
    }

    #[test]
    fn lit_un_png_et_le_reduit() {
        let image = DynamicImage::ImageRgb8(RgbImage::from_pixel(2000, 1000, Rgb([200, 30, 30])));
        let photo = read(&png(&image)).unwrap();
        assert_eq!(photo.rgb.dimensions(), (1280, 640));
        assert_eq!(photo.rgb.get_pixel(10, 10), &Rgb([200, 30, 30]));
        assert!(photo.alpha.is_none());
    }

    #[test]
    fn garde_une_petite_photo_telle_quelle() {
        let image = DynamicImage::ImageRgb8(RgbImage::new(300, 200));
        assert_eq!(read(&png(&image)).unwrap().rgb.dimensions(), (300, 200));
    }

    #[test]
    fn remet_la_photo_a_l_endroit() {
        // Un JPEG de 80 × 160 dont l'orientation EXIF dit « tourner d'un quart
        // de tour » : une fois lue, la photo doit faire 160 × 80.
        let image = RgbImage::from_pixel(80, 160, Rgb([10, 120, 10]));
        let mut bytes = Vec::new();
        let mut encoder = image::codecs::jpeg::JpegEncoder::new(&mut bytes);
        encoder.set_exif_metadata(exif_orientation(6)).unwrap();
        encoder
            .write_image(image.as_raw(), 80, 160, image::ExtendedColorType::Rgb8)
            .unwrap();
        let photo = read(&bytes).unwrap();
        assert_eq!(photo.rgb.dimensions(), (160, 80));
    }

    /// Un bloc EXIF minimal qui ne contient que l'orientation.
    fn exif_orientation(value: u16) -> Vec<u8> {
        let mut exif = b"MM\x00\x2a\x00\x00\x00\x08".to_vec(); // en-tête TIFF
        exif.extend_from_slice(&[0x00, 0x01]); // une seule entrée
        exif.extend_from_slice(&[0x01, 0x12, 0x00, 0x03, 0x00, 0x00, 0x00, 0x01]); // Orientation, SHORT, 1
        exif.extend_from_slice(&value.to_be_bytes());
        exif.extend_from_slice(&[0x00, 0x00, 0x00, 0x00, 0x00, 0x00]); // fin
        exif
    }

    #[test]
    fn garde_la_transparence_d_une_image_deja_detouree() {
        let mut image = RgbaImage::from_pixel(200, 200, Rgba([0, 0, 0, 0]));
        for y in 50..150 {
            for x in 50..150 {
                image.put_pixel(x, y, Rgba([20, 40, 160, 255]));
            }
        }
        let photo = read(&png(&DynamicImage::ImageRgba8(image))).unwrap();
        let alpha = photo.alpha.expect("la transparence doit être gardée");
        assert_eq!(alpha.get_pixel(100, 100)[0], 255);
        assert_eq!(alpha.get_pixel(10, 10)[0], 0);
    }

    #[test]
    fn ignore_une_transparence_inutile() {
        // Une image « avec transparence » mais entièrement opaque.
        let image = RgbaImage::from_pixel(100, 100, Rgba([1, 2, 3, 255]));
        let photo = read(&png(&DynamicImage::ImageRgba8(image))).unwrap();
        assert!(photo.alpha.is_none());
    }

    #[test]
    fn explique_les_formats_refuses() {
        let message = |bytes: &[u8]| read(bytes).err().unwrap().to_string();
        let mut heic = vec![0, 0, 0, 24];
        heic.extend_from_slice(b"ftypheic");
        heic.extend_from_slice(&[0; 20]);
        assert!(message(&heic).contains("HEIC"));

        let mut avif = vec![0, 0, 0, 24];
        avif.extend_from_slice(b"ftypavif");
        avif.extend_from_slice(&[0; 20]);
        assert!(message(&avif).contains("AVIF"));

        assert!(message(b"Bonjour, je suis un texte.").contains("Formats acceptés"));
        assert!(message(b"").contains("vide"));
    }

    #[test]
    fn refuse_une_photo_abimee_ou_trop_petite() {
        let mut bytes = png(&DynamicImage::ImageRgb8(RgbImage::new(300, 300)));
        bytes.truncate(bytes.len() / 2); // fichier coupé en deux
        assert!(read(&bytes)
            .err()
            .unwrap()
            .to_string()
            .contains("illisible"));

        let tiny = png(&DynamicImage::ImageRgb8(RgbImage::new(20, 20)));
        assert!(read(&tiny)
            .err()
            .unwrap()
            .to_string()
            .contains("trop petite"));
    }
}
