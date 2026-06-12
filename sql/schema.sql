-- 与 migrations/ 保持一致，便于快速预览完整表结构
-- 自动生成，请勿手动修改

-- ========== 202603080001_init.sql ==========

CREATE TABLE IF NOT EXISTS users (
    id UUID PRIMARY KEY,
    username VARCHAR(32) NOT NULL,
    email VARCHAR(255) NOT NULL UNIQUE,
    password_hash TEXT NOT NULL,
    is_active BOOLEAN NOT NULL DEFAULT TRUE,
    is_admin BOOLEAN NOT NULL DEFAULT FALSE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS idx_users_email ON users (email);

CREATE OR REPLACE FUNCTION set_updated_at()
RETURNS TRIGGER AS $$
BEGIN
    NEW.updated_at = NOW();
    RETURN NEW;
END;
$$ LANGUAGE plpgsql;

CREATE TRIGGER trg_users_updated_at
    BEFORE UPDATE ON users
    FOR EACH ROW
    EXECUTE FUNCTION set_updated_at();

-- ========== 202603130001_novels.sql ==========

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

ALTER TABLE novels ADD CONSTRAINT fk_novels_protagonist FOREIGN KEY (protagonist_id) REFERENCES characters(id) ON DELETE SET NULL;
ALTER TABLE forces ADD CONSTRAINT fk_forces_leader FOREIGN KEY (leader_character_id) REFERENCES characters(id) ON DELETE SET NULL;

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

CREATE TABLE IF NOT EXISTS world_settings (
    id SERIAL PRIMARY KEY,
    novel_id INTEGER NOT NULL REFERENCES novels(id) ON DELETE CASCADE,
    category TEXT,
    name TEXT NOT NULL,
    content TEXT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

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
    from_owner_force_id INTEGER REFERENCES forces(id) ON DELETE SET NULL,
    to_owner_force_id INTEGER REFERENCES forces(id) ON DELETE SET NULL,
    from_location_id INTEGER REFERENCES locations(id) ON DELETE SET NULL,
    to_location_id INTEGER REFERENCES locations(id) ON DELETE SET NULL,
    cooldown_remaining INTEGER NOT NULL DEFAULT 0,
    durability INTEGER,
    note TEXT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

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

-- ========== 202603140001_admin_and_settings.sql ==========

ALTER TABLE users ADD COLUMN IF NOT EXISTS is_admin BOOLEAN NOT NULL DEFAULT FALSE;

CREATE TABLE IF NOT EXISTS system_settings (
    key VARCHAR(64) PRIMARY KEY,
    value TEXT NOT NULL,
    description TEXT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TRIGGER trg_system_settings_updated_at
    BEFORE UPDATE ON system_settings
    FOR EACH ROW
    EXECUTE FUNCTION set_updated_at();

-- ========== 202603140002_blueprints.sql ==========

CREATE TABLE IF NOT EXISTS blueprints (
    id SERIAL PRIMARY KEY,
    novel_id INTEGER NOT NULL REFERENCES novels(id) ON DELETE CASCADE,
    status TEXT NOT NULL DEFAULT 'draft',
    title TEXT,
    initial_spark TEXT,
    genre TEXT,
    tone TEXT,
    prose_style TEXT,
    protagonist_name TEXT,
    protagonist_drive TEXT,
    protagonist_flaw TEXT,
    central_conflict TEXT,
    antagonist TEXT,
    inciting_incident TEXT,
    core_theme TEXT,
    working_titles TEXT[],
    expected_chapters INTEGER,
    final_blueprint TEXT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_blueprints_novel_id ON blueprints (novel_id);

CREATE TRIGGER trg_blueprints_updated_at
    BEFORE UPDATE ON blueprints
    FOR EACH ROW
    EXECUTE FUNCTION set_updated_at();

CREATE TABLE IF NOT EXISTS concept_messages (
    id SERIAL PRIMARY KEY,
    blueprint_id INTEGER NOT NULL REFERENCES blueprints(id) ON DELETE CASCADE,
    role TEXT NOT NULL,
    content TEXT NOT NULL,
    checklist_snapshot JSONB,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_concept_messages_blueprint_id ON concept_messages (blueprint_id);
CREATE INDEX idx_concept_messages_created_at ON concept_messages (blueprint_id, created_at);

-- ========== 202603140003_blueprint_tools.sql ==========

CREATE TABLE IF NOT EXISTS ai_tools (
    id SERIAL PRIMARY KEY,
    name TEXT NOT NULL UNIQUE,
    description TEXT NOT NULL,
    parameters JSONB NOT NULL,
    is_builtin BOOLEAN NOT NULL DEFAULT FALSE,
    is_enabled BOOLEAN NOT NULL DEFAULT TRUE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_ai_tools_name ON ai_tools (name);
CREATE INDEX idx_ai_tools_enabled ON ai_tools (is_enabled);

CREATE TRIGGER trg_ai_tools_updated_at
    BEFORE UPDATE ON ai_tools
    FOR EACH ROW
    EXECUTE FUNCTION set_updated_at();

-- ========== 202603150001_agent_jobs.sql ==========

CREATE TABLE IF NOT EXISTS agent_jobs (
    id SERIAL PRIMARY KEY,
    novel_id INTEGER NOT NULL REFERENCES novels(id) ON DELETE CASCADE,
    user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    job_type TEXT NOT NULL,
    status TEXT NOT NULL DEFAULT 'queued',
    progress_completed INTEGER NOT NULL DEFAULT 0,
    progress_total INTEGER NOT NULL DEFAULT 0,
    request_payload JSONB NOT NULL,
    result_payload JSONB,
    error_message TEXT,
    started_at TIMESTAMPTZ,
    finished_at TIMESTAMPTZ,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_agent_jobs_novel_id ON agent_jobs (novel_id);
CREATE INDEX idx_agent_jobs_user_id ON agent_jobs (user_id);
CREATE INDEX idx_agent_jobs_status ON agent_jobs (status);
CREATE INDEX idx_agent_jobs_created_at ON agent_jobs (created_at DESC);

CREATE TRIGGER trg_agent_jobs_updated_at
    BEFORE UPDATE ON agent_jobs
    FOR EACH ROW
    EXECUTE FUNCTION set_updated_at();

CREATE TABLE IF NOT EXISTS agent_job_events (
    id SERIAL PRIMARY KEY,
    job_id INTEGER NOT NULL REFERENCES agent_jobs(id) ON DELETE CASCADE,
    event_type TEXT NOT NULL,
    payload JSONB NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_agent_job_events_job_id ON agent_job_events (job_id, id);
CREATE INDEX idx_agent_job_events_created_at ON agent_job_events (created_at);

-- ========== 202603160001_data_integrity_fixes.sql ==========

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
