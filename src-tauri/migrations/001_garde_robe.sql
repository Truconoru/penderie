-- =====================================================================
--  Migration 1 : la garde-robe (étape 2)
--
--  Une « migration » est un script qui fait évoluer la structure de la
--  base de données. Chacune n'est exécutée qu'UNE fois : la base retient
--  le numéro de la dernière appliquée (PRAGMA user_version, voir db.rs).
--  Règle d'or : on ne modifie jamais une migration déjà livrée, on en
--  ajoute une nouvelle (002_..., 003_...).
--
--  Les lignes qui commencent par deux tirets sont des commentaires.
-- =====================================================================

-- Les catégories de vêtements. C'est une table « de référence » : pour
-- ajouter une catégorie, il suffit d'y ajouter une ligne.
CREATE TABLE categories (
    code         TEXT PRIMARY KEY,   -- identifiant technique, ex. 'top'
    label        TEXT NOT NULL,      -- nom affiché au singulier, ex. 'Haut'
    label_plural TEXT NOT NULL,      -- nom affiché au pluriel, ex. 'Hauts'
    sort_order   INTEGER NOT NULL    -- ordre d'affichage dans les filtres
);

INSERT INTO categories (code, label, label_plural, sort_order) VALUES
    ('top',       'Haut',       'Hauts',       1),
    ('bottom',    'Bas',        'Bas',         2),
    ('outerwear', 'Veste',      'Vestes',      3),
    ('shoes',     'Chaussures', 'Chaussures',  4),
    ('accessory', 'Accessoire', 'Accessoires', 5);

-- Les saisons (autre table de référence).
CREATE TABLE seasons (
    code       TEXT PRIMARY KEY,
    label      TEXT NOT NULL,
    sort_order INTEGER NOT NULL
);

INSERT INTO seasons (code, label, sort_order) VALUES
    ('spring', 'Printemps', 1),
    ('summer', 'Été',       2),
    ('autumn', 'Automne',   3),
    ('winter', 'Hiver',     4);

-- Les vêtements : une ligne par vêtement.
CREATE TABLE garments (
    id         INTEGER PRIMARY KEY,                        -- numéro unique, donné automatiquement
    name       TEXT NOT NULL,                              -- ex. 'T-shirt blanc'
    category   TEXT NOT NULL REFERENCES categories (code), -- lien vers la table categories
    brand      TEXT,                                       -- marque, facultative (peut rester vide : NULL)
    color_name TEXT NOT NULL,                              -- nom de la couleur, ex. 'Blanc'
    color_hex  TEXT NOT NULL,                              -- code de la couleur, ex. '#F5F5F0'
    photo_file TEXT,                                       -- nom du fichier photo, dans data/photos/
    is_sample  INTEGER NOT NULL DEFAULT 0,                 -- 1 = vêtement d'exemple, 0 = vrai vêtement
    created_at TEXT NOT NULL DEFAULT (datetime('now', 'localtime')),
    updated_at TEXT NOT NULL DEFAULT (datetime('now', 'localtime'))
);

-- Les saisons de chaque vêtement : un vêtement peut en avoir plusieurs,
-- donc on range une ligne par couple (vêtement, saison).
-- ON DELETE CASCADE : si le vêtement est supprimé, ses lignes ici aussi.
CREATE TABLE garment_seasons (
    garment_id INTEGER NOT NULL REFERENCES garments (id) ON DELETE CASCADE,
    season     TEXT    NOT NULL REFERENCES seasons (code),
    PRIMARY KEY (garment_id, season)
);

-- Les étiquettes libres (« coton », « bureau »…), chacune écrite une seule fois.
-- COLLATE NOCASE : « Coton » et « coton » sont la même étiquette.
CREATE TABLE tags (
    id   INTEGER PRIMARY KEY,
    name TEXT NOT NULL UNIQUE COLLATE NOCASE
);

-- Quelles étiquettes sur quels vêtements. Un vêtement a plusieurs étiquettes,
-- et une étiquette sert à plusieurs vêtements : relation « plusieurs à plusieurs ».
CREATE TABLE garment_tags (
    garment_id INTEGER NOT NULL REFERENCES garments (id) ON DELETE CASCADE,
    tag_id     INTEGER NOT NULL REFERENCES tags (id) ON DELETE CASCADE,
    PRIMARY KEY (garment_id, tag_id)
);

-- Les jours où un vêtement a été porté : une ligne par vêtement et par jour.
-- Le nombre de fois porté et la dernière fois se CALCULENT à partir de cette
-- table : on ne stocke pas de compteur qui risquerait de devenir faux.
CREATE TABLE garment_wears (
    id         INTEGER PRIMARY KEY,
    garment_id INTEGER NOT NULL REFERENCES garments (id) ON DELETE CASCADE,
    worn_on    TEXT    NOT NULL,   -- date au format 'AAAA-MM-JJ'
    UNIQUE (garment_id, worn_on)   -- pas deux fois le même jour
);

-- Un « index » accélère les recherches sur une colonne, comme l'index d'un livre.
CREATE INDEX idx_garment_wears_garment ON garment_wears (garment_id);

-- Les réglages de l'application (thème clair ou sombre…), sous la forme clé = valeur.
CREATE TABLE settings (
    key   TEXT PRIMARY KEY,
    value TEXT NOT NULL
);
