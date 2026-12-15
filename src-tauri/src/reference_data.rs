//! Les données « de référence » : la liste des catégories, des saisons et
//! des occasions de la galerie. Elles sont rangées dans la base (tables
//! `categories`, `seasons` et `occasions`).

use std::collections::HashMap;

use rusqlite::Connection;
use serde::Serialize;

use crate::error::AppError;

/// Une catégorie de vêtements, ex. code `top`, « Haut » / « Hauts ».
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Category {
    pub code: String,
    pub label: String,
    pub label_plural: String,
}

/// Une saison, ex. code `winter`, « Hiver ».
#[derive(Debug, Clone, Serialize)]
pub struct Season {
    pub code: String,
    pub label: String,
}

/// Une occasion de la galerie, ex. code `office`, « Bureau ».
#[derive(Debug, Clone, Serialize)]
pub struct Occasion {
    pub code: String,
    pub label: String,
}

/// Toutes les catégories, dans l'ordre d'affichage.
pub fn categories(connection: &Connection) -> Result<Vec<Category>, AppError> {
    let mut statement = connection
        .prepare("SELECT code, label, label_plural FROM categories ORDER BY sort_order")?;
    let rows = statement.query_map([], |row| {
        Ok(Category {
            code: row.get(0)?,
            label: row.get(1)?,
            label_plural: row.get(2)?,
        })
    })?;
    Ok(rows.collect::<Result<_, _>>()?)
}

/// Toutes les saisons, dans l'ordre de l'année.
pub fn seasons(connection: &Connection) -> Result<Vec<Season>, AppError> {
    let mut statement =
        connection.prepare("SELECT code, label FROM seasons ORDER BY sort_order")?;
    let rows = statement.query_map([], |row| {
        Ok(Season {
            code: row.get(0)?,
            label: row.get(1)?,
        })
    })?;
    Ok(rows.collect::<Result<_, _>>()?)
}

/// Toutes les occasions (Bureau, Soirée, Week-end, Sport), dans l'ordre d'affichage.
pub fn occasions(connection: &Connection) -> Result<Vec<Occasion>, AppError> {
    let mut statement =
        connection.prepare("SELECT code, label FROM occasions ORDER BY sort_order")?;
    let rows = statement.query_map([], |row| {
        Ok(Occasion {
            code: row.get(0)?,
            label: row.get(1)?,
        })
    })?;
    Ok(rows.collect::<Result<_, _>>()?)
}

/// Pour la recherche : code de catégorie -> « Haut Hauts » (singulier et pluriel).
pub fn category_words(connection: &Connection) -> Result<HashMap<String, String>, AppError> {
    Ok(categories(connection)?
        .into_iter()
        .map(|category| {
            (
                category.code,
                format!("{} {}", category.label, category.label_plural),
            )
        })
        .collect())
}

/// Pour la recherche : code de saison -> « Hiver ».
pub fn season_words(connection: &Connection) -> Result<HashMap<String, String>, AppError> {
    Ok(seasons(connection)?
        .into_iter()
        .map(|season| (season.code, season.label))
        .collect())
}
