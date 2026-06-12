-- novels: 小说主表
CREATE TABLE IF NOT EXISTS novels (
    id SERIAL PRIMARY KEY,
    user_id UUID NOT NULL REFERENCES users(id),
    name TEXT NOT NULL,
    description TEXT,
    genre TEXT,
    topic TEXT,
    worldview TEXT,
    outline TEXT,
    protagonist_id INTEGER,
    status TEXT NOT NULL DEFAULT 'draft',
    total_chapters INTEGER NOT NULL DEFAULT 0,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS idx_novels_user_id ON novels (user_id);

CREATE OR REPLACE TRIGGER trg_novels_updated_at
    BEFORE UPDATE ON novels
    FOR EACH ROW
    EXECUTE FUNCTION set_updated_at();

-- writing_configs: 写作配置（1:1 关联 novel）
CREATE TABLE IF NOT EXISTS writing_configs (
    id SERIAL PRIMARY KEY,
    novel_id INTEGER NOT NULL UNIQUE REFERENCES novels(id) ON DELETE CASCADE,
    language TEXT NOT NULL DEFAULT 'zh-CN',
    style TEXT,
    tense TEXT,
    perspective TEXT,
    target_words_per_chapter INTEGER NOT NULL DEFAULT 3000,
    model_name TEXT,
    temperature DECIMAL,
    extra_prompt TEXT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE OR REPLACE TRIGGER trg_writing_configs_updated_at
    BEFORE UPDATE ON writing_configs
    FOR EACH ROW
    EXECUTE FUNCTION set_updated_at();

-- forces: 势力/组织
CREATE TABLE IF NOT EXISTS forces (
    id SERIAL PRIMARY KEY,
    novel_id INTEGER NOT NULL REFERENCES novels(id) ON DELETE CASCADE,
    name TEXT NOT NULL,
    description TEXT,
    ideology TEXT,
    attitude TEXT,
    position TEXT,
    leader_character_id INTEGER,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE (novel_id, name)
);

CREATE INDEX IF NOT EXISTS idx_forces_novel_id ON forces (novel_id);

CREATE OR REPLACE TRIGGER trg_forces_updated_at
    BEFORE UPDATE ON forces
    FOR EACH ROW
    EXECUTE FUNCTION set_updated_at();

-- characters: 角色
CREATE TABLE IF NOT EXISTS characters (
    id SERIAL PRIMARY KEY,
    novel_id INTEGER NOT NULL REFERENCES novels(id) ON DELETE CASCADE,
    name TEXT NOT NULL,
    gender TEXT,
    age INTEGER,
    identity TEXT,
    nickname TEXT,
    personality TEXT,
    appearance TEXT,
    background TEXT,
    goal TEXT,
    secret TEXT,
    ability TEXT,
    level TEXT,
    force_id INTEGER REFERENCES forces(id) ON DELETE SET NULL,
    attitude_to_protagonist TEXT,
    position TEXT,
    is_protagonist BOOLEAN NOT NULL DEFAULT FALSE,
    is_important BOOLEAN NOT NULL DEFAULT FALSE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS idx_characters_novel_id ON characters (novel_id);
CREATE INDEX IF NOT EXISTS idx_characters_force_id ON characters (force_id);

CREATE OR REPLACE TRIGGER trg_characters_updated_at
    BEFORE UPDATE ON characters
    FOR EACH ROW
    EXECUTE FUNCTION set_updated_at();

-- 添加延迟外键: novels.protagonist_id -> characters.id
DO $$
BEGIN
    IF NOT EXISTS (
        SELECT 1 FROM pg_constraint WHERE conname = 'fk_novels_protagonist'
    ) THEN
        ALTER TABLE novels
            ADD CONSTRAINT fk_novels_protagonist
            FOREIGN KEY (protagonist_id) REFERENCES characters(id) ON DELETE SET NULL;
    END IF;
END;
$$;

-- forces.leader_character_id -> characters.id
DO $$
BEGIN
    IF NOT EXISTS (
        SELECT 1 FROM pg_constraint WHERE conname = 'fk_forces_leader'
    ) THEN
        ALTER TABLE forces
            ADD CONSTRAINT fk_forces_leader
            FOREIGN KEY (leader_character_id) REFERENCES characters(id) ON DELETE SET NULL;
    END IF;
END;
$$;

-- character_relationships: 角色关系
CREATE TABLE IF NOT EXISTS character_relationships (
    id SERIAL PRIMARY KEY,
    novel_id INTEGER NOT NULL REFERENCES novels(id) ON DELETE CASCADE,
    character_id INTEGER NOT NULL REFERENCES characters(id) ON DELETE CASCADE,
    related_character_id INTEGER NOT NULL REFERENCES characters(id) ON DELETE CASCADE,
    relation_type TEXT,
    description TEXT,
    intimacy INTEGER NOT NULL DEFAULT 0,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE (novel_id, character_id, related_character_id, relation_type)
);

CREATE INDEX IF NOT EXISTS idx_character_relationships_character_id ON character_relationships (character_id);
CREATE INDEX IF NOT EXISTS idx_character_relationships_related_character_id ON character_relationships (related_character_id);

CREATE OR REPLACE TRIGGER trg_character_relationships_updated_at
    BEFORE UPDATE ON character_relationships
    FOR EACH ROW
    EXECUTE FUNCTION set_updated_at();

-- world_settings: 世界设定
CREATE TABLE IF NOT EXISTS world_settings (
    id SERIAL PRIMARY KEY,
    novel_id INTEGER NOT NULL REFERENCES novels(id) ON DELETE CASCADE,
    category TEXT,
    name TEXT NOT NULL,
    content TEXT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS idx_world_settings_novel_id ON world_settings (novel_id);
CREATE UNIQUE INDEX IF NOT EXISTS idx_world_settings_novel_category_name ON world_settings (novel_id, category, name);

CREATE OR REPLACE TRIGGER trg_world_settings_updated_at
    BEFORE UPDATE ON world_settings
    FOR EACH ROW
    EXECUTE FUNCTION set_updated_at();

-- locations: 地点
CREATE TABLE IF NOT EXISTS locations (
    id SERIAL PRIMARY KEY,
    novel_id INTEGER NOT NULL REFERENCES novels(id) ON DELETE CASCADE,
    name TEXT NOT NULL,
    parent_location_id INTEGER REFERENCES locations(id) ON DELETE SET NULL,
    description TEXT,
    faction_id INTEGER REFERENCES forces(id) ON DELETE SET NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS idx_locations_novel_id ON locations (novel_id);
CREATE INDEX IF NOT EXISTS idx_locations_parent ON locations (parent_location_id);
CREATE INDEX IF NOT EXISTS idx_locations_faction ON locations (faction_id);

CREATE OR REPLACE TRIGGER trg_locations_updated_at
    BEFORE UPDATE ON locations
    FOR EACH ROW
    EXECUTE FUNCTION set_updated_at();

-- outlines: 章节大纲
CREATE TABLE IF NOT EXISTS outlines (
    id SERIAL PRIMARY KEY,
    novel_id INTEGER NOT NULL REFERENCES novels(id) ON DELETE CASCADE,
    chapter_index INTEGER NOT NULL,
    title TEXT,
    summary TEXT,
    goal TEXT,
    conflict TEXT,
    turning_point TEXT,
    result TEXT,
    foreshadowing TEXT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE (novel_id, chapter_index)
);

CREATE INDEX IF NOT EXISTS idx_outlines_novel_id ON outlines (novel_id);

CREATE OR REPLACE TRIGGER trg_outlines_updated_at
    BEFORE UPDATE ON outlines
    FOR EACH ROW
    EXECUTE FUNCTION set_updated_at();

-- chapters: 章节正文
CREATE TABLE IF NOT EXISTS chapters (
    id SERIAL PRIMARY KEY,
    novel_id INTEGER NOT NULL REFERENCES novels(id) ON DELETE CASCADE,
    outline_id INTEGER REFERENCES outlines(id) ON DELETE SET NULL,
    chapter_index INTEGER NOT NULL,
    title TEXT,
    summary TEXT,
    main_text TEXT,
    word_count INTEGER NOT NULL DEFAULT 0,
    status TEXT NOT NULL DEFAULT 'draft',
    version INTEGER NOT NULL DEFAULT 1,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE (novel_id, chapter_index)
);

CREATE INDEX IF NOT EXISTS idx_chapters_novel_id ON chapters (novel_id);
CREATE INDEX IF NOT EXISTS idx_chapters_outline_id ON chapters (outline_id);

CREATE OR REPLACE TRIGGER trg_chapters_updated_at
    BEFORE UPDATE ON chapters
    FOR EACH ROW
    EXECUTE FUNCTION set_updated_at();

-- chapter_versions: 章节版本历史
CREATE TABLE IF NOT EXISTS chapter_versions (
    id SERIAL PRIMARY KEY,
    chapter_id INTEGER NOT NULL REFERENCES chapters(id) ON DELETE CASCADE,
    version INTEGER NOT NULL,
    main_text TEXT,
    summary TEXT,
    change_note TEXT,
    model_name TEXT,
    prompt TEXT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE (chapter_id, version)
);

CREATE INDEX IF NOT EXISTS idx_chapter_versions_chapter_id ON chapter_versions (chapter_id);

-- plot_points: 剧情点
CREATE TABLE IF NOT EXISTS plot_points (
    id SERIAL PRIMARY KEY,
    novel_id INTEGER NOT NULL REFERENCES novels(id) ON DELETE CASCADE,
    chapter_id INTEGER REFERENCES chapters(id) ON DELETE SET NULL,
    outline_id INTEGER REFERENCES outlines(id) ON DELETE SET NULL,
    title TEXT NOT NULL,
    type TEXT,
    content TEXT,
    status TEXT NOT NULL DEFAULT 'planned',
    related_character_id INTEGER REFERENCES characters(id) ON DELETE SET NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS idx_plot_points_novel_id ON plot_points (novel_id);
CREATE INDEX IF NOT EXISTS idx_plot_points_chapter_id ON plot_points (chapter_id);
CREATE INDEX IF NOT EXISTS idx_plot_points_outline_id ON plot_points (outline_id);
CREATE INDEX IF NOT EXISTS idx_plot_points_character_id ON plot_points (related_character_id);

CREATE OR REPLACE TRIGGER trg_plot_points_updated_at
    BEFORE UPDATE ON plot_points
    FOR EACH ROW
    EXECUTE FUNCTION set_updated_at();

-- items: 道具
CREATE TABLE IF NOT EXISTS items (
    id SERIAL PRIMARY KEY,
    novel_id INTEGER NOT NULL REFERENCES novels(id) ON DELETE CASCADE,
    name TEXT NOT NULL,
    category TEXT,
    rarity TEXT,
    description TEXT,
    origin TEXT,
    ability TEXT,
    usage_rule TEXT,
    side_effect TEXT,
    current_owner_character_id INTEGER REFERENCES characters(id) ON DELETE SET NULL,
    current_owner_force_id INTEGER REFERENCES forces(id) ON DELETE SET NULL,
    current_location_id INTEGER REFERENCES locations(id) ON DELETE SET NULL,
    status TEXT NOT NULL DEFAULT 'idle',
    cooldown_remaining INTEGER NOT NULL DEFAULT 0,
    max_cooldown INTEGER NOT NULL DEFAULT 0,
    durability INTEGER NOT NULL DEFAULT 100,
    max_durability INTEGER NOT NULL DEFAULT 100,
    level TEXT,
    is_plot_item BOOLEAN NOT NULL DEFAULT FALSE,
    first_appearance_chapter_id INTEGER REFERENCES chapters(id) ON DELETE SET NULL,
    notes TEXT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS idx_items_novel_id ON items (novel_id);
CREATE INDEX IF NOT EXISTS idx_items_owner_character ON items (current_owner_character_id);
CREATE INDEX IF NOT EXISTS idx_items_owner_force ON items (current_owner_force_id);
CREATE INDEX IF NOT EXISTS idx_items_location ON items (current_location_id);
CREATE INDEX IF NOT EXISTS idx_items_first_chapter ON items (first_appearance_chapter_id);
CREATE INDEX IF NOT EXISTS idx_items_novel_name ON items (novel_id, name);
CREATE INDEX IF NOT EXISTS idx_items_novel_status ON items (novel_id, status);
CREATE INDEX IF NOT EXISTS idx_items_novel_plot ON items (novel_id, is_plot_item);

CREATE OR REPLACE TRIGGER trg_items_updated_at
    BEFORE UPDATE ON items
    FOR EACH ROW
    EXECUTE FUNCTION set_updated_at();

-- item_state_logs: 道具状态变更日志
CREATE TABLE IF NOT EXISTS item_state_logs (
    id SERIAL PRIMARY KEY,
    novel_id INTEGER NOT NULL REFERENCES novels(id) ON DELETE CASCADE,
    item_id INTEGER NOT NULL REFERENCES items(id) ON DELETE CASCADE,
    chapter_id INTEGER REFERENCES chapters(id) ON DELETE SET NULL,
    from_status TEXT,
    to_status TEXT,
    action TEXT,
    actor_character_id INTEGER REFERENCES characters(id) ON DELETE SET NULL,
    from_owner_character_id INTEGER REFERENCES characters(id) ON DELETE SET NULL,
    to_owner_character_id INTEGER REFERENCES characters(id) ON DELETE SET NULL,
    from_location_id INTEGER REFERENCES locations(id) ON DELETE SET NULL,
    to_location_id INTEGER REFERENCES locations(id) ON DELETE SET NULL,
    cooldown_remaining INTEGER NOT NULL DEFAULT 0,
    durability INTEGER,
    note TEXT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS idx_item_state_logs_novel_id ON item_state_logs (novel_id);
CREATE INDEX IF NOT EXISTS idx_item_state_logs_item_id ON item_state_logs (item_id);
CREATE INDEX IF NOT EXISTS idx_item_state_logs_chapter_id ON item_state_logs (chapter_id);
CREATE INDEX IF NOT EXISTS idx_item_state_logs_actor ON item_state_logs (actor_character_id);

-- foreshadowings: 伏笔
CREATE TABLE IF NOT EXISTS foreshadowings (
    id SERIAL PRIMARY KEY,
    novel_id INTEGER NOT NULL REFERENCES novels(id) ON DELETE CASCADE,
    title TEXT NOT NULL,
    content TEXT NOT NULL,
    category TEXT,
    importance TEXT NOT NULL DEFAULT 'medium',
    source_outline_id INTEGER REFERENCES outlines(id) ON DELETE SET NULL,
    source_chapter_id INTEGER REFERENCES chapters(id) ON DELETE SET NULL,
    source_text_excerpt TEXT,
    expected_payoff TEXT,
    payoff_outline_id INTEGER REFERENCES outlines(id) ON DELETE SET NULL,
    payoff_chapter_id INTEGER REFERENCES chapters(id) ON DELETE SET NULL,
    actual_payoff_text TEXT,
    status TEXT NOT NULL DEFAULT 'planted',
    related_character_id INTEGER REFERENCES characters(id) ON DELETE SET NULL,
    related_item_id INTEGER REFERENCES items(id) ON DELETE SET NULL,
    notes TEXT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS idx_foreshadowings_novel_id ON foreshadowings (novel_id);
CREATE INDEX IF NOT EXISTS idx_foreshadowings_source_outline ON foreshadowings (source_outline_id);
CREATE INDEX IF NOT EXISTS idx_foreshadowings_source_chapter ON foreshadowings (source_chapter_id);
CREATE INDEX IF NOT EXISTS idx_foreshadowings_payoff_outline ON foreshadowings (payoff_outline_id);
CREATE INDEX IF NOT EXISTS idx_foreshadowings_payoff_chapter ON foreshadowings (payoff_chapter_id);
CREATE INDEX IF NOT EXISTS idx_foreshadowings_character ON foreshadowings (related_character_id);
CREATE INDEX IF NOT EXISTS idx_foreshadowings_item ON foreshadowings (related_item_id);
CREATE INDEX IF NOT EXISTS idx_foreshadowings_novel_status ON foreshadowings (novel_id, status);
CREATE INDEX IF NOT EXISTS idx_foreshadowings_novel_importance ON foreshadowings (novel_id, importance);

CREATE OR REPLACE TRIGGER trg_foreshadowings_updated_at
    BEFORE UPDATE ON foreshadowings
    FOR EACH ROW
    EXECUTE FUNCTION set_updated_at();

-- generation_logs: AI 生成日志
CREATE TABLE IF NOT EXISTS generation_logs (
    id SERIAL PRIMARY KEY,
    novel_id INTEGER NOT NULL REFERENCES novels(id) ON DELETE CASCADE,
    chapter_id INTEGER REFERENCES chapters(id) ON DELETE SET NULL,
    outline_id INTEGER REFERENCES outlines(id) ON DELETE SET NULL,
    action TEXT,
    input_prompt TEXT,
    output_text TEXT,
    model_name TEXT,
    status TEXT,
    error_message TEXT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS idx_generation_logs_novel_id ON generation_logs (novel_id);
CREATE INDEX IF NOT EXISTS idx_generation_logs_chapter_id ON generation_logs (chapter_id);
CREATE INDEX IF NOT EXISTS idx_generation_logs_outline_id ON generation_logs (outline_id);
CREATE INDEX IF NOT EXISTS idx_generation_logs_novel_action ON generation_logs (novel_id, action);
CREATE INDEX IF NOT EXISTS idx_generation_logs_novel_status ON generation_logs (novel_id, status);
