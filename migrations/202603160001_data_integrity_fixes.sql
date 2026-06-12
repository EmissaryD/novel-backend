-- Tighten data integrity for agent upserts and item state audit logs.

ALTER TABLE item_state_logs
    ADD COLUMN IF NOT EXISTS from_owner_force_id INTEGER REFERENCES forces(id) ON DELETE SET NULL,
    ADD COLUMN IF NOT EXISTS to_owner_force_id INTEGER REFERENCES forces(id) ON DELETE SET NULL;

CREATE INDEX IF NOT EXISTS idx_item_state_logs_from_owner_character
    ON item_state_logs (from_owner_character_id);
CREATE INDEX IF NOT EXISTS idx_item_state_logs_to_owner_character
    ON item_state_logs (to_owner_character_id);
CREATE INDEX IF NOT EXISTS idx_item_state_logs_from_owner_force
    ON item_state_logs (from_owner_force_id);
CREATE INDEX IF NOT EXISTS idx_item_state_logs_to_owner_force
    ON item_state_logs (to_owner_force_id);

CREATE UNIQUE INDEX IF NOT EXISTS idx_characters_novel_name_unique
    ON characters (novel_id, name);
CREATE UNIQUE INDEX IF NOT EXISTS idx_locations_novel_name_unique
    ON locations (novel_id, name);
CREATE UNIQUE INDEX IF NOT EXISTS idx_items_novel_name_unique
    ON items (novel_id, name);
