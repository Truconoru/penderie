-- =====================================================================
--  Migration 3 : la galerie de mode (étape 5)
--
--  Un « look », c'est une tenue que tu as enregistrée dans la galerie,
--  avec un nom, ses occasions (Bureau, Soirée…) et un cœur pour les
--  favoris. Les « moodboards » regroupent des looks autour d'un thème.
--
--  Rappel : une migration livrée n'est plus jamais modifiée. Pour faire
--  évoluer ces tables, on ajoutera une migration 004.
-- =====================================================================

-- Les occasions : les filtres de la galerie. Un code (en anglais, pour le
-- code) et un libellé (en français, pour l'écran), comme les saisons.
CREATE TABLE occasions (
    code       TEXT    PRIMARY KEY,
    label      TEXT    NOT NULL,
    sort_order INTEGER NOT NULL
);

INSERT INTO occasions (code, label, sort_order) VALUES
    ('office',  'Bureau',   1),
    ('evening', 'Soirée',   2),
    ('weekend', 'Week-end', 3),
    ('sport',   'Sport',    4);

-- Les looks. Une tenue (table outfits) devient un look quand elle a une
-- ligne ici, et une seule (UNIQUE). Le nombre de fois où un look a été
-- porté n'est pas rangé ici : il se lit dans le planning (outfit_days).
-- ON DELETE CASCADE : si la tenue disparaît (tous ses vêtements ont été
-- supprimés), le look disparaît avec elle.
CREATE TABLE looks (
    id          INTEGER PRIMARY KEY,
    outfit_id   INTEGER NOT NULL UNIQUE REFERENCES outfits (id) ON DELETE CASCADE,
    name        TEXT    NOT NULL CHECK (length(trim(name)) > 0),
    is_favorite INTEGER NOT NULL DEFAULT 0 CHECK (is_favorite IN (0, 1)),
    is_sample   INTEGER NOT NULL DEFAULT 0 CHECK (is_sample IN (0, 1)), -- 1 = look d'exemple
    created_at  TEXT    NOT NULL DEFAULT (datetime('now', 'localtime'))
);

-- Les occasions de chaque look : aucune, une ou plusieurs.
CREATE TABLE look_occasions (
    look_id  INTEGER NOT NULL REFERENCES looks (id) ON DELETE CASCADE,
    occasion TEXT    NOT NULL REFERENCES occasions (code),
    PRIMARY KEY (look_id, occasion)
);

-- Les moodboards : des groupes de looks autour d'un thème (« Automne 2026 »…).
CREATE TABLE moodboards (
    id         INTEGER PRIMARY KEY,
    name       TEXT    NOT NULL CHECK (length(trim(name)) > 0),
    is_sample  INTEGER NOT NULL DEFAULT 0 CHECK (is_sample IN (0, 1)),
    created_at TEXT    NOT NULL DEFAULT (datetime('now', 'localtime'))
);

-- Deux moodboards ne portent jamais le même nom. COLLATE NOCASE : sans
-- tenir compte des majuscules (« Hiver » et « hiver » sont le même nom).
CREATE UNIQUE INDEX idx_moodboards_name ON moodboards (name COLLATE NOCASE);

-- Quels looks dans quels moodboards. Un look peut figurer dans plusieurs
-- moodboards ; supprimer un moodboard ne supprime pas ses looks (seulement
-- les lignes d'ici).
CREATE TABLE moodboard_looks (
    moodboard_id INTEGER NOT NULL REFERENCES moodboards (id) ON DELETE CASCADE,
    look_id      INTEGER NOT NULL REFERENCES looks (id) ON DELETE CASCADE,
    added_at     TEXT    NOT NULL DEFAULT (datetime('now', 'localtime')),
    PRIMARY KEY (moodboard_id, look_id)
);

-- Pour retrouver vite les moodboards d'un look.
CREATE INDEX idx_moodboard_looks_look ON moodboard_looks (look_id);
