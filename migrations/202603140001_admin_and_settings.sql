-- 添加 is_admin 字段到 users 表
ALTER TABLE users ADD COLUMN IF NOT EXISTS is_admin BOOLEAN NOT NULL DEFAULT FALSE;

-- 创建系统设置表
CREATE TABLE IF NOT EXISTS system_settings (
 key VARCHAR(64) PRIMARY KEY,
 value TEXT NOT NULL,
 description TEXT,
 created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
 updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- 插入默认设置：允许注册
INSERT INTO system_settings (key, value, description)
VALUES ('allow_registration', 'true', '是否允许新用户注册')
ON CONFLICT (key) DO NOTHING;

-- 为 system_settings 表添加 updated_at 触发器
CREATE OR REPLACE TRIGGER trg_system_settings_updated_at
 BEFORE UPDATE ON system_settings
 FOR EACH ROW
 EXECUTE FUNCTION set_updated_at();
