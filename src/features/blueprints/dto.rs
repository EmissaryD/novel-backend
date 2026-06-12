use serde::{Deserialize, Serialize};
use validator::Validate;

use crate::common::patch::Patch;

#[derive(Debug, Deserialize)]
pub struct CreateBlueprintRequest {
    pub initial_message: Option<String>,
}

#[derive(Debug, Deserialize, Validate)]
pub struct UpdateBlueprintRequest {
    #[serde(default)]
    pub title: Patch<String>,
    #[serde(default)]
    pub initial_spark: Patch<String>,
    #[serde(default)]
    pub genre: Patch<String>,
    #[serde(default)]
    pub tone: Patch<String>,
    #[serde(default)]
    pub prose_style: Patch<String>,
    #[serde(default)]
    pub protagonist_name: Patch<String>,
    #[serde(default)]
    pub protagonist_drive: Patch<String>,
    #[serde(default)]
    pub protagonist_flaw: Patch<String>,
    #[serde(default)]
    pub central_conflict: Patch<String>,
    #[serde(default)]
    pub antagonist: Patch<String>,
    #[serde(default)]
    pub inciting_incident: Patch<String>,
    #[serde(default)]
    pub core_theme: Patch<String>,
    #[serde(default)]
    pub working_titles: Patch<Vec<String>>,
    #[serde(default)]
    pub expected_chapters: Patch<i32>,
    #[serde(default)]
    pub final_blueprint: Patch<String>,
    pub status: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct SendMessageRequest {
    pub content: String,
}

#[derive(Debug, Deserialize)]
pub struct GenerateBlueprintRequest {
    // 可选的额外指令
    pub extra_instructions: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct ApplyToNovelRequest {
    /// 自定义小说名称（可选，优先级最高）
    pub custom_name: Option<String>,
}

/// 蓝图完成状态检查响应
#[derive(Debug, Serialize)]
pub struct BlueprintCompletionStatus {
    /// 是否已完成所有要素
    pub is_complete: bool,
    /// 完成百分比 (0-100)
    pub completion_percentage: u8,
    /// 已完成的要素列表
    pub completed_items: Vec<String>,
    /// 未完成的要素列表
    pub missing_items: Vec<String>,
    /// 各要素完成状态
    pub checklist: super::model::ConceptChecklist,
}

/// AI提取的小说信息
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExtractedNovelInfo {
    pub name: String,
    pub description: String,
    pub genre: String,
    pub topic: String,
    pub worldview: String,
    pub outline: String,
    pub total_chapters: i32,
    pub protagonist_name: String,
    pub protagonist_description: String,
}

/// 流式应用蓝图到小说的进度事件
#[derive(Debug, Clone, Serialize)]
#[serde(tag = "type")]
pub enum ApplyProgressEvent {
    /// 开始处理
    Started { blueprint_id: i32, novel_id: i32 },
    /// AI正在处理
    Processing { progress: u8, message: String },
    /// AI响应完成，正在解析
    Parsing { progress: u8 },
    /// 正在保存到数据库
    Saving { progress: u8 },
    /// 完成
    Completed {
        progress: u8,
        result: ApplyToNovelResult,
    },
    /// 错误
    Error { message: String },
}

#[derive(Debug, Clone, Serialize)]
pub struct ApplyToNovelResult {
    pub novel_id: i32,
    pub novel_name: String,
    pub genre: String,
    pub total_chapters: i32,
    pub protagonist_name: String,
    pub updated_fields: Vec<String>,
}
