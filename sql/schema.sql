CREATE TABLE "users" (
  "id" uuid PRIMARY KEY,
  "username" varchar(32) NOT NULL,
  "email" varchar(255) UNIQUE NOT NULL,
  "password_hash" text NOT NULL,
  "is_active" boolean NOT NULL DEFAULT true,
  "created_at" timestamptz NOT NULL DEFAULT (NOW()),
  "updated_at" timestamptz NOT NULL DEFAULT (NOW())
);

CREATE TABLE "novels" (
  "id" integer PRIMARY KEY,
  "user_id" uuid NOT NULL,
  "name" text NOT NULL,
  "description" text,
  "genre" text,
  "topic" text,
  "worldview" text,
  "outline" text,
  "protagonist_id" integer,
  "status" text DEFAULT 'draft',
  "total_chapters" integer DEFAULT 0,
  "created_at" datetime,
  "updated_at" datetime
);

CREATE TABLE "outlines" (
  "id" integer PRIMARY KEY,
  "novel_id" integer NOT NULL,
  "chapter_index" integer NOT NULL,
  "title" text,
  "summary" text,
  "goal" text,
  "conflict" text,
  "turning_point" text,
  "result" text,
  "foreshadowing" text,
  "created_at" datetime,
  "updated_at" datetime
);

CREATE TABLE "chapters" (
  "id" integer PRIMARY KEY,
  "novel_id" integer NOT NULL,
  "outline_id" integer,
  "chapter_index" integer NOT NULL,
  "title" text,
  "summary" text,
  "main_text" text,
  "word_count" integer DEFAULT 0,
  "status" text DEFAULT 'draft',
  "version" integer DEFAULT 1,
  "created_at" datetime,
  "updated_at" datetime
);

CREATE TABLE "chapter_versions" (
  "id" integer PRIMARY KEY,
  "chapter_id" integer NOT NULL,
  "version" integer NOT NULL,
  "main_text" text,
  "summary" text,
  "change_note" text,
  "model_name" text,
  "prompt" text,
  "created_at" datetime
);

CREATE TABLE "forces" (
  "id" integer PRIMARY KEY,
  "novel_id" integer NOT NULL,
  "name" text NOT NULL,
  "description" text,
  "ideology" text,
  "attitude" text,
  "position" text,
  "leader_character_id" integer,
  "created_at" datetime,
  "updated_at" datetime
);

CREATE TABLE "characters" (
  "id" integer PRIMARY KEY,
  "novel_id" integer NOT NULL,
  "name" text NOT NULL,
  "gender" text,
  "age" integer,
  "identity" text,
  "nickname" text,
  "personality" text,
  "appearance" text,
  "background" text,
  "goal" text,
  "secret" text,
  "ability" text,
  "level" text,
  "force_id" integer,
  "attitude_to_protagonist" text,
  "position" text,
  "is_protagonist" boolean DEFAULT false,
  "is_important" boolean DEFAULT false,
  "created_at" datetime,
  "updated_at" datetime
);

CREATE TABLE "character_relationships" (
  "id" integer PRIMARY KEY,
  "novel_id" integer NOT NULL,
  "character_id" integer NOT NULL,
  "related_character_id" integer NOT NULL,
  "relation_type" text,
  "description" text,
  "intimacy" integer DEFAULT 0,
  "created_at" datetime,
  "updated_at" datetime
);

CREATE TABLE "world_settings" (
  "id" integer PRIMARY KEY,
  "novel_id" integer NOT NULL,
  "category" text,
  "name" text NOT NULL,
  "content" text,
  "created_at" datetime,
  "updated_at" datetime
);

CREATE TABLE "locations" (
  "id" integer PRIMARY KEY,
  "novel_id" integer NOT NULL,
  "name" text NOT NULL,
  "parent_location_id" integer,
  "description" text,
  "faction_id" integer,
  "created_at" datetime,
  "updated_at" datetime
);

CREATE TABLE "plot_points" (
  "id" integer PRIMARY KEY,
  "novel_id" integer NOT NULL,
  "chapter_id" integer,
  "outline_id" integer,
  "title" text NOT NULL,
  "type" text,
  "content" text,
  "status" text DEFAULT 'planned',
  "related_character_id" integer,
  "created_at" datetime,
  "updated_at" datetime
);

CREATE TABLE "items" (
  "id" integer PRIMARY KEY,
  "novel_id" integer NOT NULL,
  "name" text NOT NULL,
  "category" text,
  "rarity" text,
  "description" text,
  "origin" text,
  "ability" text,
  "usage_rule" text,
  "side_effect" text,
  "current_owner_character_id" integer,
  "current_owner_force_id" integer,
  "current_location_id" integer,
  "status" text DEFAULT 'idle',
  "cooldown_remaining" integer DEFAULT 0,
  "max_cooldown" integer DEFAULT 0,
  "durability" integer DEFAULT 100,
  "max_durability" integer DEFAULT 100,
  "level" text,
  "is_plot_item" boolean DEFAULT false,
  "first_appearance_chapter_id" integer,
  "notes" text,
  "created_at" datetime,
  "updated_at" datetime
);

CREATE TABLE "item_state_logs" (
  "id" integer PRIMARY KEY,
  "novel_id" integer NOT NULL,
  "item_id" integer NOT NULL,
  "chapter_id" integer,
  "from_status" text,
  "to_status" text,
  "action" text,
  "actor_character_id" integer,
  "from_owner_character_id" integer,
  "to_owner_character_id" integer,
  "from_location_id" integer,
  "to_location_id" integer,
  "cooldown_remaining" integer DEFAULT 0,
  "durability" integer,
  "note" text,
  "created_at" datetime
);

CREATE TABLE "foreshadowings" (
  "id" integer PRIMARY KEY,
  "novel_id" integer NOT NULL,
  "title" text NOT NULL,
  "content" text NOT NULL,
  "category" text,
  "importance" text DEFAULT 'medium',
  "source_outline_id" integer,
  "source_chapter_id" integer,
  "source_text_excerpt" text,
  "expected_payoff" text,
  "payoff_outline_id" integer,
  "payoff_chapter_id" integer,
  "actual_payoff_text" text,
  "status" text DEFAULT 'planted',
  "related_character_id" integer,
  "related_item_id" integer,
  "notes" text,
  "created_at" datetime,
  "updated_at" datetime
);

CREATE TABLE "writing_configs" (
  "id" integer PRIMARY KEY,
  "novel_id" integer UNIQUE NOT NULL,
  "language" text DEFAULT 'zh-CN',
  "style" text,
  "tense" text,
  "perspective" text,
  "target_words_per_chapter" integer DEFAULT 3000,
  "model_name" text,
  "temperature" decimal,
  "extra_prompt" text,
  "created_at" datetime,
  "updated_at" datetime
);

CREATE TABLE "generation_logs" (
  "id" integer PRIMARY KEY,
  "novel_id" integer NOT NULL,
  "chapter_id" integer,
  "outline_id" integer,
  "action" text,
  "input_prompt" text,
  "output_text" text,
  "model_name" text,
  "status" text,
  "error_message" text,
  "created_at" datetime
);

CREATE UNIQUE INDEX ON "outlines" ("novel_id", "chapter_index");

CREATE UNIQUE INDEX ON "chapters" ("novel_id", "chapter_index");

CREATE INDEX ON "chapters" ("outline_id");

CREATE UNIQUE INDEX ON "chapter_versions" ("chapter_id", "version");

CREATE UNIQUE INDEX ON "forces" ("novel_id", "name");

CREATE INDEX ON "characters" ("novel_id", "name");

CREATE INDEX ON "characters" ("force_id");

CREATE INDEX ON "character_relationships" ("novel_id", "character_id", "related_character_id", "relation_type");

CREATE INDEX ON "character_relationships" ("character_id");

CREATE INDEX ON "character_relationships" ("related_character_id");

CREATE INDEX ON "world_settings" ("novel_id", "category", "name");

CREATE INDEX ON "locations" ("novel_id", "name");

CREATE INDEX ON "locations" ("parent_location_id");

CREATE INDEX ON "locations" ("faction_id");

CREATE INDEX ON "plot_points" ("novel_id");

CREATE INDEX ON "plot_points" ("chapter_id");

CREATE INDEX ON "plot_points" ("outline_id");

CREATE INDEX ON "plot_points" ("related_character_id");

CREATE INDEX ON "items" ("novel_id");

CREATE INDEX ON "items" ("current_owner_character_id");

CREATE INDEX ON "items" ("current_owner_force_id");

CREATE INDEX ON "items" ("current_location_id");

CREATE INDEX ON "items" ("first_appearance_chapter_id");

CREATE INDEX ON "items" ("novel_id", "name");

CREATE INDEX ON "items" ("novel_id", "status");

CREATE INDEX ON "items" ("novel_id", "is_plot_item");

CREATE INDEX ON "item_state_logs" ("novel_id");

CREATE INDEX ON "item_state_logs" ("item_id");

CREATE INDEX ON "item_state_logs" ("chapter_id");

CREATE INDEX ON "item_state_logs" ("actor_character_id");

CREATE INDEX ON "item_state_logs" ("from_owner_character_id");

CREATE INDEX ON "item_state_logs" ("to_owner_character_id");

CREATE INDEX ON "foreshadowings" ("novel_id");

CREATE INDEX ON "foreshadowings" ("source_outline_id");

CREATE INDEX ON "foreshadowings" ("source_chapter_id");

CREATE INDEX ON "foreshadowings" ("payoff_outline_id");

CREATE INDEX ON "foreshadowings" ("payoff_chapter_id");

CREATE INDEX ON "foreshadowings" ("related_character_id");

CREATE INDEX ON "foreshadowings" ("related_item_id");

CREATE INDEX ON "foreshadowings" ("novel_id", "status");

CREATE INDEX ON "foreshadowings" ("novel_id", "importance");

CREATE INDEX ON "generation_logs" ("novel_id");

CREATE INDEX ON "generation_logs" ("chapter_id");

CREATE INDEX ON "generation_logs" ("outline_id");

CREATE INDEX ON "generation_logs" ("novel_id", "action");

CREATE INDEX ON "generation_logs" ("novel_id", "status");

COMMENT ON COLUMN "users"."username" IS '用户名';

COMMENT ON COLUMN "users"."email" IS '邮箱';

COMMENT ON COLUMN "users"."password_hash" IS '密码哈希';

COMMENT ON COLUMN "users"."is_active" IS '是否激活';

COMMENT ON COLUMN "novels"."user_id" IS '所属用户ID';

COMMENT ON COLUMN "novels"."name" IS '书名';

COMMENT ON COLUMN "novels"."description" IS '作品简介';

COMMENT ON COLUMN "novels"."genre" IS '题材类型，如玄幻、都市、科幻';

COMMENT ON COLUMN "novels"."topic" IS '主题/核心母题';

COMMENT ON COLUMN "novels"."worldview" IS '世界观概述';

COMMENT ON COLUMN "novels"."outline" IS '全书总纲';

COMMENT ON COLUMN "novels"."protagonist_id" IS '主角角色ID';

COMMENT ON COLUMN "novels"."status" IS 'draft / ongoing / completed / paused';

COMMENT ON COLUMN "novels"."total_chapters" IS '预计或实际章节数';

COMMENT ON COLUMN "outlines"."chapter_index" IS '第几章';

COMMENT ON COLUMN "outlines"."title" IS '章节标题';

COMMENT ON COLUMN "outlines"."summary" IS '本章大纲';

COMMENT ON COLUMN "outlines"."goal" IS '本章目标';

COMMENT ON COLUMN "outlines"."conflict" IS '本章冲突';

COMMENT ON COLUMN "outlines"."turning_point" IS '本章转折';

COMMENT ON COLUMN "outlines"."result" IS '本章结果';

COMMENT ON COLUMN "outlines"."foreshadowing" IS '本章埋下的伏笔摘要';

COMMENT ON COLUMN "chapters"."outline_id" IS '对应章节大纲ID';

COMMENT ON COLUMN "chapters"."chapter_index" IS '章节序号';

COMMENT ON COLUMN "chapters"."title" IS '章节标题';

COMMENT ON COLUMN "chapters"."summary" IS '章节摘要';

COMMENT ON COLUMN "chapters"."main_text" IS '正文';

COMMENT ON COLUMN "chapters"."status" IS 'draft / generated / revised / published';

COMMENT ON COLUMN "chapters"."version" IS '当前版本号';

COMMENT ON COLUMN "chapter_versions"."main_text" IS '该版本正文';

COMMENT ON COLUMN "chapter_versions"."summary" IS '该版本摘要';

COMMENT ON COLUMN "chapter_versions"."change_note" IS '修改说明';

COMMENT ON COLUMN "chapter_versions"."model_name" IS '生成模型';

COMMENT ON COLUMN "chapter_versions"."prompt" IS '生成提示词';

COMMENT ON COLUMN "forces"."name" IS '势力/组织名称';

COMMENT ON COLUMN "forces"."description" IS '势力描述';

COMMENT ON COLUMN "forces"."ideology" IS '理念/宗旨';

COMMENT ON COLUMN "forces"."attitude" IS '对主角或主角阵营的态度变化';

COMMENT ON COLUMN "forces"."position" IS '定位：主角阵营/反派阵营/中立';

COMMENT ON COLUMN "forces"."leader_character_id" IS '首领角色ID';

COMMENT ON COLUMN "characters"."name" IS '角色名';

COMMENT ON COLUMN "characters"."identity" IS '身份，如宗门弟子、警察、皇子';

COMMENT ON COLUMN "characters"."nickname" IS '别名/称号';

COMMENT ON COLUMN "characters"."personality" IS '性格';

COMMENT ON COLUMN "characters"."appearance" IS '外貌特征';

COMMENT ON COLUMN "characters"."background" IS '背景经历';

COMMENT ON COLUMN "characters"."goal" IS '角色目标';

COMMENT ON COLUMN "characters"."secret" IS '秘密';

COMMENT ON COLUMN "characters"."ability" IS '能力/技能/功法';

COMMENT ON COLUMN "characters"."level" IS '境界/等级';

COMMENT ON COLUMN "characters"."force_id" IS '所属势力';

COMMENT ON COLUMN "characters"."attitude_to_protagonist" IS '对主角态度';

COMMENT ON COLUMN "characters"."position" IS '主角/配角/反派/路人';

COMMENT ON COLUMN "character_relationships"."character_id" IS '角色A';

COMMENT ON COLUMN "character_relationships"."related_character_id" IS '角色B';

COMMENT ON COLUMN "character_relationships"."relation_type" IS '朋友/敌人/师徒/恋人/亲属/同盟';

COMMENT ON COLUMN "character_relationships"."description" IS '关系描述';

COMMENT ON COLUMN "character_relationships"."intimacy" IS '关系强度，可正可负';

COMMENT ON COLUMN "world_settings"."category" IS '设定类别：地理/历史/体系/规则/种族/宗教';

COMMENT ON COLUMN "world_settings"."name" IS '设定项名称';

COMMENT ON COLUMN "world_settings"."content" IS '设定内容';

COMMENT ON COLUMN "locations"."parent_location_id" IS '上级地点';

COMMENT ON COLUMN "locations"."faction_id" IS '归属势力';

COMMENT ON COLUMN "plot_points"."title" IS '剧情点标题';

COMMENT ON COLUMN "plot_points"."type" IS '主线/支线/伏笔/反转/高潮';

COMMENT ON COLUMN "plot_points"."content" IS '剧情内容';

COMMENT ON COLUMN "plot_points"."status" IS 'planned / used / resolved';

COMMENT ON COLUMN "items"."name" IS '道具名称';

COMMENT ON COLUMN "items"."category" IS '道具类别：武器/法宝/药剂/证物/信物/装备/材料/货币/钥匙等';

COMMENT ON COLUMN "items"."rarity" IS '稀有度：common / uncommon / rare / epic / legendary';

COMMENT ON COLUMN "items"."description" IS '道具描述';

COMMENT ON COLUMN "items"."origin" IS '来源或来历';

COMMENT ON COLUMN "items"."ability" IS '功能/效果';

COMMENT ON COLUMN "items"."usage_rule" IS '使用规则或限制';

COMMENT ON COLUMN "items"."side_effect" IS '副作用';

COMMENT ON COLUMN "items"."current_owner_character_id" IS '当前持有角色';

COMMENT ON COLUMN "items"."current_owner_force_id" IS '当前所属势力';

COMMENT ON COLUMN "items"."current_location_id" IS '当前所在地点';

COMMENT ON COLUMN "items"."status" IS 'idle / equipped / used / cooling / damaged / broken / lost / sealed / consumed / destroyed';

COMMENT ON COLUMN "items"."cooldown_remaining" IS '剩余冷却时间，单位可由业务约定，如小时/天/章节';

COMMENT ON COLUMN "items"."max_cooldown" IS '最大冷却值';

COMMENT ON COLUMN "items"."durability" IS '耐久度';

COMMENT ON COLUMN "items"."max_durability" IS '最大耐久度';

COMMENT ON COLUMN "items"."level" IS '等级/阶位';

COMMENT ON COLUMN "items"."is_plot_item" IS '是否关键剧情道具';

COMMENT ON COLUMN "items"."first_appearance_chapter_id" IS '首次登场章节';

COMMENT ON COLUMN "items"."notes" IS '备注';

COMMENT ON COLUMN "item_state_logs"."chapter_id" IS '发生变化的章节';

COMMENT ON COLUMN "item_state_logs"."from_status" IS '变更前状态';

COMMENT ON COLUMN "item_state_logs"."to_status" IS '变更后状态';

COMMENT ON COLUMN "item_state_logs"."action" IS '触发动作：获得/装备/使用/冷却/修复/遗失/找回/摧毁/转移';

COMMENT ON COLUMN "item_state_logs"."actor_character_id" IS '触发变更的角色';

COMMENT ON COLUMN "item_state_logs"."from_owner_character_id" IS '变更前持有者';

COMMENT ON COLUMN "item_state_logs"."to_owner_character_id" IS '变更后持有者';

COMMENT ON COLUMN "item_state_logs"."from_location_id" IS '变更前地点';

COMMENT ON COLUMN "item_state_logs"."to_location_id" IS '变更后地点';

COMMENT ON COLUMN "item_state_logs"."cooldown_remaining" IS '变更后剩余冷却';

COMMENT ON COLUMN "item_state_logs"."durability" IS '变更后耐久';

COMMENT ON COLUMN "item_state_logs"."note" IS '补充说明';

COMMENT ON COLUMN "foreshadowings"."title" IS '伏笔标题';

COMMENT ON COLUMN "foreshadowings"."content" IS '伏笔内容';

COMMENT ON COLUMN "foreshadowings"."category" IS '伏笔类型：人物/设定/物品/事件/身份/阴谋';

COMMENT ON COLUMN "foreshadowings"."importance" IS 'low / medium / high / critical';

COMMENT ON COLUMN "foreshadowings"."source_outline_id" IS '最初埋设于哪个大纲';

COMMENT ON COLUMN "foreshadowings"."source_chapter_id" IS '最初埋设于哪一章';

COMMENT ON COLUMN "foreshadowings"."source_text_excerpt" IS '埋设时的原文片段';

COMMENT ON COLUMN "foreshadowings"."expected_payoff" IS '预期如何回收';

COMMENT ON COLUMN "foreshadowings"."payoff_outline_id" IS '计划在哪个大纲回收';

COMMENT ON COLUMN "foreshadowings"."payoff_chapter_id" IS '计划在哪一章回收';

COMMENT ON COLUMN "foreshadowings"."actual_payoff_text" IS '实际回收内容';

COMMENT ON COLUMN "foreshadowings"."status" IS 'planted / pending / paid_off / abandoned';

COMMENT ON COLUMN "foreshadowings"."related_character_id" IS '关联角色';

COMMENT ON COLUMN "foreshadowings"."related_item_id" IS '关联道具';

COMMENT ON COLUMN "foreshadowings"."notes" IS '备注';

COMMENT ON COLUMN "writing_configs"."style" IS '文风，如热血、轻松、压抑';

COMMENT ON COLUMN "writing_configs"."tense" IS '时态/叙述风格';

COMMENT ON COLUMN "writing_configs"."perspective" IS '第一人称/第三人称';

COMMENT ON COLUMN "writing_configs"."model_name" IS '默认模型';

COMMENT ON COLUMN "writing_configs"."temperature" IS '生成参数';

COMMENT ON COLUMN "writing_configs"."extra_prompt" IS '全局补充提示词';

COMMENT ON COLUMN "generation_logs"."action" IS '生成类型：生成大纲/扩写章节/润色/续写';

COMMENT ON COLUMN "generation_logs"."status" IS 'success / failed';

ALTER TABLE "novels" ADD CONSTRAINT "novel_user" FOREIGN KEY ("user_id") REFERENCES "users" ("id") DEFERRABLE INITIALLY IMMEDIATE;

ALTER TABLE "outlines" ADD CONSTRAINT "novel_outlines" FOREIGN KEY ("novel_id") REFERENCES "novels" ("id") DEFERRABLE INITIALLY IMMEDIATE;

ALTER TABLE "chapters" ADD CONSTRAINT "novel_chapters" FOREIGN KEY ("novel_id") REFERENCES "novels" ("id") DEFERRABLE INITIALLY IMMEDIATE;

ALTER TABLE "chapters" ADD CONSTRAINT "chapter_outline" FOREIGN KEY ("outline_id") REFERENCES "outlines" ("id") DEFERRABLE INITIALLY IMMEDIATE;

ALTER TABLE "chapter_versions" ADD CONSTRAINT "chapter_version_ref" FOREIGN KEY ("chapter_id") REFERENCES "chapters" ("id") DEFERRABLE INITIALLY IMMEDIATE;

ALTER TABLE "forces" ADD CONSTRAINT "novel_forces" FOREIGN KEY ("novel_id") REFERENCES "novels" ("id") DEFERRABLE INITIALLY IMMEDIATE;

ALTER TABLE "forces" ADD CONSTRAINT "force_leader" FOREIGN KEY ("leader_character_id") REFERENCES "characters" ("id") DEFERRABLE INITIALLY IMMEDIATE;

ALTER TABLE "characters" ADD CONSTRAINT "novel_characters" FOREIGN KEY ("novel_id") REFERENCES "novels" ("id") DEFERRABLE INITIALLY IMMEDIATE;

ALTER TABLE "characters" ADD CONSTRAINT "character_force" FOREIGN KEY ("force_id") REFERENCES "forces" ("id") DEFERRABLE INITIALLY IMMEDIATE;

ALTER TABLE "novels" ADD CONSTRAINT "novel_protagonist" FOREIGN KEY ("protagonist_id") REFERENCES "characters" ("id") DEFERRABLE INITIALLY IMMEDIATE;

ALTER TABLE "character_relationships" ADD CONSTRAINT "novel_relationships" FOREIGN KEY ("novel_id") REFERENCES "novels" ("id") DEFERRABLE INITIALLY IMMEDIATE;

ALTER TABLE "character_relationships" ADD CONSTRAINT "rel_character_a" FOREIGN KEY ("character_id") REFERENCES "characters" ("id") DEFERRABLE INITIALLY IMMEDIATE;

ALTER TABLE "character_relationships" ADD CONSTRAINT "rel_character_b" FOREIGN KEY ("related_character_id") REFERENCES "characters" ("id") DEFERRABLE INITIALLY IMMEDIATE;

ALTER TABLE "world_settings" ADD CONSTRAINT "novel_world_settings" FOREIGN KEY ("novel_id") REFERENCES "novels" ("id") DEFERRABLE INITIALLY IMMEDIATE;

ALTER TABLE "locations" ADD CONSTRAINT "novel_locations" FOREIGN KEY ("novel_id") REFERENCES "novels" ("id") DEFERRABLE INITIALLY IMMEDIATE;

ALTER TABLE "locations" ADD CONSTRAINT "parent_location" FOREIGN KEY ("parent_location_id") REFERENCES "locations" ("id") DEFERRABLE INITIALLY IMMEDIATE;

ALTER TABLE "locations" ADD CONSTRAINT "location_force" FOREIGN KEY ("faction_id") REFERENCES "forces" ("id") DEFERRABLE INITIALLY IMMEDIATE;

ALTER TABLE "plot_points" ADD CONSTRAINT "novel_plot_points" FOREIGN KEY ("novel_id") REFERENCES "novels" ("id") DEFERRABLE INITIALLY IMMEDIATE;

ALTER TABLE "plot_points" ADD CONSTRAINT "plot_chapter" FOREIGN KEY ("chapter_id") REFERENCES "chapters" ("id") DEFERRABLE INITIALLY IMMEDIATE;

ALTER TABLE "plot_points" ADD CONSTRAINT "plot_outline" FOREIGN KEY ("outline_id") REFERENCES "outlines" ("id") DEFERRABLE INITIALLY IMMEDIATE;

ALTER TABLE "plot_points" ADD CONSTRAINT "plot_character" FOREIGN KEY ("related_character_id") REFERENCES "characters" ("id") DEFERRABLE INITIALLY IMMEDIATE;

ALTER TABLE "items" ADD CONSTRAINT "novel_items" FOREIGN KEY ("novel_id") REFERENCES "novels" ("id") DEFERRABLE INITIALLY IMMEDIATE;

ALTER TABLE "items" ADD CONSTRAINT "item_owner_character" FOREIGN KEY ("current_owner_character_id") REFERENCES "characters" ("id") DEFERRABLE INITIALLY IMMEDIATE;

ALTER TABLE "items" ADD CONSTRAINT "item_owner_force" FOREIGN KEY ("current_owner_force_id") REFERENCES "forces" ("id") DEFERRABLE INITIALLY IMMEDIATE;

ALTER TABLE "items" ADD CONSTRAINT "item_location" FOREIGN KEY ("current_location_id") REFERENCES "locations" ("id") DEFERRABLE INITIALLY IMMEDIATE;

ALTER TABLE "items" ADD CONSTRAINT "item_first_appearance" FOREIGN KEY ("first_appearance_chapter_id") REFERENCES "chapters" ("id") DEFERRABLE INITIALLY IMMEDIATE;

ALTER TABLE "item_state_logs" ADD CONSTRAINT "novel_item_logs" FOREIGN KEY ("novel_id") REFERENCES "novels" ("id") DEFERRABLE INITIALLY IMMEDIATE;

ALTER TABLE "item_state_logs" ADD CONSTRAINT "item_log_item" FOREIGN KEY ("item_id") REFERENCES "items" ("id") DEFERRABLE INITIALLY IMMEDIATE;

ALTER TABLE "item_state_logs" ADD CONSTRAINT "item_log_chapter" FOREIGN KEY ("chapter_id") REFERENCES "chapters" ("id") DEFERRABLE INITIALLY IMMEDIATE;

ALTER TABLE "item_state_logs" ADD CONSTRAINT "item_log_actor" FOREIGN KEY ("actor_character_id") REFERENCES "characters" ("id") DEFERRABLE INITIALLY IMMEDIATE;

ALTER TABLE "item_state_logs" ADD CONSTRAINT "item_log_from_owner" FOREIGN KEY ("from_owner_character_id") REFERENCES "characters" ("id") DEFERRABLE INITIALLY IMMEDIATE;

ALTER TABLE "item_state_logs" ADD CONSTRAINT "item_log_to_owner" FOREIGN KEY ("to_owner_character_id") REFERENCES "characters" ("id") DEFERRABLE INITIALLY IMMEDIATE;

ALTER TABLE "item_state_logs" ADD CONSTRAINT "item_log_from_location" FOREIGN KEY ("from_location_id") REFERENCES "locations" ("id") DEFERRABLE INITIALLY IMMEDIATE;

ALTER TABLE "item_state_logs" ADD CONSTRAINT "item_log_to_location" FOREIGN KEY ("to_location_id") REFERENCES "locations" ("id") DEFERRABLE INITIALLY IMMEDIATE;

ALTER TABLE "foreshadowings" ADD CONSTRAINT "novel_foreshadowings" FOREIGN KEY ("novel_id") REFERENCES "novels" ("id") DEFERRABLE INITIALLY IMMEDIATE;

ALTER TABLE "foreshadowings" ADD CONSTRAINT "foreshadowing_source_outline" FOREIGN KEY ("source_outline_id") REFERENCES "outlines" ("id") DEFERRABLE INITIALLY IMMEDIATE;

ALTER TABLE "foreshadowings" ADD CONSTRAINT "foreshadowing_source_chapter" FOREIGN KEY ("source_chapter_id") REFERENCES "chapters" ("id") DEFERRABLE INITIALLY IMMEDIATE;

ALTER TABLE "foreshadowings" ADD CONSTRAINT "foreshadowing_payoff_outline" FOREIGN KEY ("payoff_outline_id") REFERENCES "outlines" ("id") DEFERRABLE INITIALLY IMMEDIATE;

ALTER TABLE "foreshadowings" ADD CONSTRAINT "foreshadowing_payoff_chapter" FOREIGN KEY ("payoff_chapter_id") REFERENCES "chapters" ("id") DEFERRABLE INITIALLY IMMEDIATE;

ALTER TABLE "foreshadowings" ADD CONSTRAINT "foreshadowing_character" FOREIGN KEY ("related_character_id") REFERENCES "characters" ("id") DEFERRABLE INITIALLY IMMEDIATE;

ALTER TABLE "foreshadowings" ADD CONSTRAINT "foreshadowing_item" FOREIGN KEY ("related_item_id") REFERENCES "items" ("id") DEFERRABLE INITIALLY IMMEDIATE;

ALTER TABLE "writing_configs" ADD CONSTRAINT "novel_configs" FOREIGN KEY ("novel_id") REFERENCES "novels" ("id") DEFERRABLE INITIALLY IMMEDIATE;

ALTER TABLE "generation_logs" ADD CONSTRAINT "novel_logs" FOREIGN KEY ("novel_id") REFERENCES "novels" ("id") DEFERRABLE INITIALLY IMMEDIATE;

ALTER TABLE "generation_logs" ADD CONSTRAINT "log_chapter" FOREIGN KEY ("chapter_id") REFERENCES "chapters" ("id") DEFERRABLE INITIALLY IMMEDIATE;

ALTER TABLE "generation_logs" ADD CONSTRAINT "log_outline" FOREIGN KEY ("outline_id") REFERENCES "outlines" ("id") DEFERRABLE INITIALLY IMMEDIATE;
