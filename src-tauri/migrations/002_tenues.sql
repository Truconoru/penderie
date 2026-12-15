-- =====================================================================
--  Migration 2 : les tenues et le planning (étape 4)
--
--  Rappel : une migration livrée n'est plus jamais modifiée. Pour faire
--  évoluer ces tables (par exemple les favoris de la galerie, à l'étape 5),
--  on ajoutera une migration 003.
-- =====================================================================

-- Les tenues : une tenue est un ensemble de vêtements portés ensemble.
-- Une même combinaison n'est enregistrée qu'UNE fois : la prévoir ou la
-- porter plusieurs fois réutilise la même tenue (voir outfits.rs). C'est ce
-- qui permettra de savoir combien de fois un look a été porté.
CREATE TABLE outfits (
    id         INTEGER PRIMARY KEY,
    created_at TEXT NOT NULL DEFAULT (datetime('now', 'localtime'))
);

-- Les pièces de chaque tenue, avec leur emplacement : Veste, Haut, Bas,
-- Chaussures ou Accessoire (les mêmes codes que les catégories).
-- ON DELETE CASCADE : si une tenue ou un vêtement est supprimé, ses lignes
-- ici disparaissent aussi.
CREATE TABLE outfit_items (
    outfit_id  INTEGER NOT NULL REFERENCES outfits (id) ON DELETE CASCADE,
    garment_id INTEGER NOT NULL REFERENCES garments (id) ON DELETE CASCADE,
    slot       TEXT    NOT NULL REFERENCES categories (code),
    PRIMARY KEY (outfit_id, garment_id)
);

-- Un seul vêtement par emplacement principal (une veste, un haut, un bas,
-- une paire de chaussures) ; les accessoires, eux, peuvent être plusieurs.
-- Le « WHERE » fait de cet index un index « partiel » : la règle ne
-- s'applique qu'aux lignes qui ne sont pas des accessoires.
CREATE UNIQUE INDEX idx_outfit_items_one_per_slot
    ON outfit_items (outfit_id, slot) WHERE slot <> 'accessory';

-- Pour retrouver vite les tenues qui contiennent un vêtement donné.
CREATE INDEX idx_outfit_items_garment ON outfit_items (garment_id);

-- Le planning : quelle tenue, quel jour, et si elle a été portée ou
-- seulement prévue. Plusieurs tenues peuvent partager un même jour
-- (travail, puis sport…), mais la même tenue n'y figure qu'une fois.
CREATE TABLE outfit_days (
    id        INTEGER PRIMARY KEY,
    day       TEXT    NOT NULL,                                  -- date 'AAAA-MM-JJ'
    outfit_id INTEGER NOT NULL REFERENCES outfits (id) ON DELETE CASCADE,
    worn      INTEGER NOT NULL DEFAULT 0 CHECK (worn IN (0, 1)), -- 1 = portée, 0 = prévue
    UNIQUE (day, outfit_id)
);

CREATE INDEX idx_outfit_days_outfit ON outfit_days (outfit_id);

-- Les jours portés notés par une tenue sont marqués (from_outfit = 1).
-- Annuler « portée » ne retire que ceux-là : un jour noté autrement (par
-- exemple l'historique des vêtements d'exemple) n'est jamais effacé par erreur.
ALTER TABLE garment_wears
    ADD COLUMN from_outfit INTEGER NOT NULL DEFAULT 0 CHECK (from_outfit IN (0, 1));
