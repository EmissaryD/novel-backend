-- blueprints: 小说蓝图表
CREATE TABLE IF NOT EXISTS blueprints (
    id SERIAL PRIMARY KEY,
    novel_id INTEGER NOT NULL REFERENCES novels(id) ON DELETE CASCADE,
    status TEXT NOT NULL DEFAULT 'draft',  -- draft / in_progress / completed
    title TEXT,                            -- 故事标题
    initial_spark TEXT,                    -- 核心火花
    genre TEXT,                            -- 类型
    tone TEXT,                             -- 基调
    prose_style TEXT,                      -- 文风笔触
    protagonist_name TEXT,                 -- 主角名称
    protagonist_drive TEXT,                -- 核心驱动力
    protagonist_flaw TEXT,                 -- 致命缺陷
    central_conflict TEXT,                 -- 核心冲突
    antagonist TEXT,                       -- 对立面
    inciting_incident TEXT,                -- 催化事件
    core_theme TEXT,                       -- 核心主题
    working_titles TEXT[],                 -- 备选标题数组
    expected_chapters INTEGER,             -- 预期篇幅
    final_blueprint TEXT,                  -- 最终生成的蓝图
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS idx_blueprints_novel_id ON blueprints (novel_id);

CREATE OR REPLACE TRIGGER trg_blueprints_updated_at
    BEFORE UPDATE ON blueprints
    FOR EACH ROW
    EXECUTE FUNCTION set_updated_at();

-- concept_messages: 概念对话消息表
CREATE TABLE IF NOT EXISTS concept_messages (
    id SERIAL PRIMARY KEY,
    blueprint_id INTEGER NOT NULL REFERENCES blueprints(id) ON DELETE CASCADE,
    role TEXT NOT NULL,                    -- user / assistant
    content TEXT NOT NULL,
    checklist_snapshot JSONB,              -- AI内部清单状态快照(仅assistant消息)
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS idx_concept_messages_blueprint_id ON concept_messages (blueprint_id);
CREATE INDEX IF NOT EXISTS idx_concept_messages_created_at ON concept_messages (blueprint_id, created_at);
