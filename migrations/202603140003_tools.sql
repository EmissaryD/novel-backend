-- ai_tools: AI 工具定义表（通用）
CREATE TABLE IF NOT EXISTS ai_tools (
    id SERIAL PRIMARY KEY,
    name TEXT NOT NULL UNIQUE,              -- 工具名称（函数名）
    description TEXT NOT NULL,              -- 工具描述
    parameters JSONB NOT NULL,              -- JSON Schema 参数定义
    is_builtin BOOLEAN NOT NULL DEFAULT FALSE,  -- 是否内置工具
    is_enabled BOOLEAN NOT NULL DEFAULT TRUE,   -- 是否启用
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS idx_ai_tools_name ON ai_tools (name);
CREATE INDEX IF NOT EXISTS idx_ai_tools_enabled ON ai_tools (is_enabled);

CREATE OR REPLACE TRIGGER trg_ai_tools_updated_at
    BEFORE UPDATE ON ai_tools
    FOR EACH ROW
    EXECUTE FUNCTION set_updated_at();

-- 插入默认工具
INSERT INTO ai_tools (name, description, parameters, is_builtin) VALUES
(
    'update_blueprint_field',
    '更新蓝图中的某个字段。当用户明确提供了某个概念要素时调用此工具。',
    '{
        "type": "object",
        "properties": {
            "field": {
                "type": "string",
                "enum": ["initial_spark", "genre", "tone", "prose_style", 
                         "protagonist_name", "protagonist_drive", "protagonist_flaw",
                         "central_conflict", "antagonist", "inciting_incident", 
                         "core_theme", "working_titles", "expected_chapters"],
                "description": "要更新的字段名称"
            },
            "value": {
                "type": "string",
                "description": "字段的值"
            }
        },
        "required": ["field", "value"]
    }'::jsonb,
    TRUE
),
(
    'update_multiple_fields',
    '批量更新蓝图中的多个字段。当用户一次提供了多个概念要素时调用此工具。',
    '{
        "type": "object",
        "properties": {
            "fields": {
                "type": "object",
                "description": "要更新的字段键值对",
                "properties": {
                    "initial_spark": {"type": "string"},
                    "genre": {"type": "string"},
                    "tone": {"type": "string"},
                    "prose_style": {"type": "string"},
                    "protagonist_name": {"type": "string"},
                    "protagonist_drive": {"type": "string"},
                    "protagonist_flaw": {"type": "string"},
                    "central_conflict": {"type": "string"},
                    "antagonist": {"type": "string"},
                    "inciting_incident": {"type": "string"},
                    "core_theme": {"type": "string"},
                    "working_titles": {"type": "array", "items": {"type": "string"}},
                    "expected_chapters": {"type": "integer"}
                }
            }
        },
        "required": ["fields"]
    }'::jsonb,
    TRUE
),
(
    'get_blueprint_status',
    '获取当前蓝图的完成状态和已收集的信息。',
    '{
        "type": "object",
        "properties": {}
    }'::jsonb,
    TRUE
),
(
    'suggest_next_question',
    '根据当前蓝图状态，建议下一个应该询问用户的问题。',
    '{
        "type": "object",
        "properties": {
            "context": {
                "type": "string",
                "description": "建议问题的上下文说明"
            }
        }
    }'::jsonb,
    TRUE
),
(
    'set_working_titles',
    '设置蓝图的备选标题列表。',
    '{
        "type": "object",
        "properties": {
            "titles": {
                "type": "array",
                "items": {"type": "string"},
                "description": "备选标题列表（建议提供3-6个）"
            }
        },
        "required": ["titles"]
    }'::jsonb,
    TRUE
),
(
    'set_expected_chapters',
    '设置蓝图的预期章节数量。',
    '{
        "type": "object",
        "properties": {
            "chapters": {
                "type": "integer",
                "description": "预期章节数量",
                "minimum": 1,
                "maximum": 10000
            }
        },
        "required": ["chapters"]
    }'::jsonb,
    TRUE
)
ON CONFLICT (name) DO NOTHING;
