use std::collections::{BTreeMap, HashMap, HashSet};

use ::time::OffsetDateTime;
use serde::{Deserialize, de::DeserializeOwned};
use serde_json::{Value, json};
use sqlx::{PgPool, Postgres, Transaction};
use tokio::{
    sync::mpsc,
    time::{self, Duration},
};
use uuid::Uuid;

use crate::{
    common::{
        error::{AppError, AppResult},
        pagination::PaginatedResponse,
    },
    features::{
        agents::dto::{
            AgentJobEventResponse, AgentJobEventsQuery, AgentJobEventsResponse,
            AgentJobListItemResponse, AgentJobResponse, AgentJobResumePreviewResponse,
            AgentJobsQuery, AgentRecord, AgentStageResult, BatchChapterEvent, BatchChapterResult,
            BatchChapterStep, BatchStepResult, ChapterQaIssue, ChapterStateUpdateResponse,
            CreationPipelinePreviewResponse, CreationPipelinePreviewStage,
            CreationPipelineResponse, CreationPipelineStageResult, CreationPipelineStep,
            CreationPlanResponse, CreationPlanStage, CreationRunResponse, CreationStage,
            DraftChapterRequest, DraftChapterResponse, ExecuteNovelRevisionPlanRequest,
            ExecuteNovelRevisionPlanResponse, ExportNovelQuery, ExportNovelResponse, NovelQaIssue,
            NovelRevisionTask, PlanNovelRevisionRequest, PlanNovelRevisionResponse,
            QaChapterRequest, QaChapterResponse, QaNovelRequest, QaNovelResponse,
            ReviseChapterRequest, ReviseChapterResponse, RunChapterBatchRequest,
            RunChapterBatchResponse, RunCreationPipelineRequest, RunCreationRequest,
            UpdateChapterStateRequest, default_bootstrap_stages,
        },
        chapters::Chapter,
        characters::{Character, CharacterRelationship},
        forces::Force,
        foreshadowings::model::Foreshadowing,
        items::model::Item,
        locations::model::Location,
        novels::{Novel, WritingConfig},
        outlines::Outline,
        plot_points::model::PlotPoint,
        world_settings::model::WorldSetting,
    },
    pkg::ai::{AiService, ChatMessage, ChatResult},
};

#[derive(Clone)]
pub struct CreationAgentService {
    db: PgPool,
    ai: AiService,
    model_name: String,
}

#[derive(Debug, Clone, Copy)]
struct CreationRunProgress {
    job_id: i32,
    progress_offset: i32,
    stage_event_type: &'static str,
}

enum PipelineStageRun<T> {
    Finished(T),
    Cancelled(T),
}

impl CreationAgentService {
    pub fn new(db: PgPool, ai: AiService, model_name: String) -> Self {
        Self { db, ai, model_name }
    }

    pub async fn plan(&self, user_id: Uuid, novel_id: i32) -> AppResult<CreationPlanResponse> {
        self.find_owned_novel(user_id, novel_id).await?;
        Ok(CreationPlanResponse {
            novel_id,
            stages: vec![
                CreationPlanStage {
                    stage: CreationStage::Novel,
                    title: CreationStage::Novel.title(),
                    description: "根据蓝图回填作品简介、题材、主题、世界观、总纲和预计章节数。",
                    writes: vec!["novels"],
                    dependencies: vec![],
                    approval_gate: true,
                },
                CreationPlanStage {
                    stage: CreationStage::World,
                    title: CreationStage::World.title(),
                    description: "生成力量体系、世界规则、历史背景、社会结构等 story bible 设定。",
                    writes: vec!["world_settings"],
                    dependencies: vec![CreationStage::Novel],
                    approval_gate: true,
                },
                CreationPlanStage {
                    stage: CreationStage::Cast,
                    title: CreationStage::Cast.title(),
                    description: "生成势力、主角、反派、配角和人物关系，并设置主角引用。",
                    writes: vec![
                        "forces",
                        "characters",
                        "character_relationships",
                        "novels.protagonist_id",
                    ],
                    dependencies: vec![CreationStage::Novel],
                    approval_gate: true,
                },
                CreationPlanStage {
                    stage: CreationStage::Locations,
                    title: CreationStage::Locations.title(),
                    description: "生成关键地点和地理/势力归属网络。",
                    writes: vec!["locations"],
                    dependencies: vec![CreationStage::World, CreationStage::Cast],
                    approval_gate: false,
                },
                CreationPlanStage {
                    stage: CreationStage::Items,
                    title: CreationStage::Items.title(),
                    description: "生成关键道具、线索物、能力限制和当前归属。",
                    writes: vec!["items"],
                    dependencies: vec![
                        CreationStage::World,
                        CreationStage::Cast,
                        CreationStage::Locations,
                    ],
                    approval_gate: false,
                },
                CreationPlanStage {
                    stage: CreationStage::Outline,
                    title: CreationStage::Outline.title(),
                    description: "生成全书章节纲，每章包含目标、冲突、转折、结果和伏笔摘要。",
                    writes: vec!["outlines"],
                    dependencies: vec![CreationStage::Novel, CreationStage::Cast],
                    approval_gate: true,
                },
                CreationPlanStage {
                    stage: CreationStage::PlotPoints,
                    title: CreationStage::PlotPoints.title(),
                    description: "生成主线、支线、反转、高潮等可跟踪剧情点。",
                    writes: vec!["plot_points"],
                    dependencies: vec![CreationStage::Outline],
                    approval_gate: false,
                },
                CreationPlanStage {
                    stage: CreationStage::Foreshadowings,
                    title: CreationStage::Foreshadowings.title(),
                    description: "生成伏笔投放和回收计划，绑定章节纲、角色或物品。",
                    writes: vec!["foreshadowings"],
                    dependencies: vec![CreationStage::Outline, CreationStage::PlotPoints],
                    approval_gate: false,
                },
                CreationPlanStage {
                    stage: CreationStage::ChapterDraft,
                    title: CreationStage::ChapterDraft.title(),
                    description: "基于 story bible、章节纲、前文摘要生成单章正文。",
                    writes: vec!["chapters", "chapter_versions", "generation_logs"],
                    dependencies: vec![CreationStage::Outline, CreationStage::Foreshadowings],
                    approval_gate: true,
                },
                CreationPlanStage {
                    stage: CreationStage::ChapterQa,
                    title: CreationStage::ChapterQa.title(),
                    description: "检查章节连续性、人物动机、物品状态、剧情点、伏笔和文风一致性。",
                    writes: vec!["generation_logs"],
                    dependencies: vec![CreationStage::ChapterDraft],
                    approval_gate: false,
                },
                CreationPlanStage {
                    stage: CreationStage::ChapterState,
                    title: CreationStage::ChapterState.title(),
                    description: "从章节正文抽取事实变化，回写人物、物品、剧情点和伏笔状态。",
                    writes: vec![
                        "chapters.summary",
                        "characters",
                        "character_relationships",
                        "items",
                        "plot_points",
                        "foreshadowings",
                        "generation_logs",
                    ],
                    dependencies: vec![CreationStage::ChapterDraft],
                    approval_gate: false,
                },
                CreationPlanStage {
                    stage: CreationStage::ChapterRevision,
                    title: CreationStage::ChapterRevision.title(),
                    description: "按连续性、人物动机、节奏、文风和伏笔一致性修订章节正文。",
                    writes: vec!["chapters", "chapter_versions", "generation_logs"],
                    dependencies: vec![
                        CreationStage::ChapterDraft,
                        CreationStage::ChapterQa,
                        CreationStage::ChapterState,
                    ],
                    approval_gate: true,
                },
            ],
        })
    }

    pub async fn run(
        &self,
        user_id: Uuid,
        novel_id: i32,
        req: RunCreationRequest,
    ) -> AppResult<CreationRunResponse> {
        self.run_inner(user_id, novel_id, req, None).await
    }

    async fn run_inner(
        &self,
        user_id: Uuid,
        novel_id: i32,
        req: RunCreationRequest,
        progress: Option<CreationRunProgress>,
    ) -> AppResult<CreationRunResponse> {
        let novel = self.find_owned_novel(user_id, novel_id).await?;
        let stages = normalize_stages(req.stages)?;
        validate_bootstrap_stages(&stages)?;
        let job_id = progress.map(|progress| progress.job_id);
        let stage_set: HashSet<CreationStage> = stages.iter().copied().collect();
        let chapter_count = normalize_chapter_count(req.chapter_count, novel.total_chapters);
        let context = self.load_context(novel_id, None).await?;
        let prompt =
            build_bootstrap_prompt(&context, &stages, chapter_count, req.extra_instructions);

        let (package, log_id) = self
            .generate_json::<CreationPackage>(
                novel_id,
                None,
                None,
                "agent.creation.bootstrap",
                prompt,
                0.35,
                7000,
            )
            .await?;

        let mut results = Vec::new();

        if stage_set.contains(&CreationStage::Novel) && self.should_continue_job(job_id).await? {
            let result = self
                .persist_novel(novel_id, &package, chapter_count)
                .await?;
            self.push_creation_stage_result(&mut results, result, progress)
                .await?;
        }
        if stage_set.contains(&CreationStage::World) && self.should_continue_job(job_id).await? {
            let result = self
                .persist_world_settings(novel_id, &package.world_settings)
                .await?;
            self.push_creation_stage_result(&mut results, result, progress)
                .await?;
        }
        if stage_set.contains(&CreationStage::Cast) && self.should_continue_job(job_id).await? {
            let result = self.persist_cast(novel_id, &package).await?;
            self.push_creation_stage_result(&mut results, result, progress)
                .await?;
        }
        if stage_set.contains(&CreationStage::Locations) && self.should_continue_job(job_id).await?
        {
            let result = self.persist_locations(novel_id, &package.locations).await?;
            self.push_creation_stage_result(&mut results, result, progress)
                .await?;
        }
        if stage_set.contains(&CreationStage::Items) && self.should_continue_job(job_id).await? {
            let result = self.persist_items(novel_id, &package.items).await?;
            self.push_creation_stage_result(&mut results, result, progress)
                .await?;
        }
        if stage_set.contains(&CreationStage::Outline) && self.should_continue_job(job_id).await? {
            let result = self.persist_outlines(novel_id, &package.outlines).await?;
            self.push_creation_stage_result(&mut results, result, progress)
                .await?;
        }
        if stage_set.contains(&CreationStage::PlotPoints)
            && self.should_continue_job(job_id).await?
        {
            let result = self
                .persist_plot_points(novel_id, &package.plot_points)
                .await?;
            self.push_creation_stage_result(&mut results, result, progress)
                .await?;
        }
        if stage_set.contains(&CreationStage::Foreshadowings)
            && self.should_continue_job(job_id).await?
        {
            let result = self
                .persist_foreshadowings(novel_id, &package.foreshadowings)
                .await?;
            self.push_creation_stage_result(&mut results, result, progress)
                .await?;
        }

        Ok(CreationRunResponse {
            novel_id,
            stages: results,
            generation_log_id: log_id,
        })
    }

    async fn push_creation_stage_result(
        &self,
        results: &mut Vec<AgentStageResult>,
        result: AgentStageResult,
        progress: Option<CreationRunProgress>,
    ) -> AppResult<()> {
        let completed_stages = results.len() as i32 + 1;
        self.record_creation_stage_progress(progress, completed_stages, &result)
            .await?;
        results.push(result);
        Ok(())
    }

    async fn record_creation_stage_progress(
        &self,
        progress: Option<CreationRunProgress>,
        completed_stages: i32,
        stage: &AgentStageResult,
    ) -> AppResult<()> {
        let Some(progress) = progress else {
            return Ok(());
        };
        self.update_agent_job_progress(
            progress.job_id,
            creation_run_progress_completed(progress, completed_stages),
        )
        .await?;
        self.insert_agent_job_event_payload(
            progress.job_id,
            progress.stage_event_type,
            json!({
                "type": progress.stage_event_type,
                "stage": stage.stage.as_str(),
                "status": stage.status,
                "summary": stage.summary,
                "records": stage.records,
            }),
        )
        .await
    }

    pub async fn export_novel(
        &self,
        user_id: Uuid,
        novel_id: i32,
        query: ExportNovelQuery,
    ) -> AppResult<ExportNovelResponse> {
        let novel = self.find_owned_novel(user_id, novel_id).await?;
        let format = normalize_export_format(query.format.as_deref())?;
        let status_filter = query
            .status
            .as_deref()
            .and_then(clean_str)
            .map(str::to_string);
        validate_chapter_index_range(query.start_chapter_index, query.end_chapter_index)?;
        let include_empty = query.include_empty.unwrap_or(false);
        let include_metadata = query.include_metadata.unwrap_or(false);

        let chapters = sqlx::query_as::<_, Chapter>(
            r#"SELECT * FROM chapters
               WHERE novel_id = $1
                 AND ($2::TEXT IS NULL OR status = $2)
                 AND ($3::INTEGER IS NULL OR chapter_index >= $3)
                 AND ($4::INTEGER IS NULL OR chapter_index <= $4)
               ORDER BY chapter_index"#,
        )
        .bind(novel_id)
        .bind(status_filter.as_deref())
        .bind(query.start_chapter_index)
        .bind(query.end_chapter_index)
        .fetch_all(&self.db)
        .await?;
        let chapters = chapters
            .into_iter()
            .filter(|chapter| {
                include_empty || chapter.main_text.as_deref().and_then(clean_str).is_some()
            })
            .collect::<Vec<_>>();
        let word_count = chapters
            .iter()
            .map(|chapter| {
                chapter
                    .main_text
                    .as_deref()
                    .map(|text| text.chars().count() as i32)
                    .unwrap_or(0)
            })
            .sum();
        let content = format_exported_novel(&novel, &chapters, format, include_metadata);

        Ok(ExportNovelResponse {
            novel_id,
            title: novel.name,
            format: format.as_str().to_string(),
            chapter_count: chapters.len(),
            word_count,
            content,
        })
    }

    pub async fn qa_novel(
        &self,
        user_id: Uuid,
        novel_id: i32,
        req: QaNovelRequest,
    ) -> AppResult<QaNovelResponse> {
        self.find_owned_novel(user_id, novel_id).await?;
        validate_novel_qa_range(req.start_chapter_index, req.end_chapter_index)?;
        let max_chapters = req.max_chapters.unwrap_or(80).clamp(1, 120);

        let chapters = self
            .load_novel_qa_chapters(
                novel_id,
                req.start_chapter_index,
                req.end_chapter_index,
                max_chapters,
            )
            .await?;
        if chapters.is_empty() {
            return Err(AppError::bad_request("没有可进行整书 QA 的章节正文"));
        }

        let context = self.load_context(novel_id, None).await?;
        let prompt = build_novel_qa_prompt(&context, &chapters, &req);
        let (report, log_id) = self
            .generate_json::<NovelQaPackage>(
                novel_id,
                None,
                None,
                "agent.creation.novel_qa",
                prompt,
                0.2,
                6000,
            )
            .await?;
        let word_count = chapters
            .iter()
            .map(|chapter| {
                chapter
                    .main_text
                    .as_deref()
                    .map(|text| text.chars().count() as i32)
                    .unwrap_or(0)
            })
            .sum();

        Ok(QaNovelResponse {
            novel_id,
            checked_chapters: chapters.len(),
            word_count,
            overall_score: report.overall_score.clamp(0, 100),
            summary: report
                .summary
                .and_then(|value| clean_str(&value).map(str::to_string))
                .unwrap_or_else(|| "AI 未返回整书 QA 摘要".to_string()),
            issues: report
                .issues
                .into_iter()
                .filter_map(novel_qa_issue_from_spec)
                .collect(),
            suggestions: report
                .suggestions
                .into_iter()
                .filter_map(|value| clean_str(&value).map(str::to_string))
                .collect(),
            generation_log_id: log_id,
        })
    }

    pub async fn plan_novel_revision(
        &self,
        user_id: Uuid,
        novel_id: i32,
        req: PlanNovelRevisionRequest,
    ) -> AppResult<PlanNovelRevisionResponse> {
        self.find_owned_novel(user_id, novel_id).await?;
        validate_chapter_index_range(req.start_chapter_index, req.end_chapter_index)?;
        let max_chapters = req.max_chapters.unwrap_or(80).clamp(1, 120);

        let chapters = self
            .load_novel_qa_chapters(
                novel_id,
                req.start_chapter_index,
                req.end_chapter_index,
                max_chapters,
            )
            .await?;
        if chapters.is_empty() {
            return Err(AppError::bad_request("没有可规划修订的章节正文"));
        }

        let context = self.load_context(novel_id, None).await?;
        let prompt = build_novel_revision_plan_prompt(&context, &chapters, &req);
        let (plan, log_id) = self
            .generate_json::<NovelRevisionPlanPackage>(
                novel_id,
                None,
                None,
                "agent.creation.revision_plan",
                prompt,
                0.25,
                6000,
            )
            .await?;
        let chapter_indexes = chapters
            .iter()
            .map(|chapter| chapter.chapter_index)
            .collect::<HashSet<_>>();
        let tasks = plan
            .tasks
            .into_iter()
            .filter_map(|spec| novel_revision_task_from_spec(spec, &chapter_indexes))
            .collect::<Vec<_>>();

        Ok(PlanNovelRevisionResponse {
            novel_id,
            planned_chapters: chapters.len(),
            summary: plan
                .summary
                .and_then(|value| clean_str(&value).map(str::to_string))
                .unwrap_or_else(|| {
                    if tasks.is_empty() {
                        "AI 未返回有效修订任务".to_string()
                    } else {
                        "整书修订计划已生成".to_string()
                    }
                }),
            tasks,
            generation_log_id: log_id,
        })
    }

    pub async fn execute_revision_plan(
        &self,
        user_id: Uuid,
        novel_id: i32,
        req: ExecuteNovelRevisionPlanRequest,
    ) -> AppResult<ExecuteNovelRevisionPlanResponse> {
        self.find_owned_novel(user_id, novel_id).await?;
        let grouped_tasks = group_revision_tasks_by_chapter(&req.tasks)?;

        let mut chapters = Vec::new();
        for (chapter_index, tasks) in &grouped_tasks {
            let (chapter_result, should_continue) = self
                .run_revision_plan_chapter(user_id, novel_id, *chapter_index, tasks, &req, None)
                .await?;
            chapters.push(chapter_result);
            if !should_continue {
                break;
            }
        }

        let (completed_steps, failed_steps) = count_batch_steps(&chapters);
        Ok(ExecuteNovelRevisionPlanResponse {
            novel_id,
            planned_chapters: grouped_tasks.len(),
            task_count: grouped_tasks.values().map(Vec::len).sum(),
            completed_steps,
            failed_steps,
            chapters,
        })
    }

    pub async fn draft_chapter(
        &self,
        user_id: Uuid,
        novel_id: i32,
        chapter_index: i32,
        req: DraftChapterRequest,
    ) -> AppResult<DraftChapterResponse> {
        self.find_owned_novel(user_id, novel_id).await?;
        if chapter_index < 1 {
            return Err(AppError::bad_request("章节序号必须大于 0"));
        }

        let overwrite = req.overwrite.unwrap_or(true);
        if !overwrite {
            if let Some(existing) = self.find_chapter_by_index(novel_id, chapter_index).await? {
                if existing
                    .main_text
                    .as_deref()
                    .is_some_and(|text| !text.trim().is_empty())
                {
                    return Ok(DraftChapterResponse {
                        novel_id,
                        chapter_id: existing.id,
                        chapter_index: existing.chapter_index,
                        title: existing.title,
                        word_count: existing.word_count,
                        status: existing.status,
                        version: existing.version,
                        generation_log_id: None,
                    });
                }
            }
        }

        let context = self.load_context(novel_id, Some(chapter_index)).await?;
        let target_words = req.target_words.unwrap_or(context.target_words_per_chapter);
        let prompt = build_chapter_prompt(
            &context,
            chapter_index,
            target_words.clamp(500, 20_000),
            req.extra_instructions,
        );
        let (draft, log_id) = self
            .generate_json::<ChapterDraftSpec>(
                novel_id,
                None,
                context.current_outline_id,
                "agent.creation.chapter_draft",
                prompt,
                0.65,
                6000,
            )
            .await?;

        let outline_id = context.current_outline_id;
        let chapter = self
            .upsert_chapter(
                novel_id,
                chapter_index,
                outline_id,
                draft.title.as_deref(),
                draft.summary.as_deref(),
                Some(&draft.main_text),
                "generated",
            )
            .await?;
        self.insert_chapter_version_with_note(
            &chapter,
            &draft.main_text,
            draft.summary.as_deref(),
            "agent chapter draft",
            "agent.creation.chapter_draft",
        )
        .await?;

        Ok(DraftChapterResponse {
            novel_id,
            chapter_id: chapter.id,
            chapter_index: chapter.chapter_index,
            title: chapter.title,
            word_count: chapter.word_count,
            status: chapter.status,
            version: chapter.version,
            generation_log_id: log_id,
        })
    }

    pub async fn update_chapter_state(
        &self,
        user_id: Uuid,
        novel_id: i32,
        chapter_index: i32,
        req: UpdateChapterStateRequest,
    ) -> AppResult<ChapterStateUpdateResponse> {
        self.find_owned_novel(user_id, novel_id).await?;
        let chapter = self
            .find_chapter_by_index(novel_id, chapter_index)
            .await?
            .ok_or_else(|| AppError::not_found("章节不存在"))?;
        let main_text = chapter
            .main_text
            .as_deref()
            .and_then(clean_str)
            .ok_or_else(|| AppError::bad_request("章节正文为空，无法回写状态"))?;

        let context = self.load_context(novel_id, Some(chapter_index)).await?;
        let prompt =
            build_state_update_prompt(&context, &chapter, main_text, req.extra_instructions);
        let (package, log_id) = self
            .generate_json::<ChapterStatePackage>(
                novel_id,
                Some(chapter.id),
                chapter.outline_id,
                "agent.creation.chapter_state_update",
                prompt,
                0.25,
                5000,
            )
            .await?;

        let mut updates = Vec::new();
        updates.push(
            self.persist_chapter_summary(&chapter, package.chapter_summary.as_deref())
                .await?,
        );
        updates.push(
            self.persist_character_updates(novel_id, &package.character_updates)
                .await?,
        );
        updates.push(
            self.persist_relationship_updates(novel_id, &package.relationship_updates)
                .await?,
        );
        updates.push(
            self.persist_item_updates(novel_id, chapter.id, &package.item_updates)
                .await?,
        );
        updates.push(
            self.persist_plot_point_updates(
                novel_id,
                chapter.id,
                chapter.outline_id,
                &package.plot_point_updates,
            )
            .await?,
        );
        updates.push(
            self.persist_foreshadowing_updates(
                novel_id,
                chapter.id,
                chapter.outline_id,
                &package.foreshadowing_updates,
            )
            .await?,
        );

        Ok(ChapterStateUpdateResponse {
            novel_id,
            chapter_id: chapter.id,
            chapter_index,
            updates,
            generation_log_id: log_id,
        })
    }

    pub async fn revise_chapter(
        &self,
        user_id: Uuid,
        novel_id: i32,
        chapter_index: i32,
        req: ReviseChapterRequest,
    ) -> AppResult<ReviseChapterResponse> {
        self.find_owned_novel(user_id, novel_id).await?;
        let chapter = self
            .find_chapter_by_index(novel_id, chapter_index)
            .await?
            .ok_or_else(|| AppError::not_found("章节不存在"))?;
        let main_text = chapter
            .main_text
            .as_deref()
            .and_then(clean_str)
            .ok_or_else(|| AppError::bad_request("章节正文为空，无法修订"))?;

        let context = self.load_context(novel_id, Some(chapter_index)).await?;
        let target_words = req
            .target_words
            .unwrap_or(chapter.word_count.max(context.target_words_per_chapter));
        let prompt = build_revision_prompt(
            &context,
            &chapter,
            main_text,
            target_words.clamp(500, 20_000),
            req.focus,
            req.extra_instructions,
        );
        let (revision, log_id) = self
            .generate_json::<ChapterRevisionSpec>(
                novel_id,
                Some(chapter.id),
                chapter.outline_id,
                "agent.creation.chapter_revision",
                prompt,
                0.45,
                7000,
            )
            .await?;

        let updated = self
            .upsert_chapter(
                novel_id,
                chapter_index,
                chapter.outline_id,
                revision.title.as_deref().or(chapter.title.as_deref()),
                revision.summary.as_deref().or(chapter.summary.as_deref()),
                Some(&revision.main_text),
                "revised",
            )
            .await?;
        self.insert_chapter_version_with_note(
            &updated,
            &revision.main_text,
            revision.summary.as_deref(),
            revision
                .change_note
                .as_deref()
                .unwrap_or("agent chapter revision"),
            "agent.creation.chapter_revision",
        )
        .await?;

        Ok(ReviseChapterResponse {
            novel_id,
            chapter_id: updated.id,
            chapter_index: updated.chapter_index,
            title: updated.title,
            word_count: updated.word_count,
            status: updated.status,
            version: updated.version,
            change_note: revision.change_note,
            generation_log_id: log_id,
        })
    }

    pub async fn qa_chapter(
        &self,
        user_id: Uuid,
        novel_id: i32,
        chapter_index: i32,
        req: QaChapterRequest,
    ) -> AppResult<QaChapterResponse> {
        self.find_owned_novel(user_id, novel_id).await?;
        let chapter = self
            .find_chapter_by_index(novel_id, chapter_index)
            .await?
            .ok_or_else(|| AppError::not_found("章节不存在"))?;
        let main_text = chapter
            .main_text
            .as_deref()
            .and_then(clean_str)
            .ok_or_else(|| AppError::bad_request("章节正文为空，无法进行 QA"))?;

        let context = self.load_context(novel_id, Some(chapter_index)).await?;
        let prompt = build_chapter_qa_prompt(
            &context,
            &chapter,
            main_text,
            req.focus,
            req.extra_instructions,
        );
        let (report, log_id) = self
            .generate_json::<ChapterQaPackage>(
                novel_id,
                Some(chapter.id),
                chapter.outline_id,
                "agent.creation.chapter_qa",
                prompt,
                0.2,
                4000,
            )
            .await?;

        Ok(QaChapterResponse {
            novel_id,
            chapter_id: chapter.id,
            chapter_index: chapter.chapter_index,
            overall_score: report.overall_score.clamp(0, 100),
            summary: report
                .summary
                .and_then(|value| clean_str(&value).map(str::to_string))
                .unwrap_or_else(|| "AI 未返回 QA 摘要".to_string()),
            issues: report
                .issues
                .into_iter()
                .filter_map(qa_issue_from_spec)
                .collect(),
            suggestions: report
                .suggestions
                .into_iter()
                .filter_map(|value| clean_str(&value).map(str::to_string))
                .collect(),
            generation_log_id: log_id,
        })
    }

    pub async fn run_chapter_batch(
        &self,
        user_id: Uuid,
        novel_id: i32,
        req: RunChapterBatchRequest,
    ) -> AppResult<RunChapterBatchResponse> {
        self.find_owned_novel(user_id, novel_id).await?;
        validate_batch_request(&req)?;

        let mut chapters = Vec::new();
        for chapter_index in req.start_chapter_index..=req.end_chapter_index {
            let (chapter_result, should_continue) = self
                .run_batch_chapter_steps(user_id, novel_id, chapter_index, &req, None)
                .await?;
            chapters.push(chapter_result);
            if !should_continue {
                break;
            }
        }

        let (completed_steps, failed_steps) = count_batch_steps(&chapters);
        Ok(RunChapterBatchResponse {
            novel_id,
            start_chapter_index: req.start_chapter_index,
            end_chapter_index: req.end_chapter_index,
            completed_steps,
            failed_steps,
            chapters,
        })
    }

    pub async fn stream_chapter_batch(
        &self,
        user_id: Uuid,
        novel_id: i32,
        req: RunChapterBatchRequest,
    ) -> AppResult<mpsc::Receiver<BatchChapterEvent>> {
        self.find_owned_novel(user_id, novel_id).await?;
        validate_batch_request(&req)?;

        let (tx, rx) = mpsc::channel(32);
        let service = self.clone();
        tokio::spawn(async move {
            let _ = tx
                .send(BatchChapterEvent::Started {
                    novel_id,
                    start_chapter_index: req.start_chapter_index,
                    end_chapter_index: req.end_chapter_index,
                })
                .await;

            let mut completed_steps = 0;
            let mut failed_steps = 0;
            for chapter_index in req.start_chapter_index..=req.end_chapter_index {
                if tx
                    .send(BatchChapterEvent::ChapterStarted { chapter_index })
                    .await
                    .is_err()
                {
                    return;
                }

                let (chapter_result, should_continue) = match service
                    .run_batch_chapter_steps(user_id, novel_id, chapter_index, &req, None)
                    .await
                {
                    Ok(result) => result,
                    Err(err) => {
                        failed_steps += 1;
                        let _ = tx
                            .send(BatchChapterEvent::Error {
                                chapter_index: Some(chapter_index),
                                step: None,
                                message: err.to_string(),
                            })
                            .await;
                        break;
                    }
                };

                for result in &chapter_result.steps {
                    if result.status == "succeeded" {
                        completed_steps += 1;
                    } else if result.status == "failed" {
                        failed_steps += 1;
                        let _ = tx
                            .send(BatchChapterEvent::Error {
                                chapter_index: Some(chapter_result.chapter_index),
                                step: Some(result.step),
                                message: result.message.clone(),
                            })
                            .await;
                    }

                    if tx
                        .send(BatchChapterEvent::StepFinished {
                            chapter_index: chapter_result.chapter_index,
                            result: result.clone(),
                        })
                        .await
                        .is_err()
                    {
                        return;
                    }
                }

                if tx
                    .send(BatchChapterEvent::ChapterFinished {
                        chapter_index: chapter_result.chapter_index,
                        steps: chapter_result.steps,
                    })
                    .await
                    .is_err()
                {
                    return;
                }

                if !should_continue {
                    break;
                }
            }

            let _ = tx
                .send(BatchChapterEvent::Finished {
                    completed_steps,
                    failed_steps,
                })
                .await;
        });

        Ok(rx)
    }

    pub async fn create_chapter_batch_job(
        &self,
        user_id: Uuid,
        novel_id: i32,
        req: RunChapterBatchRequest,
    ) -> AppResult<AgentJobResponse> {
        self.find_owned_novel(user_id, novel_id).await?;
        validate_batch_request(&req)?;

        let progress_total = estimate_batch_total_steps(&req);
        let request_payload = serde_json::to_value(&req)
            .map_err(|err| AppError::internal(format!("任务请求序列化失败: {err}")))?;
        let mut tx = self
            .begin_writing_agent_job_insert(user_id, novel_id)
            .await?;
        let job = sqlx::query_as::<_, AgentJobRow>(
            r#"INSERT INTO agent_jobs
               (novel_id, user_id, job_type, status, progress_completed, progress_total, request_payload)
               VALUES ($1, $2, 'chapter_batch', 'queued', 0, $3, $4)
               RETURNING *"#,
        )
        .bind(novel_id)
        .bind(user_id)
        .bind(progress_total)
        .bind(request_payload)
        .fetch_one(&mut *tx)
        .await?;
        tx.commit().await?;

        let job_id = job.id;
        let service = self.clone();
        tokio::spawn(async move {
            if let Err(err) = service
                .execute_chapter_batch_job(job_id, user_id, novel_id, req)
                .await
            {
                let message = err.to_string();
                tracing::error!(job_id, error = %message, "agent job failed");
                if service
                    .finish_agent_job_if_cancel_requested(job_id, None)
                    .await
                    .unwrap_or(false)
                {
                    return;
                }
                let event = BatchChapterEvent::Error {
                    chapter_index: None,
                    step: None,
                    message: message.clone(),
                };
                let _ = service.insert_agent_job_event(job_id, &event).await;
                let _ = service
                    .finish_agent_job(job_id, "failed", None, Some(&message))
                    .await;
            }
        });

        Ok(job.into())
    }

    pub async fn recover_interrupted_jobs(&self) -> AppResult<u64> {
        let rows = sqlx::query_as::<_, RecoveredAgentJobRow>(
            r#"WITH interrupted AS (
                   SELECT id, status AS previous_status
                   FROM agent_jobs
                   WHERE status IN ('queued', 'running', 'cancel_requested')
               ),
               updated AS (
                   UPDATE agent_jobs AS jobs
                   SET status = CASE
                           WHEN jobs.status = 'cancel_requested' THEN 'cancelled'
                           ELSE 'failed'
                       END,
                       error_message = CASE
                           WHEN jobs.status = 'cancel_requested' THEN '服务重启时任务已处于取消请求状态，已标记为取消'
                           ELSE '服务重启导致后台任务中断，请重试'
                       END,
                       finished_at = COALESCE(jobs.finished_at, NOW())
                   FROM interrupted
                   WHERE jobs.id = interrupted.id
                   RETURNING jobs.id, interrupted.previous_status, jobs.status
               )
               SELECT id, previous_status, status FROM updated"#,
        )
        .fetch_all(&self.db)
        .await?;

        for row in &rows {
            let expected_status =
                recovered_agent_job_status(&row.previous_status).unwrap_or(row.status.as_str());
            let event_type = recovered_agent_job_event_type(expected_status);
            self.insert_agent_job_event_payload(
                row.id,
                event_type,
                json!({
                    "type": event_type,
                    "previous_status": row.previous_status,
                    "status": row.status,
                    "message": recovered_agent_job_message(&row.previous_status),
                }),
            )
            .await?;
        }

        Ok(rows.len() as u64)
    }

    pub async fn create_creation_run_job(
        &self,
        user_id: Uuid,
        novel_id: i32,
        req: RunCreationRequest,
    ) -> AppResult<AgentJobResponse> {
        self.find_owned_novel(user_id, novel_id).await?;
        let stages = normalize_stages(req.stages.clone())?;
        validate_bootstrap_stages(&stages)?;

        let progress_total = count_unique_stages(&stages) as i32;
        let request_payload = serde_json::to_value(&req)
            .map_err(|err| AppError::internal(format!("任务请求序列化失败: {err}")))?;
        let mut tx = self
            .begin_writing_agent_job_insert(user_id, novel_id)
            .await?;
        let job = sqlx::query_as::<_, AgentJobRow>(
            r#"INSERT INTO agent_jobs
               (novel_id, user_id, job_type, status, progress_completed, progress_total, request_payload)
               VALUES ($1, $2, 'creation_run', 'queued', 0, $3, $4)
               RETURNING *"#,
        )
        .bind(novel_id)
        .bind(user_id)
        .bind(progress_total)
        .bind(request_payload)
        .fetch_one(&mut *tx)
        .await?;
        tx.commit().await?;

        let job_id = job.id;
        let service = self.clone();
        tokio::spawn(async move {
            if let Err(err) = service
                .execute_creation_run_job(job_id, user_id, novel_id, req, stages)
                .await
            {
                let message = err.to_string();
                tracing::error!(job_id, error = %message, "agent job failed");
                if service
                    .finish_agent_job_if_cancel_requested(job_id, None)
                    .await
                    .unwrap_or(false)
                {
                    return;
                }
                let _ = service
                    .insert_agent_job_event_payload(
                        job_id,
                        "error",
                        json!({
                            "type": "error",
                            "message": message,
                        }),
                    )
                    .await;
                let _ = service
                    .finish_agent_job(job_id, "failed", None, Some(&message))
                    .await;
            }
        });

        Ok(job.into())
    }

    pub async fn create_full_pipeline_job(
        &self,
        user_id: Uuid,
        novel_id: i32,
        req: RunCreationPipelineRequest,
    ) -> AppResult<AgentJobResponse> {
        let novel = self.find_owned_novel(user_id, novel_id).await?;
        validate_creation_pipeline_request(&novel, &req)?;

        let progress_total = estimate_creation_pipeline_total_steps(&novel, &req)?;
        let request_payload = serde_json::to_value(&req)
            .map_err(|err| AppError::internal(format!("任务请求序列化失败: {err}")))?;
        let mut tx = self
            .begin_writing_agent_job_insert(user_id, novel_id)
            .await?;
        let job = sqlx::query_as::<_, AgentJobRow>(
            r#"INSERT INTO agent_jobs
               (novel_id, user_id, job_type, status, progress_completed, progress_total, request_payload)
               VALUES ($1, $2, 'full_pipeline', 'queued', 0, $3, $4)
               RETURNING *"#,
        )
        .bind(novel_id)
        .bind(user_id)
        .bind(progress_total)
        .bind(request_payload)
        .fetch_one(&mut *tx)
        .await?;
        tx.commit().await?;

        let job_id = job.id;
        let service = self.clone();
        tokio::spawn(async move {
            if let Err(err) = service
                .execute_full_pipeline_job(job_id, user_id, novel_id, req)
                .await
            {
                let message = err.to_string();
                tracing::error!(job_id, error = %message, "agent job failed");
                if service
                    .finish_agent_job_if_cancel_requested(job_id, None)
                    .await
                    .unwrap_or(false)
                {
                    return;
                }
                let _ = service
                    .insert_agent_job_event_payload(
                        job_id,
                        "error",
                        json!({
                            "type": "error",
                            "message": message,
                        }),
                    )
                    .await;
                let _ = service
                    .finish_agent_job(job_id, "failed", None, Some(&message))
                    .await;
            }
        });

        Ok(job.into())
    }

    pub async fn preview_full_pipeline(
        &self,
        user_id: Uuid,
        novel_id: i32,
        req: RunCreationPipelineRequest,
    ) -> AppResult<CreationPipelinePreviewResponse> {
        let novel = self.find_owned_novel(user_id, novel_id).await?;
        preview_creation_pipeline(&novel, &req)
    }

    pub async fn create_novel_qa_job(
        &self,
        user_id: Uuid,
        novel_id: i32,
        req: QaNovelRequest,
    ) -> AppResult<AgentJobResponse> {
        self.find_owned_novel(user_id, novel_id).await?;
        validate_novel_qa_range(req.start_chapter_index, req.end_chapter_index)?;
        let max_chapters = req.max_chapters.unwrap_or(80).clamp(1, 120);
        if self
            .load_novel_qa_chapters(
                novel_id,
                req.start_chapter_index,
                req.end_chapter_index,
                max_chapters,
            )
            .await?
            .is_empty()
        {
            return Err(AppError::bad_request("没有可进行整书 QA 的章节正文"));
        }

        let request_payload = serde_json::to_value(&req)
            .map_err(|err| AppError::internal(format!("任务请求序列化失败: {err}")))?;
        let job = sqlx::query_as::<_, AgentJobRow>(
            r#"INSERT INTO agent_jobs
               (novel_id, user_id, job_type, status, progress_completed, progress_total, request_payload)
               VALUES ($1, $2, 'novel_qa', 'queued', 0, 1, $3)
               RETURNING *"#,
        )
        .bind(novel_id)
        .bind(user_id)
        .bind(request_payload)
        .fetch_one(&self.db)
        .await?;

        let job_id = job.id;
        let service = self.clone();
        tokio::spawn(async move {
            if let Err(err) = service
                .execute_novel_qa_job(job_id, user_id, novel_id, req)
                .await
            {
                let message = err.to_string();
                tracing::error!(job_id, error = %message, "agent job failed");
                if service
                    .finish_agent_job_if_cancel_requested(job_id, None)
                    .await
                    .unwrap_or(false)
                {
                    return;
                }
                let _ = service
                    .insert_agent_job_event_payload(
                        job_id,
                        "error",
                        json!({
                            "type": "error",
                            "message": message,
                        }),
                    )
                    .await;
                let _ = service
                    .finish_agent_job(job_id, "failed", None, Some(&message))
                    .await;
            }
        });

        Ok(job.into())
    }

    pub async fn create_revision_plan_job(
        &self,
        user_id: Uuid,
        novel_id: i32,
        req: PlanNovelRevisionRequest,
    ) -> AppResult<AgentJobResponse> {
        self.find_owned_novel(user_id, novel_id).await?;
        validate_chapter_index_range(req.start_chapter_index, req.end_chapter_index)?;
        let max_chapters = req.max_chapters.unwrap_or(80).clamp(1, 120);
        if self
            .load_novel_qa_chapters(
                novel_id,
                req.start_chapter_index,
                req.end_chapter_index,
                max_chapters,
            )
            .await?
            .is_empty()
        {
            return Err(AppError::bad_request("没有可规划修订的章节正文"));
        }

        let request_payload = serde_json::to_value(&req)
            .map_err(|err| AppError::internal(format!("任务请求序列化失败: {err}")))?;
        let job = sqlx::query_as::<_, AgentJobRow>(
            r#"INSERT INTO agent_jobs
               (novel_id, user_id, job_type, status, progress_completed, progress_total, request_payload)
               VALUES ($1, $2, 'revision_plan', 'queued', 0, 1, $3)
               RETURNING *"#,
        )
        .bind(novel_id)
        .bind(user_id)
        .bind(request_payload)
        .fetch_one(&self.db)
        .await?;

        let job_id = job.id;
        let service = self.clone();
        tokio::spawn(async move {
            if let Err(err) = service
                .execute_revision_plan_job(job_id, user_id, novel_id, req)
                .await
            {
                let message = err.to_string();
                tracing::error!(job_id, error = %message, "agent job failed");
                if service
                    .finish_agent_job_if_cancel_requested(job_id, None)
                    .await
                    .unwrap_or(false)
                {
                    return;
                }
                let _ = service
                    .insert_agent_job_event_payload(
                        job_id,
                        "error",
                        json!({
                            "type": "error",
                            "message": message,
                        }),
                    )
                    .await;
                let _ = service
                    .finish_agent_job(job_id, "failed", None, Some(&message))
                    .await;
            }
        });

        Ok(job.into())
    }

    pub async fn create_revision_run_job(
        &self,
        user_id: Uuid,
        novel_id: i32,
        req: ExecuteNovelRevisionPlanRequest,
    ) -> AppResult<AgentJobResponse> {
        self.find_owned_novel(user_id, novel_id).await?;
        let grouped_tasks = group_revision_tasks_by_chapter(&req.tasks)?;
        let progress_total = estimate_revision_run_total_steps(grouped_tasks.len(), &req).max(1);
        let request_payload = serde_json::to_value(&req)
            .map_err(|err| AppError::internal(format!("任务请求序列化失败: {err}")))?;
        let mut tx = self
            .begin_writing_agent_job_insert(user_id, novel_id)
            .await?;
        let job = sqlx::query_as::<_, AgentJobRow>(
            r#"INSERT INTO agent_jobs
               (novel_id, user_id, job_type, status, progress_completed, progress_total, request_payload)
               VALUES ($1, $2, 'revision_run', 'queued', 0, $3, $4)
               RETURNING *"#,
        )
        .bind(novel_id)
        .bind(user_id)
        .bind(progress_total)
        .bind(request_payload)
        .fetch_one(&mut *tx)
        .await?;
        tx.commit().await?;

        let job_id = job.id;
        let service = self.clone();
        tokio::spawn(async move {
            if let Err(err) = service
                .execute_revision_run_job(job_id, user_id, novel_id, req)
                .await
            {
                let message = err.to_string();
                tracing::error!(job_id, error = %message, "agent job failed");
                if service
                    .finish_agent_job_if_cancel_requested(job_id, None)
                    .await
                    .unwrap_or(false)
                {
                    return;
                }
                let _ = service
                    .insert_agent_job_event_payload(
                        job_id,
                        "error",
                        json!({
                            "type": "error",
                            "message": message,
                        }),
                    )
                    .await;
                let _ = service
                    .finish_agent_job(job_id, "failed", None, Some(&message))
                    .await;
            }
        });

        Ok(job.into())
    }

    pub async fn get_job(
        &self,
        user_id: Uuid,
        novel_id: i32,
        job_id: i32,
    ) -> AppResult<AgentJobResponse> {
        self.find_owned_agent_job(user_id, novel_id, job_id)
            .await
            .map(Into::into)
    }

    pub async fn cancel_job(
        &self,
        user_id: Uuid,
        novel_id: i32,
        job_id: i32,
    ) -> AppResult<AgentJobResponse> {
        let job = self.find_owned_agent_job(user_id, novel_id, job_id).await?;
        let target_status = match cancellable_agent_job_target_status(&job.status) {
            Some(status) => status,
            None if matches!(job.status.as_str(), "cancel_requested" | "cancelled") => {
                return Ok(job.into());
            }
            None if is_terminal_agent_job_status(&job.status) => {
                return Err(AppError::conflict("任务已结束，无法取消"));
            }
            None => return Err(AppError::bad_request("当前任务状态不支持取消")),
        };
        let message = if target_status == "cancelled" {
            "任务已取消"
        } else {
            "任务取消请求已提交"
        };
        let updated = sqlx::query_as::<_, AgentJobRow>(
            r#"UPDATE agent_jobs
               SET status = $4,
                   error_message = $5,
                   finished_at = CASE WHEN $4 = 'cancelled' THEN COALESCE(finished_at, NOW()) ELSE finished_at END
               WHERE id = $1 AND novel_id = $2 AND user_id = $3
                 AND status IN ('queued', 'running')
               RETURNING *"#,
        )
        .bind(job_id)
        .bind(novel_id)
        .bind(user_id)
        .bind(target_status)
        .bind(message)
        .fetch_optional(&self.db)
        .await?
        .ok_or_else(|| AppError::conflict("任务状态已变化，请重新查询"))?;

        self.insert_agent_job_event_payload(
            job_id,
            target_status,
            json!({
                "type": target_status,
                "previous_status": job.status,
                "status": updated.status,
                "message": message,
            }),
        )
        .await?;

        Ok(updated.into())
    }

    pub async fn retry_job(
        &self,
        user_id: Uuid,
        novel_id: i32,
        job_id: i32,
    ) -> AppResult<AgentJobResponse> {
        let job = self.find_owned_agent_job(user_id, novel_id, job_id).await?;
        if !is_retryable_agent_job_status(&job.status) {
            if matches!(
                job.status.as_str(),
                "queued" | "running" | "cancel_requested"
            ) {
                return Err(AppError::conflict("任务尚未结束，无法重试"));
            }
            if job.status == "succeeded" {
                return Err(AppError::conflict("任务已成功完成，无需重试"));
            }
            return Err(AppError::bad_request("当前任务状态不支持重试"));
        }

        let retried = match job.job_type.as_str() {
            "creation_run" => {
                let req = serde_json::from_value::<RunCreationRequest>(job.request_payload.clone())
                    .map_err(|err| AppError::internal(format!("任务请求反序列化失败: {err}")))?;
                self.create_creation_run_job(user_id, novel_id, req).await?
            }
            "chapter_batch" => {
                let req =
                    serde_json::from_value::<RunChapterBatchRequest>(job.request_payload.clone())
                        .map_err(|err| AppError::internal(format!("任务请求反序列化失败: {err}")))?;
                self.create_chapter_batch_job(user_id, novel_id, req)
                    .await?
            }
            "novel_qa" => {
                let req = serde_json::from_value::<QaNovelRequest>(job.request_payload.clone())
                    .map_err(|err| AppError::internal(format!("任务请求反序列化失败: {err}")))?;
                self.create_novel_qa_job(user_id, novel_id, req).await?
            }
            "revision_plan" => {
                let req =
                    serde_json::from_value::<PlanNovelRevisionRequest>(job.request_payload.clone())
                        .map_err(|err| {
                            AppError::internal(format!("任务请求反序列化失败: {err}"))
                        })?;
                self.create_revision_plan_job(user_id, novel_id, req)
                    .await?
            }
            "revision_run" => {
                let req = serde_json::from_value::<ExecuteNovelRevisionPlanRequest>(
                    job.request_payload.clone(),
                )
                .map_err(|err| AppError::internal(format!("任务请求反序列化失败: {err}")))?;
                self.create_revision_run_job(user_id, novel_id, req).await?
            }
            "full_pipeline" => {
                let req = serde_json::from_value::<RunCreationPipelineRequest>(
                    job.request_payload.clone(),
                )
                .map_err(|err| AppError::internal(format!("任务请求反序列化失败: {err}")))?;
                self.create_full_pipeline_job(user_id, novel_id, req)
                    .await?
            }
            _ => return Err(AppError::bad_request("未知任务类型，无法重试")),
        };

        let _ = self
            .insert_agent_job_event_payload(
                job_id,
                "retried",
                json!({
                    "type": "retried",
                    "new_job_id": retried.id,
                    "job_type": retried.job_type,
                }),
            )
            .await;

        Ok(retried)
    }

    pub async fn preview_job_resume(
        &self,
        user_id: Uuid,
        novel_id: i32,
        job_id: i32,
    ) -> AppResult<AgentJobResumePreviewResponse> {
        let job = self.find_owned_agent_job(user_id, novel_id, job_id).await?;
        preview_agent_job_resume(&job)
    }

    pub async fn resume_job(
        &self,
        user_id: Uuid,
        novel_id: i32,
        job_id: i32,
    ) -> AppResult<AgentJobResponse> {
        let job = self.find_owned_agent_job(user_id, novel_id, job_id).await?;
        let preview = preview_agent_job_resume(&job)?;
        if !preview.resumable {
            return Err(AppError::conflict(
                preview
                    .reason
                    .unwrap_or_else(|| "当前任务没有可续跑内容".to_string()),
            ));
        }

        let resume_job_type = preview
            .resume_job_type
            .clone()
            .ok_or_else(|| AppError::internal("续跑预览缺少任务类型"))?;
        let request_payload = preview
            .request_payload
            .clone()
            .ok_or_else(|| AppError::internal("续跑预览缺少请求载荷"))?;

        let resumed = match resume_job_type.as_str() {
            "creation_run" => {
                let req = serde_json::from_value::<RunCreationRequest>(request_payload)
                    .map_err(|err| AppError::internal(format!("续跑请求反序列化失败: {err}")))?;
                self.create_creation_run_job(user_id, novel_id, req).await?
            }
            "chapter_batch" => {
                let req = serde_json::from_value::<RunChapterBatchRequest>(request_payload)
                    .map_err(|err| AppError::internal(format!("续跑请求反序列化失败: {err}")))?;
                self.create_chapter_batch_job(user_id, novel_id, req)
                    .await?
            }
            "novel_qa" => {
                let req = serde_json::from_value::<QaNovelRequest>(request_payload)
                    .map_err(|err| AppError::internal(format!("续跑请求反序列化失败: {err}")))?;
                self.create_novel_qa_job(user_id, novel_id, req).await?
            }
            "revision_plan" => {
                let req = serde_json::from_value::<PlanNovelRevisionRequest>(request_payload)
                    .map_err(|err| AppError::internal(format!("续跑请求反序列化失败: {err}")))?;
                self.create_revision_plan_job(user_id, novel_id, req)
                    .await?
            }
            "revision_run" => {
                let req =
                    serde_json::from_value::<ExecuteNovelRevisionPlanRequest>(request_payload)
                        .map_err(|err| {
                            AppError::internal(format!("续跑请求反序列化失败: {err}"))
                        })?;
                self.create_revision_run_job(user_id, novel_id, req).await?
            }
            "full_pipeline" => {
                let req = serde_json::from_value::<RunCreationPipelineRequest>(request_payload)
                    .map_err(|err| AppError::internal(format!("续跑请求反序列化失败: {err}")))?;
                self.create_full_pipeline_job(user_id, novel_id, req)
                    .await?
            }
            _ => return Err(AppError::bad_request("未知任务类型，无法续跑")),
        };

        let _ = self
            .insert_agent_job_event_payload(
                job_id,
                "resumed",
                json!({
                    "type": "resumed",
                    "new_job_id": resumed.id,
                    "job_type": resumed.job_type,
                    "completed_stages": preview.completed_stages,
                    "completed_chapters": preview.completed_chapters,
                }),
            )
            .await;

        Ok(resumed)
    }

    pub async fn list_jobs(
        &self,
        user_id: Uuid,
        novel_id: i32,
        query: AgentJobsQuery,
    ) -> AppResult<PaginatedResponse<AgentJobListItemResponse>> {
        self.find_owned_novel(user_id, novel_id).await?;
        let status = query
            .status
            .as_deref()
            .and_then(clean_str)
            .map(str::to_string);
        let job_type = query
            .job_type
            .as_deref()
            .and_then(clean_str)
            .map(str::to_string);

        let total: (i64,) = sqlx::query_as(
            r#"SELECT COUNT(*) FROM agent_jobs
               WHERE novel_id = $1 AND user_id = $2
                 AND ($3::TEXT IS NULL OR status = $3)
                 AND ($4::TEXT IS NULL OR job_type = $4)"#,
        )
        .bind(novel_id)
        .bind(user_id)
        .bind(status.as_deref())
        .bind(job_type.as_deref())
        .fetch_one(&self.db)
        .await?;

        let jobs = sqlx::query_as::<_, AgentJobListRow>(
            r#"SELECT id,
                      novel_id,
                      user_id,
                      job_type,
                      status,
                      progress_completed,
                      progress_total,
                      result_payload IS NOT NULL AS has_result_payload,
                      error_message,
                      started_at,
                      finished_at,
                      created_at,
                      updated_at
               FROM agent_jobs
               WHERE novel_id = $1 AND user_id = $2
                 AND ($3::TEXT IS NULL OR status = $3)
                 AND ($4::TEXT IS NULL OR job_type = $4)
               ORDER BY created_at DESC, id DESC
               LIMIT $5 OFFSET $6"#,
        )
        .bind(novel_id)
        .bind(user_id)
        .bind(status.as_deref())
        .bind(job_type.as_deref())
        .bind(query.pagination.limit() as i64)
        .bind(query.pagination.offset() as i64)
        .fetch_all(&self.db)
        .await?
        .into_iter()
        .map(Into::into)
        .collect();

        Ok(PaginatedResponse::new(
            jobs,
            query.pagination.page,
            query.pagination.per_page,
            total.0 as u32,
        ))
    }

    pub async fn list_job_events(
        &self,
        user_id: Uuid,
        novel_id: i32,
        job_id: i32,
        query: AgentJobEventsQuery,
    ) -> AppResult<AgentJobEventsResponse> {
        self.find_owned_agent_job(user_id, novel_id, job_id).await?;
        let after_event_id = query.after_event_id.unwrap_or(0).max(0);
        let limit = query.limit.unwrap_or(100).clamp(1, 500);
        let (events, has_more) = self
            .load_agent_job_events_page_after(job_id, after_event_id, limit)
            .await?;
        let next_after_event_id = next_agent_job_event_cursor(after_event_id, &events);

        Ok(AgentJobEventsResponse {
            job_id,
            after_event_id,
            limit,
            next_after_event_id,
            has_more,
            events,
        })
    }

    pub async fn stream_job_events(
        &self,
        user_id: Uuid,
        novel_id: i32,
        job_id: i32,
        query: AgentJobEventsQuery,
    ) -> AppResult<mpsc::Receiver<AgentJobEventResponse>> {
        self.find_owned_agent_job(user_id, novel_id, job_id).await?;
        let mut after_event_id = query.after_event_id.unwrap_or(0).max(0);
        let limit = query.limit.unwrap_or(100).clamp(1, 500);
        let (tx, rx) = mpsc::channel(64);
        let service = self.clone();

        tokio::spawn(async move {
            let mut interval = time::interval(Duration::from_secs(1));

            loop {
                let should_close = match service
                    .send_agent_job_events_after(job_id, &mut after_event_id, limit, &tx)
                    .await
                {
                    Ok(()) => match service.load_agent_job_status(job_id).await {
                        Ok(Some(status)) => is_terminal_agent_job_status(&status),
                        Ok(None) => true,
                        Err(err) => {
                            let _ = tx
                                .send(stream_error_agent_job_event(job_id, after_event_id, err))
                                .await;
                            true
                        }
                    },
                    Err(err) => {
                        let _ = tx
                            .send(stream_error_agent_job_event(job_id, after_event_id, err))
                            .await;
                        true
                    }
                };

                if should_close {
                    let _ = service
                        .send_agent_job_events_after(job_id, &mut after_event_id, limit, &tx)
                        .await;
                    break;
                }

                if tx.is_closed() {
                    break;
                }
                interval.tick().await;
            }
        });

        Ok(rx)
    }

    async fn load_agent_job_events_after(
        &self,
        job_id: i32,
        after_event_id: i32,
        limit: i64,
    ) -> AppResult<Vec<AgentJobEventResponse>> {
        let events = sqlx::query_as::<_, AgentJobEventRow>(
            r#"SELECT * FROM agent_job_events
               WHERE job_id = $1 AND id > $2
               ORDER BY id
               LIMIT $3"#,
        )
        .bind(job_id)
        .bind(after_event_id)
        .bind(limit)
        .fetch_all(&self.db)
        .await?
        .into_iter()
        .map(Into::into)
        .collect();

        Ok(events)
    }

    async fn load_agent_job_events_page_after(
        &self,
        job_id: i32,
        after_event_id: i32,
        limit: i64,
    ) -> AppResult<(Vec<AgentJobEventResponse>, bool)> {
        let mut events: Vec<AgentJobEventResponse> = sqlx::query_as::<_, AgentJobEventRow>(
            r#"SELECT * FROM agent_job_events
               WHERE job_id = $1 AND id > $2
               ORDER BY id
               LIMIT $3"#,
        )
        .bind(job_id)
        .bind(after_event_id)
        .bind(limit + 1)
        .fetch_all(&self.db)
        .await?
        .into_iter()
        .map(Into::into)
        .collect();
        let has_more = events.len() as i64 > limit;
        if has_more {
            events.truncate(limit as usize);
        }

        Ok((events, has_more))
    }

    async fn send_agent_job_events_after(
        &self,
        job_id: i32,
        after_event_id: &mut i32,
        limit: i64,
        tx: &mpsc::Sender<AgentJobEventResponse>,
    ) -> AppResult<()> {
        loop {
            let events = self
                .load_agent_job_events_after(job_id, *after_event_id, limit)
                .await?;
            if events.is_empty() {
                return Ok(());
            }

            let fetched = events.len() as i64;
            for event in events {
                *after_event_id = event.id;
                if tx.send(event).await.is_err() {
                    return Ok(());
                }
            }

            if fetched < limit {
                return Ok(());
            }
        }
    }

    async fn load_agent_job_status(&self, job_id: i32) -> AppResult<Option<String>> {
        sqlx::query_scalar::<_, String>("SELECT status FROM agent_jobs WHERE id = $1")
            .bind(job_id)
            .fetch_optional(&self.db)
            .await
            .map_err(Into::into)
    }

    async fn execute_full_pipeline_job(
        &self,
        job_id: i32,
        user_id: Uuid,
        novel_id: i32,
        req: RunCreationPipelineRequest,
    ) -> AppResult<()> {
        if !self.mark_agent_job_running(job_id).await? {
            return Ok(());
        }

        let novel = self.find_owned_novel(user_id, novel_id).await?;
        validate_creation_pipeline_request(&novel, &req)?;
        let steps = creation_pipeline_steps(&req);
        let chapter_range = creation_pipeline_chapter_range(&novel, &req)?;
        let continue_on_error = req.continue_on_error.unwrap_or(false);
        self.insert_agent_job_event_payload(
            job_id,
            "started",
            json!({
                "type": "started",
                "novel_id": novel_id,
                "steps": steps.iter().map(|step| step.as_str()).collect::<Vec<_>>(),
                "start_chapter_index": chapter_range.0,
                "end_chapter_index": chapter_range.1,
                "continue_on_error": continue_on_error,
            }),
        )
        .await?;

        let mut stages = Vec::new();
        let mut completed_steps = 0;
        let mut failed_steps = 0;
        let mut processed_steps = 0;
        let mut novel_qa_result = None;
        let mut revision_plan_result = None;
        let mut stopped = false;

        if creation_pipeline_step_enabled(&req, CreationPipelineStep::CreationRun) {
            if self
                .finish_full_pipeline_if_cancel_requested(
                    job_id,
                    novel_id,
                    completed_steps,
                    failed_steps,
                    &stages,
                )
                .await?
            {
                return Ok(());
            }
            self.insert_pipeline_stage_started(job_id, CreationPipelineStep::CreationRun)
                .await?;
            let creation_req = effective_pipeline_creation_run_request(&novel, &req)?;
            let progress_weight =
                count_unique_stages(&normalize_stages(creation_req.stages.clone())?) as i32;
            let stage_result = match self
                .run_inner(
                    user_id,
                    novel_id,
                    creation_req,
                    Some(CreationRunProgress {
                        job_id,
                        progress_offset: processed_steps,
                        stage_event_type: "bootstrap_stage_finished",
                    }),
                )
                .await
            {
                Ok(result) => {
                    let result_value = pipeline_result_value(&result)?;
                    if self.is_agent_job_cancel_requested(job_id).await? {
                        let stage_result = pipeline_stage_result(
                            CreationPipelineStep::CreationRun,
                            "cancelled",
                            format!("基础创作已取消，已完成 {} 个阶段", result.stages.len()),
                            Some(result_value),
                        );
                        self.finish_full_pipeline_cancelled(
                            job_id,
                            novel_id,
                            completed_steps,
                            failed_steps,
                            stages,
                            stage_result,
                        )
                        .await?;
                        return Ok(());
                    }
                    pipeline_stage_result(
                        CreationPipelineStep::CreationRun,
                        "succeeded",
                        format!("基础创作完成 {} 个阶段", result.stages.len()),
                        Some(result_value),
                    )
                }
                Err(err) => {
                    pipeline_failed_stage_result(CreationPipelineStep::CreationRun, err.to_string())
                }
            };
            stopped = self
                .record_pipeline_stage_result(
                    job_id,
                    stage_result,
                    progress_weight,
                    continue_on_error,
                    &mut completed_steps,
                    &mut failed_steps,
                    &mut processed_steps,
                    &mut stages,
                )
                .await?;
            if self
                .finish_full_pipeline_if_cancel_requested(
                    job_id,
                    novel_id,
                    completed_steps,
                    failed_steps,
                    &stages,
                )
                .await?
            {
                return Ok(());
            }
        }

        if !stopped && creation_pipeline_step_enabled(&req, CreationPipelineStep::ChapterBatch) {
            if self
                .finish_full_pipeline_if_cancel_requested(
                    job_id,
                    novel_id,
                    completed_steps,
                    failed_steps,
                    &stages,
                )
                .await?
            {
                return Ok(());
            }
            self.insert_pipeline_stage_started(job_id, CreationPipelineStep::ChapterBatch)
                .await?;
            let batch_req = effective_pipeline_chapter_batch_request(&novel, &req)?;
            let stage_result = match self
                .run_pipeline_chapter_batch_stage(
                    job_id,
                    user_id,
                    novel_id,
                    batch_req.clone(),
                    &mut processed_steps,
                )
                .await
            {
                Ok(PipelineStageRun::Finished(result)) => {
                    let status = pipeline_batch_status(
                        result.failed_steps,
                        batch_req.continue_on_error.unwrap_or(false),
                    );
                    let result_value = pipeline_result_value(&result)?;
                    pipeline_stage_result(
                        CreationPipelineStep::ChapterBatch,
                        status,
                        format!(
                            "章节流水线完成，成功 {} 步，失败 {} 步",
                            result.completed_steps, result.failed_steps
                        ),
                        Some(result_value),
                    )
                }
                Ok(PipelineStageRun::Cancelled(result)) => {
                    let result_value = pipeline_result_value(&result)?;
                    let stage_result = pipeline_stage_result(
                        CreationPipelineStep::ChapterBatch,
                        "cancelled",
                        format!(
                            "章节流水线已取消，已完成 {} 步，失败 {} 步",
                            result.completed_steps, result.failed_steps
                        ),
                        Some(result_value),
                    );
                    self.finish_full_pipeline_cancelled(
                        job_id,
                        novel_id,
                        completed_steps,
                        failed_steps,
                        stages,
                        stage_result,
                    )
                    .await?;
                    return Ok(());
                }
                Err(err) => pipeline_failed_stage_result(
                    CreationPipelineStep::ChapterBatch,
                    err.to_string(),
                ),
            };
            stopped = self
                .record_pipeline_stage_result_without_progress(
                    job_id,
                    stage_result,
                    continue_on_error,
                    &mut completed_steps,
                    &mut failed_steps,
                    &mut stages,
                )
                .await?;
            if self
                .finish_full_pipeline_if_cancel_requested(
                    job_id,
                    novel_id,
                    completed_steps,
                    failed_steps,
                    &stages,
                )
                .await?
            {
                return Ok(());
            }
        }

        if !stopped && creation_pipeline_step_enabled(&req, CreationPipelineStep::NovelQa) {
            if self
                .finish_full_pipeline_if_cancel_requested(
                    job_id,
                    novel_id,
                    completed_steps,
                    failed_steps,
                    &stages,
                )
                .await?
            {
                return Ok(());
            }
            self.insert_pipeline_stage_started(job_id, CreationPipelineStep::NovelQa)
                .await?;
            let qa_req = effective_pipeline_novel_qa_request(&novel, &req)?;
            let stage_result = match self.qa_novel(user_id, novel_id, qa_req).await {
                Ok(result) => {
                    let result_value = pipeline_result_value(&result)?;
                    let message = format!(
                        "整书 QA 完成，评分 {}，发现 {} 个问题",
                        result.overall_score,
                        result.issues.len()
                    );
                    novel_qa_result = Some(result);
                    pipeline_stage_result(
                        CreationPipelineStep::NovelQa,
                        "succeeded",
                        message,
                        Some(result_value),
                    )
                }
                Err(err) => {
                    pipeline_failed_stage_result(CreationPipelineStep::NovelQa, err.to_string())
                }
            };
            stopped = self
                .record_pipeline_stage_result(
                    job_id,
                    stage_result,
                    1,
                    continue_on_error,
                    &mut completed_steps,
                    &mut failed_steps,
                    &mut processed_steps,
                    &mut stages,
                )
                .await?;
            if self
                .finish_full_pipeline_if_cancel_requested(
                    job_id,
                    novel_id,
                    completed_steps,
                    failed_steps,
                    &stages,
                )
                .await?
            {
                return Ok(());
            }
        }

        if !stopped && creation_pipeline_step_enabled(&req, CreationPipelineStep::RevisionPlan) {
            if self
                .finish_full_pipeline_if_cancel_requested(
                    job_id,
                    novel_id,
                    completed_steps,
                    failed_steps,
                    &stages,
                )
                .await?
            {
                return Ok(());
            }
            self.insert_pipeline_stage_started(job_id, CreationPipelineStep::RevisionPlan)
                .await?;
            let revision_plan_req =
                effective_pipeline_revision_plan_request(&novel, &req, novel_qa_result.as_ref())?;
            let stage_result = match self
                .plan_novel_revision(user_id, novel_id, revision_plan_req)
                .await
            {
                Ok(result) => {
                    let result_value = pipeline_result_value(&result)?;
                    let message =
                        format!("整书修订计划完成，生成 {} 个修订任务", result.tasks.len());
                    revision_plan_result = Some(result);
                    pipeline_stage_result(
                        CreationPipelineStep::RevisionPlan,
                        "succeeded",
                        message,
                        Some(result_value),
                    )
                }
                Err(err) => pipeline_failed_stage_result(
                    CreationPipelineStep::RevisionPlan,
                    err.to_string(),
                ),
            };
            stopped = self
                .record_pipeline_stage_result(
                    job_id,
                    stage_result,
                    1,
                    continue_on_error,
                    &mut completed_steps,
                    &mut failed_steps,
                    &mut processed_steps,
                    &mut stages,
                )
                .await?;
            if self
                .finish_full_pipeline_if_cancel_requested(
                    job_id,
                    novel_id,
                    completed_steps,
                    failed_steps,
                    &stages,
                )
                .await?
            {
                return Ok(());
            }
        }

        if !stopped && creation_pipeline_step_enabled(&req, CreationPipelineStep::RevisionRun) {
            if self
                .finish_full_pipeline_if_cancel_requested(
                    job_id,
                    novel_id,
                    completed_steps,
                    failed_steps,
                    &stages,
                )
                .await?
            {
                return Ok(());
            }
            self.insert_pipeline_stage_started(job_id, CreationPipelineStep::RevisionRun)
                .await?;
            let stage_result =
                match effective_pipeline_revision_run_request(&req, revision_plan_result.as_ref())?
                {
                    Some(revision_run_req) => {
                        let progress_weight =
                            pipeline_revision_run_progress_weight(&revision_run_req)?;
                        let progress_delta =
                            deferred_pipeline_revision_run_progress_delta(&req, progress_weight);
                        if progress_delta > 0 {
                            self.increment_agent_job_progress_total(job_id, progress_delta)
                                .await?;
                            self.insert_agent_job_event_payload(
                                job_id,
                                "progress_total_adjusted",
                                json!({
                                    "type": "progress_total_adjusted",
                                    "step": CreationPipelineStep::RevisionRun.as_str(),
                                    "title": CreationPipelineStep::RevisionRun.title(),
                                    "previous_progress_weight": 1,
                                    "progress_weight": progress_weight,
                                    "delta": progress_delta,
                                }),
                            )
                            .await?;
                        }
                        let stage_result = match self
                            .run_pipeline_revision_run_stage(
                                job_id,
                                user_id,
                                novel_id,
                                revision_run_req.clone(),
                                &mut processed_steps,
                            )
                            .await
                        {
                            Ok(PipelineStageRun::Finished(result)) => {
                                let status = pipeline_batch_status(
                                    result.failed_steps,
                                    revision_run_req.continue_on_error.unwrap_or(false),
                                );
                                let result_value = pipeline_result_value(&result)?;
                                pipeline_stage_result(
                                    CreationPipelineStep::RevisionRun,
                                    status,
                                    format!(
                                        "整书修订执行完成，成功 {} 步，失败 {} 步",
                                        result.completed_steps, result.failed_steps
                                    ),
                                    Some(result_value),
                                )
                            }
                            Ok(PipelineStageRun::Cancelled(result)) => {
                                let result_value = pipeline_result_value(&result)?;
                                let stage_result = pipeline_stage_result(
                                    CreationPipelineStep::RevisionRun,
                                    "cancelled",
                                    format!(
                                        "整书修订执行已取消，已完成 {} 步，失败 {} 步",
                                        result.completed_steps, result.failed_steps
                                    ),
                                    Some(result_value),
                                );
                                self.finish_full_pipeline_cancelled(
                                    job_id,
                                    novel_id,
                                    completed_steps,
                                    failed_steps,
                                    stages,
                                    stage_result,
                                )
                                .await?;
                                return Ok(());
                            }
                            Err(err) => pipeline_failed_stage_result(
                                CreationPipelineStep::RevisionRun,
                                err.to_string(),
                            ),
                        };
                        stopped = self
                            .record_pipeline_stage_result_without_progress(
                                job_id,
                                stage_result,
                                continue_on_error,
                                &mut completed_steps,
                                &mut failed_steps,
                                &mut stages,
                            )
                            .await?;
                        if self
                            .finish_full_pipeline_if_cancel_requested(
                                job_id,
                                novel_id,
                                completed_steps,
                                failed_steps,
                                &stages,
                            )
                            .await?
                        {
                            return Ok(());
                        }
                        None
                    }
                    None => Some(pipeline_stage_result(
                        CreationPipelineStep::RevisionRun,
                        "skipped",
                        "修订计划没有有效任务，跳过修订执行",
                        None,
                    )),
                };
            if let Some(stage_result) = stage_result {
                stopped = self
                    .record_pipeline_stage_result(
                        job_id,
                        stage_result,
                        1,
                        continue_on_error,
                        &mut completed_steps,
                        &mut failed_steps,
                        &mut processed_steps,
                        &mut stages,
                    )
                    .await?;
                if self
                    .finish_full_pipeline_if_cancel_requested(
                        job_id,
                        novel_id,
                        completed_steps,
                        failed_steps,
                        &stages,
                    )
                    .await?
                {
                    return Ok(());
                }
            }
        }

        if !stopped && creation_pipeline_step_enabled(&req, CreationPipelineStep::Export) {
            if self
                .finish_full_pipeline_if_cancel_requested(
                    job_id,
                    novel_id,
                    completed_steps,
                    failed_steps,
                    &stages,
                )
                .await?
            {
                return Ok(());
            }
            self.insert_pipeline_stage_started(job_id, CreationPipelineStep::Export)
                .await?;
            let export_query = effective_pipeline_export_query(&novel, &req)?;
            let stage_result = match self.export_novel(user_id, novel_id, export_query).await {
                Ok(result) => {
                    let result_value = pipeline_result_value(&result)?;
                    pipeline_stage_result(
                        CreationPipelineStep::Export,
                        "succeeded",
                        format!(
                            "章节导出完成，{} 章，{} 字",
                            result.chapter_count, result.word_count
                        ),
                        Some(result_value),
                    )
                }
                Err(err) => {
                    pipeline_failed_stage_result(CreationPipelineStep::Export, err.to_string())
                }
            };
            self.record_pipeline_stage_result(
                job_id,
                stage_result,
                1,
                continue_on_error,
                &mut completed_steps,
                &mut failed_steps,
                &mut processed_steps,
                &mut stages,
            )
            .await?;
            if self
                .finish_full_pipeline_if_cancel_requested(
                    job_id,
                    novel_id,
                    completed_steps,
                    failed_steps,
                    &stages,
                )
                .await?
            {
                return Ok(());
            }
        }

        let status = pipeline_response_status(&stages, continue_on_error);
        let response = CreationPipelineResponse {
            novel_id,
            status: status.to_string(),
            completed_steps,
            failed_steps,
            stages,
        };
        let result_payload = serde_json::to_value(&response)
            .map_err(|err| AppError::internal(format!("任务结果序列化失败: {err}")))?;

        if self
            .finish_agent_job_if_cancel_requested(job_id, Some(result_payload.clone()))
            .await?
        {
            return Ok(());
        }

        self.insert_agent_job_event_payload(
            job_id,
            "finished",
            json!({
                "type": "finished",
                "status": status,
                "completed_steps": completed_steps,
                "failed_steps": failed_steps,
            }),
        )
        .await?;

        let error_message =
            (status != "succeeded").then_some("完整创作流水线存在失败或部分失败阶段");
        self.finish_agent_job(job_id, status, Some(result_payload), error_message)
            .await?;

        Ok(())
    }

    async fn insert_pipeline_stage_started(
        &self,
        job_id: i32,
        step: CreationPipelineStep,
    ) -> AppResult<()> {
        self.insert_agent_job_event_payload(
            job_id,
            "stage_started",
            json!({
                "type": "stage_started",
                "step": step.as_str(),
                "title": step.title(),
            }),
        )
        .await
    }

    #[allow(clippy::too_many_arguments)]
    async fn record_pipeline_stage_result(
        &self,
        job_id: i32,
        result: CreationPipelineStageResult,
        progress_weight: i32,
        continue_on_error: bool,
        completed_steps: &mut u32,
        failed_steps: &mut u32,
        processed_steps: &mut i32,
        stages: &mut Vec<CreationPipelineStageResult>,
    ) -> AppResult<bool> {
        let should_stop = result.status == "failed" && !continue_on_error;
        if matches!(result.status.as_str(), "failed" | "completed_with_errors") {
            *failed_steps += 1;
        }
        if result.status == "failed" {
            self.insert_agent_job_event_payload(
                job_id,
                "error",
                json!({
                    "type": "error",
                    "step": result.step.as_str(),
                    "message": result.message.clone(),
                }),
            )
            .await?;
        } else {
            *completed_steps += 1;
        }

        *processed_steps += progress_weight.max(1);
        self.update_agent_job_progress(job_id, *processed_steps)
            .await?;
        self.insert_agent_job_event_payload(
            job_id,
            "stage_finished",
            json!({
                "type": "stage_finished",
                "step": result.step.as_str(),
                "title": result.title,
                "status": result.status.clone(),
                "message": result.message.clone(),
                "result": result.result.clone(),
            }),
        )
        .await?;
        stages.push(result);
        Ok(should_stop)
    }

    async fn record_pipeline_stage_result_without_progress(
        &self,
        job_id: i32,
        result: CreationPipelineStageResult,
        continue_on_error: bool,
        completed_steps: &mut u32,
        failed_steps: &mut u32,
        stages: &mut Vec<CreationPipelineStageResult>,
    ) -> AppResult<bool> {
        let should_stop = result.status == "failed" && !continue_on_error;
        if matches!(result.status.as_str(), "failed" | "completed_with_errors") {
            *failed_steps += 1;
        }
        if result.status == "failed" {
            self.insert_agent_job_event_payload(
                job_id,
                "error",
                json!({
                    "type": "error",
                    "step": result.step.as_str(),
                    "message": result.message.clone(),
                }),
            )
            .await?;
        } else {
            *completed_steps += 1;
        }

        self.insert_agent_job_event_payload(
            job_id,
            "stage_finished",
            json!({
                "type": "stage_finished",
                "step": result.step.as_str(),
                "title": result.title,
                "status": result.status.clone(),
                "message": result.message.clone(),
                "result": result.result.clone(),
            }),
        )
        .await?;
        stages.push(result);
        Ok(should_stop)
    }

    async fn finish_full_pipeline_cancelled(
        &self,
        job_id: i32,
        novel_id: i32,
        completed_steps: u32,
        failed_steps: u32,
        mut stages: Vec<CreationPipelineStageResult>,
        stage_result: CreationPipelineStageResult,
    ) -> AppResult<()> {
        self.insert_agent_job_event_payload(
            job_id,
            "stage_finished",
            json!({
                "type": "stage_finished",
                "step": stage_result.step.as_str(),
                "title": stage_result.title,
                "status": stage_result.status.clone(),
                "message": stage_result.message.clone(),
                "result": stage_result.result.clone(),
            }),
        )
        .await?;
        stages.push(stage_result);
        self.finish_full_pipeline_if_cancel_requested(
            job_id,
            novel_id,
            completed_steps,
            failed_steps,
            &stages,
        )
        .await?;
        Ok(())
    }

    async fn finish_full_pipeline_if_cancel_requested(
        &self,
        job_id: i32,
        novel_id: i32,
        completed_steps: u32,
        failed_steps: u32,
        stages: &[CreationPipelineStageResult],
    ) -> AppResult<bool> {
        if !self.is_agent_job_cancel_requested(job_id).await? {
            return Ok(false);
        }

        let response =
            cancelled_pipeline_response(novel_id, completed_steps, failed_steps, stages.to_vec());
        let result_payload = pipeline_result_value(&response)?;
        self.finish_agent_job_if_cancel_requested(job_id, Some(result_payload))
            .await
    }

    async fn run_pipeline_chapter_batch_stage(
        &self,
        job_id: i32,
        user_id: Uuid,
        novel_id: i32,
        req: RunChapterBatchRequest,
        processed_steps: &mut i32,
    ) -> AppResult<PipelineStageRun<RunChapterBatchResponse>> {
        self.insert_agent_job_event_payload(
            job_id,
            "stage_batch_started",
            json!({
                "type": "stage_batch_started",
                "step": CreationPipelineStep::ChapterBatch.as_str(),
                "start_chapter_index": req.start_chapter_index,
                "end_chapter_index": req.end_chapter_index,
            }),
        )
        .await?;

        let mut chapters = Vec::new();
        let mut completed_steps = 0;
        let mut failed_steps = 0;

        for chapter_index in req.start_chapter_index..=req.end_chapter_index {
            if self.is_agent_job_cancel_requested(job_id).await? {
                return Ok(PipelineStageRun::Cancelled(chapter_batch_response(
                    novel_id,
                    &req,
                    completed_steps,
                    failed_steps,
                    chapters,
                )));
            }

            self.insert_pipeline_batch_event(
                job_id,
                CreationPipelineStep::ChapterBatch,
                &BatchChapterEvent::ChapterStarted { chapter_index },
            )
            .await?;

            let (chapter_result, should_continue) = self
                .run_batch_chapter_steps(user_id, novel_id, chapter_index, &req, Some(job_id))
                .await?;

            self.record_pipeline_batch_chapter_result(
                job_id,
                CreationPipelineStep::ChapterBatch,
                &chapter_result,
                &mut completed_steps,
                &mut failed_steps,
                processed_steps,
            )
            .await?;
            chapters.push(chapter_result);

            if !should_continue {
                if self.is_agent_job_cancel_requested(job_id).await? {
                    return Ok(PipelineStageRun::Cancelled(chapter_batch_response(
                        novel_id,
                        &req,
                        completed_steps,
                        failed_steps,
                        chapters,
                    )));
                }
                break;
            }
        }

        self.insert_pipeline_batch_event(
            job_id,
            CreationPipelineStep::ChapterBatch,
            &BatchChapterEvent::Finished {
                completed_steps,
                failed_steps,
            },
        )
        .await?;

        Ok(PipelineStageRun::Finished(chapter_batch_response(
            novel_id,
            &req,
            completed_steps,
            failed_steps,
            chapters,
        )))
    }

    async fn run_pipeline_revision_run_stage(
        &self,
        job_id: i32,
        user_id: Uuid,
        novel_id: i32,
        req: ExecuteNovelRevisionPlanRequest,
        processed_steps: &mut i32,
    ) -> AppResult<PipelineStageRun<ExecuteNovelRevisionPlanResponse>> {
        let grouped_tasks = group_revision_tasks_by_chapter(&req.tasks)?;
        let task_count = grouped_tasks.values().map(Vec::len).sum::<usize>();
        self.insert_agent_job_event_payload(
            job_id,
            "stage_batch_started",
            json!({
                "type": "stage_batch_started",
                "step": CreationPipelineStep::RevisionRun.as_str(),
                "planned_chapters": grouped_tasks.len(),
                "task_count": task_count,
                "chapter_indexes": grouped_tasks.keys().copied().collect::<Vec<_>>(),
                "state_update_after_revision": req.state_update_after_revision.unwrap_or(false),
            }),
        )
        .await?;

        let mut chapters = Vec::new();
        let mut completed_steps = 0;
        let mut failed_steps = 0;

        for (chapter_index, tasks) in &grouped_tasks {
            if self.is_agent_job_cancel_requested(job_id).await? {
                return Ok(PipelineStageRun::Cancelled(revision_run_response(
                    novel_id,
                    grouped_tasks.len(),
                    task_count,
                    completed_steps,
                    failed_steps,
                    chapters,
                )));
            }

            self.insert_pipeline_batch_event(
                job_id,
                CreationPipelineStep::RevisionRun,
                &BatchChapterEvent::ChapterStarted {
                    chapter_index: *chapter_index,
                },
            )
            .await?;

            let (chapter_result, should_continue) = self
                .run_revision_plan_chapter(
                    user_id,
                    novel_id,
                    *chapter_index,
                    tasks,
                    &req,
                    Some(job_id),
                )
                .await?;

            self.record_pipeline_batch_chapter_result(
                job_id,
                CreationPipelineStep::RevisionRun,
                &chapter_result,
                &mut completed_steps,
                &mut failed_steps,
                processed_steps,
            )
            .await?;
            chapters.push(chapter_result);

            if !should_continue {
                if self.is_agent_job_cancel_requested(job_id).await? {
                    return Ok(PipelineStageRun::Cancelled(revision_run_response(
                        novel_id,
                        grouped_tasks.len(),
                        task_count,
                        completed_steps,
                        failed_steps,
                        chapters,
                    )));
                }
                break;
            }
        }

        self.insert_pipeline_batch_event(
            job_id,
            CreationPipelineStep::RevisionRun,
            &BatchChapterEvent::Finished {
                completed_steps,
                failed_steps,
            },
        )
        .await?;

        Ok(PipelineStageRun::Finished(revision_run_response(
            novel_id,
            grouped_tasks.len(),
            task_count,
            completed_steps,
            failed_steps,
            chapters,
        )))
    }

    #[allow(clippy::too_many_arguments)]
    async fn record_pipeline_batch_chapter_result(
        &self,
        job_id: i32,
        pipeline_step: CreationPipelineStep,
        chapter_result: &BatchChapterResult,
        completed_steps: &mut u32,
        failed_steps: &mut u32,
        processed_steps: &mut i32,
    ) -> AppResult<()> {
        for result in &chapter_result.steps {
            if result.status == "succeeded" {
                *completed_steps += 1;
            } else if result.status == "failed" {
                *failed_steps += 1;
                self.insert_pipeline_batch_event(
                    job_id,
                    pipeline_step,
                    &BatchChapterEvent::Error {
                        chapter_index: Some(chapter_result.chapter_index),
                        step: Some(result.step),
                        message: result.message.clone(),
                    },
                )
                .await?;
            }

            *processed_steps += 1;
            self.update_agent_job_progress(job_id, *processed_steps)
                .await?;
            self.insert_pipeline_batch_event(
                job_id,
                pipeline_step,
                &BatchChapterEvent::StepFinished {
                    chapter_index: chapter_result.chapter_index,
                    result: result.clone(),
                },
            )
            .await?;
        }

        self.insert_pipeline_batch_event(
            job_id,
            pipeline_step,
            &BatchChapterEvent::ChapterFinished {
                chapter_index: chapter_result.chapter_index,
                steps: chapter_result.steps.clone(),
            },
        )
        .await
    }

    async fn insert_pipeline_batch_event(
        &self,
        job_id: i32,
        pipeline_step: CreationPipelineStep,
        event: &BatchChapterEvent,
    ) -> AppResult<()> {
        let mut payload = pipeline_result_value(event)?;
        if let Some(object) = payload.as_object_mut() {
            object.insert(
                "pipeline_step".to_string(),
                Value::String(pipeline_step.as_str().to_string()),
            );
            object.insert(
                "pipeline_step_title".to_string(),
                Value::String(pipeline_step.title().to_string()),
            );
        }
        self.insert_agent_job_event_payload(
            job_id,
            pipeline_batch_event_type(pipeline_step, event),
            payload,
        )
        .await
    }

    async fn execute_creation_run_job(
        &self,
        job_id: i32,
        user_id: Uuid,
        novel_id: i32,
        req: RunCreationRequest,
        stages: Vec<CreationStage>,
    ) -> AppResult<()> {
        if !self.mark_agent_job_running(job_id).await? {
            return Ok(());
        }
        self.insert_agent_job_event_payload(
            job_id,
            "started",
            json!({
                "type": "started",
                "novel_id": novel_id,
                "stages": stages.iter().map(|stage| stage.as_str()).collect::<Vec<_>>(),
            }),
        )
        .await?;

        if self
            .finish_agent_job_if_cancel_requested(job_id, None)
            .await?
        {
            return Ok(());
        }

        let result = self
            .run_inner(
                user_id,
                novel_id,
                req,
                Some(CreationRunProgress {
                    job_id,
                    progress_offset: 0,
                    stage_event_type: "stage_finished",
                }),
            )
            .await?;

        let result_payload = serde_json::to_value(&result)
            .map_err(|err| AppError::internal(format!("任务结果序列化失败: {err}")))?;
        if self
            .finish_agent_job_if_cancel_requested(job_id, Some(result_payload.clone()))
            .await?
        {
            return Ok(());
        }

        self.insert_agent_job_event_payload(
            job_id,
            "finished",
            json!({
                "type": "finished",
                "completed_steps": result.stages.len(),
                "failed_steps": 0,
                "generation_log_id": result.generation_log_id,
            }),
        )
        .await?;

        self.finish_agent_job(job_id, "succeeded", Some(result_payload), None)
            .await?;

        Ok(())
    }

    async fn execute_novel_qa_job(
        &self,
        job_id: i32,
        user_id: Uuid,
        novel_id: i32,
        req: QaNovelRequest,
    ) -> AppResult<()> {
        if !self.mark_agent_job_running(job_id).await? {
            return Ok(());
        }
        self.insert_agent_job_event_payload(
            job_id,
            "started",
            json!({
                "type": "started",
                "novel_id": novel_id,
                "start_chapter_index": req.start_chapter_index,
                "end_chapter_index": req.end_chapter_index,
                "max_chapters": req.max_chapters,
            }),
        )
        .await?;

        if self
            .finish_agent_job_if_cancel_requested(job_id, None)
            .await?
        {
            return Ok(());
        }

        let result = self.qa_novel(user_id, novel_id, req).await?;
        self.update_agent_job_progress(job_id, 1).await?;
        let result_payload = serde_json::to_value(&result)
            .map_err(|err| AppError::internal(format!("任务结果序列化失败: {err}")))?;
        if self
            .finish_agent_job_if_cancel_requested(job_id, Some(result_payload.clone()))
            .await?
        {
            return Ok(());
        }

        self.insert_agent_job_event_payload(
            job_id,
            "finished",
            json!({
                "type": "finished",
                "checked_chapters": result.checked_chapters,
                "issues": result.issues.len(),
                "generation_log_id": result.generation_log_id,
            }),
        )
        .await?;

        self.finish_agent_job(job_id, "succeeded", Some(result_payload), None)
            .await?;

        Ok(())
    }

    async fn execute_revision_plan_job(
        &self,
        job_id: i32,
        user_id: Uuid,
        novel_id: i32,
        req: PlanNovelRevisionRequest,
    ) -> AppResult<()> {
        if !self.mark_agent_job_running(job_id).await? {
            return Ok(());
        }
        self.insert_agent_job_event_payload(
            job_id,
            "started",
            json!({
                "type": "started",
                "novel_id": novel_id,
                "start_chapter_index": req.start_chapter_index,
                "end_chapter_index": req.end_chapter_index,
                "max_chapters": req.max_chapters,
            }),
        )
        .await?;

        if self
            .finish_agent_job_if_cancel_requested(job_id, None)
            .await?
        {
            return Ok(());
        }

        let result = self.plan_novel_revision(user_id, novel_id, req).await?;
        self.update_agent_job_progress(job_id, 1).await?;
        let result_payload = serde_json::to_value(&result)
            .map_err(|err| AppError::internal(format!("任务结果序列化失败: {err}")))?;
        if self
            .finish_agent_job_if_cancel_requested(job_id, Some(result_payload.clone()))
            .await?
        {
            return Ok(());
        }

        self.insert_agent_job_event_payload(
            job_id,
            "finished",
            json!({
                "type": "finished",
                "planned_chapters": result.planned_chapters,
                "tasks": result.tasks.len(),
                "generation_log_id": result.generation_log_id,
            }),
        )
        .await?;

        self.finish_agent_job(job_id, "succeeded", Some(result_payload), None)
            .await?;

        Ok(())
    }

    async fn execute_revision_run_job(
        &self,
        job_id: i32,
        user_id: Uuid,
        novel_id: i32,
        req: ExecuteNovelRevisionPlanRequest,
    ) -> AppResult<()> {
        if !self.mark_agent_job_running(job_id).await? {
            return Ok(());
        }

        let grouped_tasks = group_revision_tasks_by_chapter(&req.tasks)?;
        let task_count = grouped_tasks.values().map(Vec::len).sum::<usize>();
        self.insert_agent_job_event_payload(
            job_id,
            "started",
            json!({
                "type": "started",
                "novel_id": novel_id,
                "planned_chapters": grouped_tasks.len(),
                "task_count": task_count,
                "chapter_indexes": grouped_tasks.keys().copied().collect::<Vec<_>>(),
                "state_update_after_revision": req.state_update_after_revision.unwrap_or(false),
            }),
        )
        .await?;

        let mut chapters = Vec::new();
        let mut completed_steps = 0;
        let mut failed_steps = 0;
        let mut processed_steps = 0;

        for (chapter_index, tasks) in &grouped_tasks {
            if self.is_agent_job_cancel_requested(job_id).await? {
                let response = revision_run_response(
                    novel_id,
                    grouped_tasks.len(),
                    task_count,
                    completed_steps,
                    failed_steps,
                    std::mem::take(&mut chapters),
                );
                let result_payload = serde_json::to_value(&response)
                    .map_err(|err| AppError::internal(format!("任务结果序列化失败: {err}")))?;
                self.finish_agent_job_if_cancel_requested(job_id, Some(result_payload))
                    .await?;
                return Ok(());
            }

            self.insert_agent_job_event(
                job_id,
                &BatchChapterEvent::ChapterStarted {
                    chapter_index: *chapter_index,
                },
            )
            .await?;

            let (chapter_result, should_continue) = self
                .run_revision_plan_chapter(
                    user_id,
                    novel_id,
                    *chapter_index,
                    tasks,
                    &req,
                    Some(job_id),
                )
                .await?;

            for result in &chapter_result.steps {
                if result.status == "succeeded" {
                    completed_steps += 1;
                } else if result.status == "failed" {
                    failed_steps += 1;
                    self.insert_agent_job_event(
                        job_id,
                        &BatchChapterEvent::Error {
                            chapter_index: Some(chapter_result.chapter_index),
                            step: Some(result.step),
                            message: result.message.clone(),
                        },
                    )
                    .await?;
                }

                processed_steps += 1;
                self.update_agent_job_progress(job_id, processed_steps)
                    .await?;
                self.insert_agent_job_event(
                    job_id,
                    &BatchChapterEvent::StepFinished {
                        chapter_index: chapter_result.chapter_index,
                        result: result.clone(),
                    },
                )
                .await?;
            }

            self.insert_agent_job_event(
                job_id,
                &BatchChapterEvent::ChapterFinished {
                    chapter_index: chapter_result.chapter_index,
                    steps: chapter_result.steps.clone(),
                },
            )
            .await?;
            chapters.push(chapter_result);

            if !should_continue {
                break;
            }
        }

        let response = ExecuteNovelRevisionPlanResponse {
            novel_id,
            planned_chapters: grouped_tasks.len(),
            task_count,
            completed_steps,
            failed_steps,
            chapters,
        };
        let result_payload = serde_json::to_value(&response)
            .map_err(|err| AppError::internal(format!("任务结果序列化失败: {err}")))?;

        if self
            .finish_agent_job_if_cancel_requested(job_id, Some(result_payload.clone()))
            .await?
        {
            return Ok(());
        }

        self.insert_agent_job_event(
            job_id,
            &BatchChapterEvent::Finished {
                completed_steps,
                failed_steps,
            },
        )
        .await?;

        let status = if failed_steps == 0 {
            "succeeded"
        } else if req.continue_on_error.unwrap_or(false) {
            "completed_with_errors"
        } else {
            "failed"
        };
        let error_message = (failed_steps > 0).then_some("整书修订执行存在失败步骤");
        self.finish_agent_job(job_id, status, Some(result_payload), error_message)
            .await?;

        Ok(())
    }

    async fn execute_chapter_batch_job(
        &self,
        job_id: i32,
        user_id: Uuid,
        novel_id: i32,
        req: RunChapterBatchRequest,
    ) -> AppResult<()> {
        if !self.mark_agent_job_running(job_id).await? {
            return Ok(());
        }
        self.insert_agent_job_event(
            job_id,
            &BatchChapterEvent::Started {
                novel_id,
                start_chapter_index: req.start_chapter_index,
                end_chapter_index: req.end_chapter_index,
            },
        )
        .await?;

        let mut chapters = Vec::new();
        let mut completed_steps = 0;
        let mut failed_steps = 0;
        let mut processed_steps = 0;

        for chapter_index in req.start_chapter_index..=req.end_chapter_index {
            if self.is_agent_job_cancel_requested(job_id).await? {
                let response = chapter_batch_response(
                    novel_id,
                    &req,
                    completed_steps,
                    failed_steps,
                    std::mem::take(&mut chapters),
                );
                let result_payload = serde_json::to_value(&response)
                    .map_err(|err| AppError::internal(format!("任务结果序列化失败: {err}")))?;
                self.finish_agent_job_if_cancel_requested(job_id, Some(result_payload))
                    .await?;
                return Ok(());
            }

            self.insert_agent_job_event(
                job_id,
                &BatchChapterEvent::ChapterStarted { chapter_index },
            )
            .await?;

            let (chapter_result, should_continue) = self
                .run_batch_chapter_steps(user_id, novel_id, chapter_index, &req, Some(job_id))
                .await?;

            for result in &chapter_result.steps {
                if result.status == "succeeded" {
                    completed_steps += 1;
                } else if result.status == "failed" {
                    failed_steps += 1;
                    self.insert_agent_job_event(
                        job_id,
                        &BatchChapterEvent::Error {
                            chapter_index: Some(chapter_result.chapter_index),
                            step: Some(result.step),
                            message: result.message.clone(),
                        },
                    )
                    .await?;
                }

                processed_steps += 1;
                self.update_agent_job_progress(job_id, processed_steps)
                    .await?;
                self.insert_agent_job_event(
                    job_id,
                    &BatchChapterEvent::StepFinished {
                        chapter_index: chapter_result.chapter_index,
                        result: result.clone(),
                    },
                )
                .await?;
            }

            self.insert_agent_job_event(
                job_id,
                &BatchChapterEvent::ChapterFinished {
                    chapter_index: chapter_result.chapter_index,
                    steps: chapter_result.steps.clone(),
                },
            )
            .await?;
            chapters.push(chapter_result);

            if !should_continue {
                break;
            }
        }

        let response = RunChapterBatchResponse {
            novel_id,
            start_chapter_index: req.start_chapter_index,
            end_chapter_index: req.end_chapter_index,
            completed_steps,
            failed_steps,
            chapters,
        };
        let result_payload = serde_json::to_value(&response)
            .map_err(|err| AppError::internal(format!("任务结果序列化失败: {err}")))?;

        if self
            .finish_agent_job_if_cancel_requested(job_id, Some(result_payload.clone()))
            .await?
        {
            return Ok(());
        }

        self.insert_agent_job_event(
            job_id,
            &BatchChapterEvent::Finished {
                completed_steps,
                failed_steps,
            },
        )
        .await?;

        let status = if failed_steps == 0 {
            "succeeded"
        } else if req.continue_on_error.unwrap_or(false) {
            "completed_with_errors"
        } else {
            "failed"
        };
        let error_message = (failed_steps > 0).then_some("章节批处理存在失败步骤");
        self.finish_agent_job(job_id, status, Some(result_payload), error_message)
            .await?;

        Ok(())
    }

    async fn run_batch_chapter_steps(
        &self,
        user_id: Uuid,
        novel_id: i32,
        chapter_index: i32,
        req: &RunChapterBatchRequest,
        job_id: Option<i32>,
    ) -> AppResult<(BatchChapterResult, bool)> {
        let mut steps = Vec::new();
        let continue_on_error = req.continue_on_error.unwrap_or(false);

        if req.draft.unwrap_or(true) {
            let result = match self
                .draft_chapter(
                    user_id,
                    novel_id,
                    chapter_index,
                    DraftChapterRequest {
                        extra_instructions: req.draft_extra_instructions.clone(),
                        target_words: req.target_words,
                        overwrite: req.overwrite,
                    },
                )
                .await
            {
                Ok(response) => BatchStepResult {
                    step: BatchChapterStep::Draft,
                    status: "succeeded".to_string(),
                    message: "章节草稿已生成".to_string(),
                    chapter_id: Some(response.chapter_id),
                    version: Some(response.version),
                    generation_log_id: response.generation_log_id,
                },
                Err(err) => failed_batch_step(BatchChapterStep::Draft, err),
            };
            let should_continue = self
                .should_continue_after_batch_step(job_id, &result, continue_on_error)
                .await?;
            steps.push(result);
            if !should_continue {
                return Ok((
                    BatchChapterResult {
                        chapter_index,
                        steps,
                    },
                    false,
                ));
            }
        }

        if req.qa.unwrap_or(false) {
            let result = match self
                .qa_chapter(
                    user_id,
                    novel_id,
                    chapter_index,
                    QaChapterRequest {
                        focus: req.qa_focus.clone(),
                        extra_instructions: req.qa_extra_instructions.clone(),
                    },
                )
                .await
            {
                Ok(response) => BatchStepResult {
                    step: BatchChapterStep::Qa,
                    status: "succeeded".to_string(),
                    message: format!(
                        "章节 QA 已完成，评分 {}，发现 {} 个问题",
                        response.overall_score,
                        response.issues.len()
                    ),
                    chapter_id: Some(response.chapter_id),
                    version: None,
                    generation_log_id: response.generation_log_id,
                },
                Err(err) => failed_batch_step(BatchChapterStep::Qa, err),
            };
            let should_continue = self
                .should_continue_after_batch_step(job_id, &result, continue_on_error)
                .await?;
            steps.push(result);
            if !should_continue {
                return Ok((
                    BatchChapterResult {
                        chapter_index,
                        steps,
                    },
                    false,
                ));
            }
        }

        if req.state_update.unwrap_or(true) {
            let result = self
                .run_batch_state_update(
                    user_id,
                    novel_id,
                    chapter_index,
                    BatchChapterStep::StateUpdate,
                    req.state_extra_instructions.clone(),
                )
                .await;
            let should_continue = self
                .should_continue_after_batch_step(job_id, &result, continue_on_error)
                .await?;
            steps.push(result);
            if !should_continue {
                return Ok((
                    BatchChapterResult {
                        chapter_index,
                        steps,
                    },
                    false,
                ));
            }
        }

        if req.revise.unwrap_or(false) {
            let result = match self
                .revise_chapter(
                    user_id,
                    novel_id,
                    chapter_index,
                    ReviseChapterRequest {
                        focus: req.revision_focus.clone(),
                        extra_instructions: req.revision_extra_instructions.clone(),
                        target_words: req.target_words,
                    },
                )
                .await
            {
                Ok(response) => BatchStepResult {
                    step: BatchChapterStep::Revise,
                    status: "succeeded".to_string(),
                    message: response
                        .change_note
                        .unwrap_or_else(|| "章节正文已修订".to_string()),
                    chapter_id: Some(response.chapter_id),
                    version: Some(response.version),
                    generation_log_id: response.generation_log_id,
                },
                Err(err) => failed_batch_step(BatchChapterStep::Revise, err),
            };
            let should_continue = self
                .should_continue_after_batch_step(job_id, &result, continue_on_error)
                .await?;
            steps.push(result);
            if !should_continue {
                return Ok((
                    BatchChapterResult {
                        chapter_index,
                        steps,
                    },
                    false,
                ));
            }
        }

        if req.state_update_after_revision.unwrap_or(false) {
            let result = self
                .run_batch_state_update(
                    user_id,
                    novel_id,
                    chapter_index,
                    BatchChapterStep::StateUpdateAfterRevision,
                    req.state_extra_instructions.clone(),
                )
                .await;
            let should_continue = self
                .should_continue_after_batch_step(job_id, &result, continue_on_error)
                .await?;
            steps.push(result);
            if !should_continue {
                return Ok((
                    BatchChapterResult {
                        chapter_index,
                        steps,
                    },
                    false,
                ));
            }
        }

        Ok((
            BatchChapterResult {
                chapter_index,
                steps,
            },
            true,
        ))
    }

    async fn run_revision_plan_chapter(
        &self,
        user_id: Uuid,
        novel_id: i32,
        chapter_index: i32,
        tasks: &[NovelRevisionTask],
        req: &ExecuteNovelRevisionPlanRequest,
        job_id: Option<i32>,
    ) -> AppResult<(BatchChapterResult, bool)> {
        let mut steps = Vec::new();
        let continue_on_error = req.continue_on_error.unwrap_or(false);

        let revision_result = match self
            .revise_chapter(
                user_id,
                novel_id,
                chapter_index,
                ReviseChapterRequest {
                    focus: Some(revision_plan_focus(tasks, req.revision_focus.as_ref())),
                    extra_instructions: Some(format_revision_plan_extra_instructions(
                        tasks,
                        req.revision_extra_instructions.as_deref(),
                    )),
                    target_words: req.target_words,
                },
            )
            .await
        {
            Ok(response) => BatchStepResult {
                step: BatchChapterStep::Revise,
                status: "succeeded".to_string(),
                message: format!("按修订计划完成 {} 个任务", tasks.len()),
                chapter_id: Some(response.chapter_id),
                version: Some(response.version),
                generation_log_id: response.generation_log_id,
            },
            Err(err) => failed_batch_step(BatchChapterStep::Revise, err),
        };
        let revision_succeeded = revision_result.status == "succeeded";
        let should_continue = self
            .should_continue_after_batch_step(job_id, &revision_result, continue_on_error)
            .await?;
        steps.push(revision_result);
        if !should_continue {
            return Ok((
                BatchChapterResult {
                    chapter_index,
                    steps,
                },
                false,
            ));
        }

        if revision_succeeded && req.state_update_after_revision.unwrap_or(false) {
            let state_result = self
                .run_batch_state_update(
                    user_id,
                    novel_id,
                    chapter_index,
                    BatchChapterStep::StateUpdateAfterRevision,
                    Some(format_revision_plan_state_extra_instructions(
                        tasks,
                        req.state_extra_instructions.as_deref(),
                    )),
                )
                .await;
            let should_continue = self
                .should_continue_after_batch_step(job_id, &state_result, continue_on_error)
                .await?;
            steps.push(state_result);
            if !should_continue {
                return Ok((
                    BatchChapterResult {
                        chapter_index,
                        steps,
                    },
                    false,
                ));
            }
        }

        Ok((
            BatchChapterResult {
                chapter_index,
                steps,
            },
            true,
        ))
    }

    async fn should_continue_after_batch_step(
        &self,
        job_id: Option<i32>,
        result: &BatchStepResult,
        continue_on_error: bool,
    ) -> AppResult<bool> {
        if !batch_step_allows_continuation(result, continue_on_error) {
            return Ok(false);
        }
        self.should_continue_job(job_id).await
    }

    async fn run_batch_state_update(
        &self,
        user_id: Uuid,
        novel_id: i32,
        chapter_index: i32,
        step: BatchChapterStep,
        extra_instructions: Option<String>,
    ) -> BatchStepResult {
        match self
            .update_chapter_state(
                user_id,
                novel_id,
                chapter_index,
                UpdateChapterStateRequest { extra_instructions },
            )
            .await
        {
            Ok(response) => {
                let updated_records = response
                    .updates
                    .iter()
                    .map(|stage| stage.records.len())
                    .sum::<usize>();
                BatchStepResult {
                    step,
                    status: "succeeded".to_string(),
                    message: format!("章节状态已回写，更新 {} 条记录", updated_records),
                    chapter_id: Some(response.chapter_id),
                    version: None,
                    generation_log_id: response.generation_log_id,
                }
            }
            Err(err) => failed_batch_step(step, err),
        }
    }

    async fn find_owned_novel(&self, user_id: Uuid, novel_id: i32) -> AppResult<Novel> {
        let novel = sqlx::query_as::<_, Novel>("SELECT * FROM novels WHERE id = $1")
            .bind(novel_id)
            .fetch_optional(&self.db)
            .await?
            .ok_or_else(|| AppError::not_found("小说不存在"))?;
        if novel.user_id != user_id {
            return Err(AppError::forbidden("无权操作该小说"));
        }
        Ok(novel)
    }

    async fn find_owned_agent_job(
        &self,
        user_id: Uuid,
        novel_id: i32,
        job_id: i32,
    ) -> AppResult<AgentJobRow> {
        sqlx::query_as::<_, AgentJobRow>(
            "SELECT * FROM agent_jobs WHERE id = $1 AND novel_id = $2 AND user_id = $3",
        )
        .bind(job_id)
        .bind(novel_id)
        .bind(user_id)
        .fetch_optional(&self.db)
        .await?
        .ok_or_else(|| AppError::not_found("任务不存在"))
    }

    async fn begin_writing_agent_job_insert(
        &self,
        user_id: Uuid,
        novel_id: i32,
    ) -> AppResult<Transaction<'_, Postgres>> {
        let mut tx = self.db.begin().await?;
        lock_agent_job_writer_slot(&mut tx, novel_id).await?;
        ensure_no_active_writing_agent_job(&mut tx, user_id, novel_id).await?;
        Ok(tx)
    }

    async fn mark_agent_job_running(&self, job_id: i32) -> AppResult<bool> {
        let result = sqlx::query(
            r#"UPDATE agent_jobs
               SET status = 'running', started_at = COALESCE(started_at, NOW()), error_message = NULL
               WHERE id = $1 AND status = 'queued'"#,
        )
        .bind(job_id)
        .execute(&self.db)
        .await?;
        Ok(result.rows_affected() > 0)
    }

    async fn should_continue_job(&self, job_id: Option<i32>) -> AppResult<bool> {
        let Some(job_id) = job_id else {
            return Ok(true);
        };
        Ok(!self.is_agent_job_cancel_requested(job_id).await?)
    }

    async fn is_agent_job_cancel_requested(&self, job_id: i32) -> AppResult<bool> {
        let status = sqlx::query_scalar::<_, String>("SELECT status FROM agent_jobs WHERE id = $1")
            .bind(job_id)
            .fetch_optional(&self.db)
            .await?;
        Ok(status
            .as_deref()
            .is_some_and(is_agent_job_cancel_requested_status))
    }

    async fn finish_agent_job_if_cancel_requested(
        &self,
        job_id: i32,
        result_payload: Option<Value>,
    ) -> AppResult<bool> {
        let updated = sqlx::query_as::<_, AgentJobRow>(
            r#"UPDATE agent_jobs
               SET status = 'cancelled',
                   result_payload = COALESCE($2, result_payload),
                   error_message = '任务已取消',
                   finished_at = COALESCE(finished_at, NOW())
               WHERE id = $1 AND status = 'cancel_requested'
               RETURNING *"#,
        )
        .bind(job_id)
        .bind(result_payload)
        .fetch_optional(&self.db)
        .await?;

        if let Some(job) = updated {
            self.insert_agent_job_event_payload(
                job_id,
                "cancelled",
                json!({
                    "type": "cancelled",
                    "status": job.status,
                    "message": "任务已取消",
                }),
            )
            .await?;
            return Ok(true);
        }

        let status = sqlx::query_scalar::<_, String>("SELECT status FROM agent_jobs WHERE id = $1")
            .bind(job_id)
            .fetch_optional(&self.db)
            .await?;
        Ok(status.as_deref() == Some("cancelled"))
    }

    async fn update_agent_job_progress(
        &self,
        job_id: i32,
        progress_completed: i32,
    ) -> AppResult<()> {
        sqlx::query(
            "UPDATE agent_jobs SET progress_completed = LEAST($2, progress_total) WHERE id = $1",
        )
        .bind(job_id)
        .bind(progress_completed)
        .execute(&self.db)
        .await?;
        Ok(())
    }

    async fn increment_agent_job_progress_total(&self, job_id: i32, delta: i32) -> AppResult<()> {
        if delta <= 0 {
            return Ok(());
        }

        sqlx::query("UPDATE agent_jobs SET progress_total = progress_total + $2 WHERE id = $1")
            .bind(job_id)
            .bind(delta)
            .execute(&self.db)
            .await?;
        Ok(())
    }

    async fn finish_agent_job(
        &self,
        job_id: i32,
        status: &str,
        result_payload: Option<Value>,
        error_message: Option<&str>,
    ) -> AppResult<()> {
        if self
            .finish_agent_job_if_cancel_requested(job_id, result_payload.clone())
            .await?
        {
            return Ok(());
        }

        let result = sqlx::query(
            r#"UPDATE agent_jobs
               SET status = $2,
                   result_payload = COALESCE($3, result_payload),
                   error_message = $4,
                   finished_at = NOW()
               WHERE id = $1 AND status NOT IN ('cancel_requested', 'cancelled')"#,
        )
        .bind(job_id)
        .bind(status)
        .bind(result_payload.clone())
        .bind(error_message)
        .execute(&self.db)
        .await?;

        if result.rows_affected() == 0 {
            self.finish_agent_job_if_cancel_requested(job_id, result_payload)
                .await?;
        }
        Ok(())
    }

    async fn insert_agent_job_event(
        &self,
        job_id: i32,
        event: &BatchChapterEvent,
    ) -> AppResult<()> {
        let payload = serde_json::to_value(event)
            .map_err(|err| AppError::internal(format!("任务事件序列化失败: {err}")))?;
        self.insert_agent_job_event_payload(job_id, batch_event_type(event), payload)
            .await
    }

    async fn insert_agent_job_event_payload(
        &self,
        job_id: i32,
        event_type: &str,
        payload: Value,
    ) -> AppResult<()> {
        sqlx::query(
            r#"INSERT INTO agent_job_events (job_id, event_type, payload)
               VALUES ($1, $2, $3)"#,
        )
        .bind(job_id)
        .bind(event_type)
        .bind(payload)
        .execute(&self.db)
        .await?;
        Ok(())
    }

    async fn generate_json<T: DeserializeOwned>(
        &self,
        novel_id: i32,
        chapter_id: Option<i32>,
        outline_id: Option<i32>,
        action: &str,
        prompt: String,
        temperature: f32,
        max_tokens: u32,
    ) -> AppResult<(T, Option<i32>)> {
        let messages = vec![
            ChatMessage::system(
                "你是一个严谨的长篇小说创作 agent。只返回可解析 JSON，不要 Markdown，不要解释。",
            ),
            ChatMessage::user(prompt.clone()),
        ];

        let content = match self
            .ai
            .chat(messages, None, Some(temperature), Some(max_tokens))
            .await
        {
            Ok(ChatResult::Content(content)) => content,
            Ok(ChatResult::ToolCalls(_)) => {
                let message = "AI 返回了工具调用，但该流程只接受 JSON 内容";
                let _ = self
                    .log_generation(
                        novel_id,
                        chapter_id,
                        outline_id,
                        action,
                        Some(&prompt),
                        None,
                        "failed",
                        Some(message),
                    )
                    .await;
                return Err(AppError::internal(message));
            }
            Err(err) => {
                let message = err.to_string();
                let _ = self
                    .log_generation(
                        novel_id,
                        chapter_id,
                        outline_id,
                        action,
                        Some(&prompt),
                        None,
                        "failed",
                        Some(&message),
                    )
                    .await;
                return Err(err);
            }
        };

        match parse_json_response::<T>(&content) {
            Ok(value) => {
                let log_id = self
                    .log_generation(
                        novel_id,
                        chapter_id,
                        outline_id,
                        action,
                        Some(&prompt),
                        Some(&content),
                        "succeeded",
                        None,
                    )
                    .await
                    .map(|log| log.id)
                    .ok();
                Ok((value, log_id))
            }
            Err(err) => {
                let message = err.to_string();
                let _ = self
                    .log_generation(
                        novel_id,
                        chapter_id,
                        outline_id,
                        action,
                        Some(&prompt),
                        Some(&content),
                        "failed",
                        Some(&message),
                    )
                    .await;
                Err(AppError::internal(format!("AI JSON 解析失败: {message}")))
            }
        }
    }

    async fn log_generation(
        &self,
        novel_id: i32,
        chapter_id: Option<i32>,
        outline_id: Option<i32>,
        action: &str,
        input_prompt: Option<&str>,
        output_text: Option<&str>,
        status: &str,
        error_message: Option<&str>,
    ) -> AppResult<GenerationLogRow> {
        sqlx::query_as::<_, GenerationLogRow>(
            r#"INSERT INTO generation_logs
               (novel_id, chapter_id, outline_id, action, input_prompt, output_text, model_name, status, error_message)
               VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)
               RETURNING id"#,
        )
        .bind(novel_id)
        .bind(chapter_id)
        .bind(outline_id)
        .bind(action)
        .bind(input_prompt)
        .bind(output_text)
        .bind(&self.model_name)
        .bind(status)
        .bind(error_message)
        .fetch_one(&self.db)
        .await
        .map_err(Into::into)
    }

    async fn load_context(
        &self,
        novel_id: i32,
        chapter_index: Option<i32>,
    ) -> AppResult<StoryContext> {
        let novel = sqlx::query_as::<_, Novel>("SELECT * FROM novels WHERE id = $1")
            .bind(novel_id)
            .fetch_one(&self.db)
            .await?;
        let writing_config =
            sqlx::query_as::<_, WritingConfig>("SELECT * FROM writing_configs WHERE novel_id = $1")
                .bind(novel_id)
                .fetch_optional(&self.db)
                .await?;
        let blueprint = sqlx::query_scalar::<_, String>(
            r#"SELECT COALESCE(final_blueprint, initial_spark, '')
               FROM blueprints
               WHERE novel_id = $1
               ORDER BY CASE WHEN status = 'completed' THEN 0 ELSE 1 END, updated_at DESC
               LIMIT 1"#,
        )
        .bind(novel_id)
        .fetch_optional(&self.db)
        .await?;

        let world_settings = self.load_named_lines(
            "SELECT CONCAT(COALESCE(category, '通用'), ' / ', name, ': ', COALESCE(content, '')) FROM world_settings WHERE novel_id = $1 ORDER BY category, name LIMIT 40",
            novel_id,
        ).await?;
        let forces = self.load_named_lines(
            "SELECT CONCAT(name, ': ', COALESCE(description, ''), ' ', COALESCE(ideology, ''), ' ', COALESCE(position, '')) FROM forces WHERE novel_id = $1 ORDER BY id LIMIT 30",
            novel_id,
        ).await?;
        let characters = self.load_named_lines(
            "SELECT CONCAT(name, ': ', COALESCE(identity, ''), ' ', COALESCE(goal, ''), ' ', COALESCE(personality, '')) FROM characters WHERE novel_id = $1 ORDER BY is_protagonist DESC, is_important DESC, id LIMIT 50",
            novel_id,
        ).await?;
        let locations = self.load_named_lines(
            "SELECT CONCAT(name, ': ', COALESCE(description, '')) FROM locations WHERE novel_id = $1 ORDER BY name LIMIT 40",
            novel_id,
        ).await?;
        let items = self.load_named_lines(
            "SELECT CONCAT(name, ': ', COALESCE(description, ''), ' ', COALESCE(ability, '')) FROM items WHERE novel_id = $1 ORDER BY is_plot_item DESC, name LIMIT 40",
            novel_id,
        ).await?;
        let outlines = self.load_named_lines(
            "SELECT CONCAT('第', chapter_index, '章 ', COALESCE(title, ''), ': ', COALESCE(summary, '')) FROM outlines WHERE novel_id = $1 ORDER BY chapter_index LIMIT 220",
            novel_id,
        ).await?;
        let plot_points = self.load_named_lines(
            "SELECT CONCAT(COALESCE(type, '剧情点'), ' / ', title, ': ', COALESCE(content, '')) FROM plot_points WHERE novel_id = $1 ORDER BY created_at DESC LIMIT 80",
            novel_id,
        ).await?;
        let foreshadowings = self.load_named_lines(
            "SELECT CONCAT(title, ': ', content, ' -> ', COALESCE(expected_payoff, '')) FROM foreshadowings WHERE novel_id = $1 ORDER BY created_at DESC LIMIT 80",
            novel_id,
        ).await?;
        let previous_chapter = if let Some(index) = chapter_index {
            self.load_previous_chapter_summary(novel_id, index).await?
        } else {
            None
        };
        let current_outline = if let Some(index) = chapter_index {
            self.find_outline_by_index(novel_id, index).await?
        } else {
            None
        };

        Ok(StoryContext {
            novel,
            target_words_per_chapter: writing_config
                .as_ref()
                .map(|config| config.target_words_per_chapter)
                .unwrap_or(3000),
            writing_config,
            blueprint,
            world_settings,
            forces,
            characters,
            locations,
            items,
            outlines,
            plot_points,
            foreshadowings,
            previous_chapter,
            current_outline_id: current_outline.as_ref().map(|outline| outline.id),
            current_outline,
        })
    }

    async fn load_named_lines(&self, query: &str, novel_id: i32) -> AppResult<Vec<String>> {
        sqlx::query_scalar::<_, String>(query)
            .bind(novel_id)
            .fetch_all(&self.db)
            .await
            .map_err(Into::into)
    }

    async fn load_previous_chapter_summary(
        &self,
        novel_id: i32,
        chapter_index: i32,
    ) -> AppResult<Option<String>> {
        sqlx::query_scalar::<_, String>(
            r#"SELECT CONCAT('第', chapter_index, '章 ', COALESCE(title, ''), ': ', COALESCE(summary, LEFT(COALESCE(main_text, ''), 800)))
               FROM chapters
               WHERE novel_id = $1 AND chapter_index < $2
               ORDER BY chapter_index DESC
               LIMIT 1"#,
        )
        .bind(novel_id)
        .bind(chapter_index)
        .fetch_optional(&self.db)
        .await
        .map_err(Into::into)
    }

    async fn load_novel_qa_chapters(
        &self,
        novel_id: i32,
        start_chapter_index: Option<i32>,
        end_chapter_index: Option<i32>,
        max_chapters: i32,
    ) -> AppResult<Vec<Chapter>> {
        sqlx::query_as::<_, Chapter>(
            r#"SELECT * FROM chapters
               WHERE novel_id = $1
                 AND main_text IS NOT NULL
                 AND BTRIM(main_text) <> ''
                 AND ($2::INTEGER IS NULL OR chapter_index >= $2)
                 AND ($3::INTEGER IS NULL OR chapter_index <= $3)
               ORDER BY chapter_index
               LIMIT $4"#,
        )
        .bind(novel_id)
        .bind(start_chapter_index)
        .bind(end_chapter_index)
        .bind(max_chapters as i64)
        .fetch_all(&self.db)
        .await
        .map_err(Into::into)
    }

    async fn persist_novel(
        &self,
        novel_id: i32,
        package: &CreationPackage,
        chapter_count: i32,
    ) -> AppResult<AgentStageResult> {
        let spec = package.novel.as_ref();
        let updated = sqlx::query_as::<_, Novel>(
            r#"UPDATE novels SET
                name = COALESCE($2, name),
                description = COALESCE($3, description),
                genre = COALESCE($4, genre),
                topic = COALESCE($5, topic),
                worldview = COALESCE($6, worldview),
                outline = COALESCE($7, outline),
                total_chapters = COALESCE($8, total_chapters),
                status = COALESCE($9, status)
               WHERE id = $1
               RETURNING *"#,
        )
        .bind(novel_id)
        .bind(spec.and_then(|value| clean_opt(value.name.as_deref())))
        .bind(spec.and_then(|value| clean_opt(value.description.as_deref())))
        .bind(spec.and_then(|value| clean_opt(value.genre.as_deref())))
        .bind(spec.and_then(|value| clean_opt(value.topic.as_deref())))
        .bind(spec.and_then(|value| clean_opt(value.worldview.as_deref())))
        .bind(spec.and_then(|value| clean_opt(value.outline.as_deref())))
        .bind(
            spec.and_then(|value| value.total_chapters)
                .or(Some(chapter_count)),
        )
        .bind(Some("ongoing"))
        .fetch_one(&self.db)
        .await?;

        Ok(stage_result(
            CreationStage::Novel,
            "updated",
            "作品定位已回填",
            vec![record("novel", updated.id, Some(updated.name), "updated")],
        ))
    }

    async fn persist_world_settings(
        &self,
        novel_id: i32,
        settings: &[WorldSettingSpec],
    ) -> AppResult<AgentStageResult> {
        let mut records = Vec::new();
        for spec in settings {
            let Some(name) = clean_opt(spec.name.as_deref()) else {
                continue;
            };
            let category = clean_opt(spec.category.as_deref()).unwrap_or("通用");
            let (setting, action) = self
                .upsert_world_setting(novel_id, category, name, spec.content.as_deref())
                .await?;
            records.push(record(
                "world_setting",
                setting.id,
                Some(setting.name),
                action,
            ));
        }
        Ok(stage_result(
            CreationStage::World,
            "succeeded",
            format!("写入 {} 个世界设定", records.len()),
            records,
        ))
    }

    async fn persist_cast(
        &self,
        novel_id: i32,
        package: &CreationPackage,
    ) -> AppResult<AgentStageResult> {
        let mut records = Vec::new();

        for spec in &package.forces {
            let Some(name) = clean_opt(spec.name.as_deref()) else {
                continue;
            };
            let (force, action) = self
                .upsert_force(
                    novel_id,
                    name,
                    spec.description.as_deref(),
                    spec.ideology.as_deref(),
                    spec.attitude.as_deref(),
                    spec.position.as_deref(),
                    None,
                )
                .await?;
            records.push(record("force", force.id, Some(force.name), action));
        }

        let mut force_ids = self.load_name_id_map("forces", novel_id).await?;
        for spec in &package.characters {
            let Some(name) = clean_opt(spec.name.as_deref()) else {
                continue;
            };
            let force_id = spec
                .force_name
                .as_deref()
                .and_then(clean_str)
                .and_then(|name| force_ids.get(name).copied());
            let (character, action) = self
                .upsert_character(novel_id, spec, name, force_id)
                .await?;
            records.push(record(
                "character",
                character.id,
                Some(character.name.clone()),
                action,
            ));
            if character.is_protagonist {
                self.set_novel_protagonist(novel_id, character.id).await?;
            }
        }

        let character_ids = self.load_name_id_map("characters", novel_id).await?;
        force_ids = self.load_name_id_map("forces", novel_id).await?;

        for spec in &package.forces {
            let Some(force_name) = clean_opt(spec.name.as_deref()) else {
                continue;
            };
            let Some(leader_name) = spec.leader_name.as_deref().and_then(clean_str) else {
                continue;
            };
            let Some(force_id) = force_ids.get(force_name).copied() else {
                continue;
            };
            let Some(leader_id) = character_ids.get(leader_name).copied() else {
                continue;
            };
            self.update_force_leader(force_id, leader_id).await?;
        }

        for spec in &package.relationships {
            let Some(from_name) = clean_opt(spec.character_name.as_deref()) else {
                continue;
            };
            let Some(to_name) = clean_opt(spec.related_character_name.as_deref()) else {
                continue;
            };
            let (Some(character_id), Some(related_id)) = (
                character_ids.get(from_name).copied(),
                character_ids.get(to_name).copied(),
            ) else {
                continue;
            };
            let (relationship, action) = self
                .upsert_relationship(
                    novel_id,
                    character_id,
                    related_id,
                    spec.relation_type.as_deref(),
                    spec.description.as_deref(),
                    spec.intimacy.unwrap_or(0),
                )
                .await?;
            records.push(record(
                "character_relationship",
                relationship.id,
                spec.relation_type.clone(),
                action,
            ));
        }

        Ok(stage_result(
            CreationStage::Cast,
            "succeeded",
            format!("写入 {} 条人物/势力数据", records.len()),
            records,
        ))
    }

    async fn persist_locations(
        &self,
        novel_id: i32,
        locations: &[LocationSpec],
    ) -> AppResult<AgentStageResult> {
        let mut records = Vec::new();
        let force_ids = self.load_name_id_map("forces", novel_id).await?;

        for spec in locations {
            let Some(name) = clean_opt(spec.name.as_deref()) else {
                continue;
            };
            let faction_id = spec
                .faction_name
                .as_deref()
                .and_then(clean_str)
                .and_then(|name| force_ids.get(name).copied());
            let (location, action) = self
                .upsert_location(
                    novel_id,
                    name,
                    None,
                    spec.description.as_deref(),
                    faction_id,
                )
                .await?;
            records.push(record("location", location.id, Some(location.name), action));
        }

        let location_ids = self.load_name_id_map("locations", novel_id).await?;
        for spec in locations {
            let Some(name) = clean_opt(spec.name.as_deref()) else {
                continue;
            };
            let Some(parent_name) = spec.parent_name.as_deref().and_then(clean_str) else {
                continue;
            };
            let (Some(location_id), Some(parent_id)) = (
                location_ids.get(name).copied(),
                location_ids.get(parent_name).copied(),
            ) else {
                continue;
            };
            self.update_location_parent(location_id, parent_id).await?;
        }

        Ok(stage_result(
            CreationStage::Locations,
            "succeeded",
            format!("写入 {} 个地点", records.len()),
            records,
        ))
    }

    async fn persist_items(
        &self,
        novel_id: i32,
        items: &[ItemSpec],
    ) -> AppResult<AgentStageResult> {
        let mut records = Vec::new();
        let character_ids = self.load_name_id_map("characters", novel_id).await?;
        let force_ids = self.load_name_id_map("forces", novel_id).await?;
        let location_ids = self.load_name_id_map("locations", novel_id).await?;

        for spec in items {
            let Some(name) = clean_opt(spec.name.as_deref()) else {
                continue;
            };
            let owner_character_id = spec
                .owner_character_name
                .as_deref()
                .and_then(clean_str)
                .and_then(|name| character_ids.get(name).copied());
            let owner_force_id = spec
                .owner_force_name
                .as_deref()
                .and_then(clean_str)
                .and_then(|name| force_ids.get(name).copied());
            let location_id = spec
                .location_name
                .as_deref()
                .and_then(clean_str)
                .and_then(|name| location_ids.get(name).copied());
            let (item, action) = self
                .upsert_item(
                    novel_id,
                    spec,
                    name,
                    owner_character_id,
                    owner_force_id,
                    location_id,
                    None,
                )
                .await?;
            records.push(record("item", item.id, Some(item.name), action));
        }

        Ok(stage_result(
            CreationStage::Items,
            "succeeded",
            format!("写入 {} 个物品", records.len()),
            records,
        ))
    }

    async fn persist_outlines(
        &self,
        novel_id: i32,
        outlines: &[OutlineSpec],
    ) -> AppResult<AgentStageResult> {
        let mut records = Vec::new();
        for spec in outlines {
            if spec.chapter_index < 1 {
                continue;
            }
            let (outline, action) = self.upsert_outline(novel_id, spec).await?;
            records.push(record("outline", outline.id, outline.title.clone(), action));
        }
        Ok(stage_result(
            CreationStage::Outline,
            "succeeded",
            format!("写入 {} 条章节纲", records.len()),
            records,
        ))
    }

    async fn persist_plot_points(
        &self,
        novel_id: i32,
        plot_points: &[PlotPointSpec],
    ) -> AppResult<AgentStageResult> {
        let mut records = Vec::new();
        let outline_ids = self.load_outline_id_map(novel_id).await?;
        let character_ids = self.load_name_id_map("characters", novel_id).await?;
        for spec in plot_points {
            let Some(title) = clean_opt(spec.title.as_deref()) else {
                continue;
            };
            let outline_id = spec
                .chapter_index
                .and_then(|index| outline_ids.get(&index).copied());
            let related_character_id = spec
                .related_character_name
                .as_deref()
                .and_then(clean_str)
                .and_then(|name| character_ids.get(name).copied());
            let (plot_point, action) = self
                .upsert_plot_point(
                    novel_id,
                    spec,
                    title,
                    None,
                    outline_id,
                    related_character_id,
                )
                .await?;
            records.push(record(
                "plot_point",
                plot_point.id,
                Some(plot_point.title),
                action,
            ));
        }
        Ok(stage_result(
            CreationStage::PlotPoints,
            "succeeded",
            format!("写入 {} 个剧情点", records.len()),
            records,
        ))
    }

    async fn persist_foreshadowings(
        &self,
        novel_id: i32,
        foreshadowings: &[ForeshadowingSpec],
    ) -> AppResult<AgentStageResult> {
        let mut records = Vec::new();
        let outline_ids = self.load_outline_id_map(novel_id).await?;
        let character_ids = self.load_name_id_map("characters", novel_id).await?;
        let item_ids = self.load_name_id_map("items", novel_id).await?;
        for spec in foreshadowings {
            let Some(title) = clean_opt(spec.title.as_deref()) else {
                continue;
            };
            let Some(content) = clean_opt(spec.content.as_deref()) else {
                continue;
            };
            let source_outline_id = spec
                .source_chapter_index
                .and_then(|index| outline_ids.get(&index).copied());
            let payoff_outline_id = spec
                .payoff_chapter_index
                .and_then(|index| outline_ids.get(&index).copied());
            let related_character_id = spec
                .related_character_name
                .as_deref()
                .and_then(clean_str)
                .and_then(|name| character_ids.get(name).copied());
            let related_item_id = spec
                .related_item_name
                .as_deref()
                .and_then(clean_str)
                .and_then(|name| item_ids.get(name).copied());
            let (foreshadowing, action) = self
                .upsert_foreshadowing(
                    novel_id,
                    spec,
                    title,
                    content,
                    source_outline_id,
                    None,
                    payoff_outline_id,
                    None,
                    related_character_id,
                    related_item_id,
                )
                .await?;
            records.push(record(
                "foreshadowing",
                foreshadowing.id,
                Some(foreshadowing.title),
                action,
            ));
        }
        Ok(stage_result(
            CreationStage::Foreshadowings,
            "succeeded",
            format!("写入 {} 条伏笔", records.len()),
            records,
        ))
    }

    async fn persist_chapter_summary(
        &self,
        chapter: &Chapter,
        summary: Option<&str>,
    ) -> AppResult<AgentStageResult> {
        let Some(summary) = summary.and_then(clean_str) else {
            return Ok(stage_result(
                CreationStage::ChapterState,
                "skipped",
                "AI 未返回新的章节摘要",
                Vec::new(),
            ));
        };
        let updated = sqlx::query_as::<_, Chapter>(
            "UPDATE chapters SET summary = $2 WHERE id = $1 RETURNING *",
        )
        .bind(chapter.id)
        .bind(summary)
        .fetch_one(&self.db)
        .await?;
        Ok(stage_result(
            CreationStage::ChapterState,
            "succeeded",
            "章节摘要已更新",
            vec![record(
                "chapter",
                updated.id,
                updated.title,
                "summary_updated",
            )],
        ))
    }

    async fn persist_character_updates(
        &self,
        novel_id: i32,
        characters: &[CharacterSpec],
    ) -> AppResult<AgentStageResult> {
        let mut records = Vec::new();
        let force_ids = self.load_name_id_map("forces", novel_id).await?;
        for spec in characters {
            let Some(name) = clean_opt(spec.name.as_deref()) else {
                continue;
            };
            let force_id = spec
                .force_name
                .as_deref()
                .and_then(clean_str)
                .and_then(|name| force_ids.get(name).copied());
            let (character, action) = self
                .upsert_character(novel_id, spec, name, force_id)
                .await?;
            records.push(record(
                "character",
                character.id,
                Some(character.name),
                action,
            ));
        }
        Ok(stage_result(
            CreationStage::ChapterState,
            "succeeded",
            format!("回写 {} 个角色状态", records.len()),
            records,
        ))
    }

    async fn persist_relationship_updates(
        &self,
        novel_id: i32,
        relationships: &[RelationshipSpec],
    ) -> AppResult<AgentStageResult> {
        let mut records = Vec::new();
        let character_ids = self.load_name_id_map("characters", novel_id).await?;
        for spec in relationships {
            let Some(from_name) = clean_opt(spec.character_name.as_deref()) else {
                continue;
            };
            let Some(to_name) = clean_opt(spec.related_character_name.as_deref()) else {
                continue;
            };
            let (Some(character_id), Some(related_id)) = (
                character_ids.get(from_name).copied(),
                character_ids.get(to_name).copied(),
            ) else {
                continue;
            };
            let (relationship, action) = self
                .upsert_relationship(
                    novel_id,
                    character_id,
                    related_id,
                    spec.relation_type.as_deref(),
                    spec.description.as_deref(),
                    spec.intimacy.unwrap_or(0),
                )
                .await?;
            records.push(record(
                "character_relationship",
                relationship.id,
                spec.relation_type.clone(),
                action,
            ));
        }
        Ok(stage_result(
            CreationStage::ChapterState,
            "succeeded",
            format!("回写 {} 条人物关系", records.len()),
            records,
        ))
    }

    async fn persist_item_updates(
        &self,
        novel_id: i32,
        chapter_id: i32,
        items: &[ItemSpec],
    ) -> AppResult<AgentStageResult> {
        let mut records = Vec::new();
        let character_ids = self.load_name_id_map("characters", novel_id).await?;
        let force_ids = self.load_name_id_map("forces", novel_id).await?;
        let location_ids = self.load_name_id_map("locations", novel_id).await?;
        for spec in items {
            let Some(name) = clean_opt(spec.name.as_deref()) else {
                continue;
            };
            let owner_character_id = spec
                .owner_character_name
                .as_deref()
                .and_then(clean_str)
                .and_then(|name| character_ids.get(name).copied());
            let owner_force_id = spec
                .owner_force_name
                .as_deref()
                .and_then(clean_str)
                .and_then(|name| force_ids.get(name).copied());
            let location_id = spec
                .location_name
                .as_deref()
                .and_then(clean_str)
                .and_then(|name| location_ids.get(name).copied());
            let (item, action) = self
                .upsert_item(
                    novel_id,
                    spec,
                    name,
                    owner_character_id,
                    owner_force_id,
                    location_id,
                    Some(chapter_id),
                )
                .await?;
            records.push(record("item", item.id, Some(item.name), action));
        }
        Ok(stage_result(
            CreationStage::ChapterState,
            "succeeded",
            format!("回写 {} 个物品状态", records.len()),
            records,
        ))
    }

    async fn persist_plot_point_updates(
        &self,
        novel_id: i32,
        current_chapter_id: i32,
        current_outline_id: Option<i32>,
        plot_points: &[PlotPointSpec],
    ) -> AppResult<AgentStageResult> {
        let mut records = Vec::new();
        let outline_ids = self.load_outline_id_map(novel_id).await?;
        let chapter_ids = self.load_chapter_id_map(novel_id).await?;
        let character_ids = self.load_name_id_map("characters", novel_id).await?;
        for spec in plot_points {
            let Some(title) = clean_opt(spec.title.as_deref()) else {
                continue;
            };
            let outline_id = spec
                .chapter_index
                .and_then(|index| outline_ids.get(&index).copied())
                .or(current_outline_id);
            let chapter_id = spec
                .chapter_index
                .and_then(|index| chapter_ids.get(&index).copied())
                .or(Some(current_chapter_id));
            let related_character_id = spec
                .related_character_name
                .as_deref()
                .and_then(clean_str)
                .and_then(|name| character_ids.get(name).copied());
            let (plot_point, action) = self
                .upsert_plot_point(
                    novel_id,
                    spec,
                    title,
                    chapter_id,
                    outline_id,
                    related_character_id,
                )
                .await?;
            records.push(record(
                "plot_point",
                plot_point.id,
                Some(plot_point.title),
                action,
            ));
        }
        Ok(stage_result(
            CreationStage::ChapterState,
            "succeeded",
            format!("回写 {} 个剧情点状态", records.len()),
            records,
        ))
    }

    async fn persist_foreshadowing_updates(
        &self,
        novel_id: i32,
        current_chapter_id: i32,
        current_outline_id: Option<i32>,
        foreshadowings: &[ForeshadowingSpec],
    ) -> AppResult<AgentStageResult> {
        let mut records = Vec::new();
        let outline_ids = self.load_outline_id_map(novel_id).await?;
        let chapter_ids = self.load_chapter_id_map(novel_id).await?;
        let character_ids = self.load_name_id_map("characters", novel_id).await?;
        let item_ids = self.load_name_id_map("items", novel_id).await?;
        for spec in foreshadowings {
            let Some(title) = clean_opt(spec.title.as_deref()) else {
                continue;
            };
            let Some(content) = clean_opt(spec.content.as_deref()) else {
                continue;
            };
            let source_outline_id = spec
                .source_chapter_index
                .and_then(|index| outline_ids.get(&index).copied())
                .or(current_outline_id);
            let source_chapter_id = spec
                .source_chapter_index
                .and_then(|index| chapter_ids.get(&index).copied())
                .or(Some(current_chapter_id));
            let payoff_outline_id = spec
                .payoff_chapter_index
                .and_then(|index| outline_ids.get(&index).copied());
            let payoff_chapter_id = spec
                .payoff_chapter_index
                .and_then(|index| chapter_ids.get(&index).copied())
                .or_else(|| {
                    spec.actual_payoff_text
                        .as_deref()
                        .and_then(clean_str)
                        .map(|_| current_chapter_id)
                });
            let related_character_id = spec
                .related_character_name
                .as_deref()
                .and_then(clean_str)
                .and_then(|name| character_ids.get(name).copied());
            let related_item_id = spec
                .related_item_name
                .as_deref()
                .and_then(clean_str)
                .and_then(|name| item_ids.get(name).copied());
            let (foreshadowing, action) = self
                .upsert_foreshadowing(
                    novel_id,
                    spec,
                    title,
                    content,
                    source_outline_id,
                    source_chapter_id,
                    payoff_outline_id,
                    payoff_chapter_id,
                    related_character_id,
                    related_item_id,
                )
                .await?;
            records.push(record(
                "foreshadowing",
                foreshadowing.id,
                Some(foreshadowing.title),
                action,
            ));
        }
        Ok(stage_result(
            CreationStage::ChapterState,
            "succeeded",
            format!("回写 {} 条伏笔状态", records.len()),
            records,
        ))
    }

    async fn upsert_world_setting(
        &self,
        novel_id: i32,
        category: &str,
        name: &str,
        content: Option<&str>,
    ) -> AppResult<(WorldSetting, &'static str)> {
        let content = clean_opt(content);
        if let Some(existing) = sqlx::query_as::<_, WorldSetting>(
            "SELECT * FROM world_settings WHERE novel_id = $1 AND category = $2 AND name = $3",
        )
        .bind(novel_id)
        .bind(category)
        .bind(name)
        .fetch_optional(&self.db)
        .await?
        {
            let updated = sqlx::query_as::<_, WorldSetting>(
                "UPDATE world_settings SET content = COALESCE($2, content) WHERE id = $1 RETURNING *",
            )
            .bind(existing.id)
            .bind(content)
            .fetch_one(&self.db)
            .await?;
            Ok((updated, "updated"))
        } else {
            let created = sqlx::query_as::<_, WorldSetting>(
                "INSERT INTO world_settings (novel_id, category, name, content) VALUES ($1, $2, $3, $4) RETURNING *",
            )
            .bind(novel_id)
            .bind(category)
            .bind(name)
            .bind(content)
            .fetch_one(&self.db)
            .await?;
            Ok((created, "created"))
        }
    }

    async fn upsert_force(
        &self,
        novel_id: i32,
        name: &str,
        description: Option<&str>,
        ideology: Option<&str>,
        attitude: Option<&str>,
        position: Option<&str>,
        leader_character_id: Option<i32>,
    ) -> AppResult<(Force, &'static str)> {
        let description = clean_opt(description);
        let ideology = clean_opt(ideology);
        let attitude = clean_opt(attitude);
        let position = clean_opt(position);
        if let Some(existing) = self.find_force_by_name(novel_id, name).await? {
            let updated = sqlx::query_as::<_, Force>(
                r#"UPDATE forces SET
                    description = COALESCE($2, description),
                    ideology = COALESCE($3, ideology),
                    attitude = COALESCE($4, attitude),
                    position = COALESCE($5, position),
                    leader_character_id = COALESCE($6, leader_character_id)
                   WHERE id = $1 RETURNING *"#,
            )
            .bind(existing.id)
            .bind(description)
            .bind(ideology)
            .bind(attitude)
            .bind(position)
            .bind(leader_character_id)
            .fetch_one(&self.db)
            .await?;
            Ok((updated, "updated"))
        } else {
            let created = sqlx::query_as::<_, Force>(
                r#"INSERT INTO forces (novel_id, name, description, ideology, attitude, position, leader_character_id)
                   VALUES ($1, $2, $3, $4, $5, $6, $7) RETURNING *"#,
            )
            .bind(novel_id)
            .bind(name)
            .bind(description)
            .bind(ideology)
            .bind(attitude)
            .bind(position)
            .bind(leader_character_id)
            .fetch_one(&self.db)
            .await?;
            Ok((created, "created"))
        }
    }

    async fn upsert_character(
        &self,
        novel_id: i32,
        spec: &CharacterSpec,
        name: &str,
        force_id: Option<i32>,
    ) -> AppResult<(Character, &'static str)> {
        if let Some(existing) = self.find_character_by_name(novel_id, name).await? {
            let updated = sqlx::query_as::<_, Character>(
                r#"UPDATE characters SET
                    gender = COALESCE($2, gender),
                    age = COALESCE($3, age),
                    identity = COALESCE($4, identity),
                    nickname = COALESCE($5, nickname),
                    personality = COALESCE($6, personality),
                    appearance = COALESCE($7, appearance),
                    background = COALESCE($8, background),
                    goal = COALESCE($9, goal),
                    secret = COALESCE($10, secret),
                    ability = COALESCE($11, ability),
                    level = COALESCE($12, level),
                    force_id = COALESCE($13, force_id),
                    attitude_to_protagonist = COALESCE($14, attitude_to_protagonist),
                    position = COALESCE($15, position),
                    is_protagonist = COALESCE($16, is_protagonist),
                    is_important = COALESCE($17, is_important)
                   WHERE id = $1 RETURNING *"#,
            )
            .bind(existing.id)
            .bind(clean_opt(spec.gender.as_deref()))
            .bind(spec.age)
            .bind(clean_opt(spec.identity.as_deref()))
            .bind(clean_opt(spec.nickname.as_deref()))
            .bind(clean_opt(spec.personality.as_deref()))
            .bind(clean_opt(spec.appearance.as_deref()))
            .bind(clean_opt(spec.background.as_deref()))
            .bind(clean_opt(spec.goal.as_deref()))
            .bind(clean_opt(spec.secret.as_deref()))
            .bind(clean_opt(spec.ability.as_deref()))
            .bind(clean_opt(spec.level.as_deref()))
            .bind(force_id)
            .bind(clean_opt(spec.attitude_to_protagonist.as_deref()))
            .bind(clean_opt(spec.position.as_deref()))
            .bind(spec.is_protagonist)
            .bind(spec.is_important)
            .fetch_one(&self.db)
            .await?;
            Ok((updated, "updated"))
        } else {
            let created = sqlx::query_as::<_, Character>(
                r#"INSERT INTO characters
                   (novel_id, name, gender, age, identity, nickname, personality, appearance, background,
                    goal, secret, ability, level, force_id, attitude_to_protagonist, position,
                    is_protagonist, is_important)
                   VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15, $16,
                           COALESCE($17, FALSE), COALESCE($18, FALSE))
                   RETURNING *"#,
            )
            .bind(novel_id)
            .bind(name)
            .bind(clean_opt(spec.gender.as_deref()))
            .bind(spec.age)
            .bind(clean_opt(spec.identity.as_deref()))
            .bind(clean_opt(spec.nickname.as_deref()))
            .bind(clean_opt(spec.personality.as_deref()))
            .bind(clean_opt(spec.appearance.as_deref()))
            .bind(clean_opt(spec.background.as_deref()))
            .bind(clean_opt(spec.goal.as_deref()))
            .bind(clean_opt(spec.secret.as_deref()))
            .bind(clean_opt(spec.ability.as_deref()))
            .bind(clean_opt(spec.level.as_deref()))
            .bind(force_id)
            .bind(clean_opt(spec.attitude_to_protagonist.as_deref()))
            .bind(clean_opt(spec.position.as_deref()))
            .bind(spec.is_protagonist)
            .bind(spec.is_important)
            .fetch_one(&self.db)
            .await?;
            Ok((created, "created"))
        }
    }

    async fn upsert_relationship(
        &self,
        novel_id: i32,
        character_id: i32,
        related_character_id: i32,
        relation_type: Option<&str>,
        description: Option<&str>,
        intimacy: i32,
    ) -> AppResult<(CharacterRelationship, &'static str)> {
        let relation_type = clean_opt(relation_type);
        let description = clean_opt(description);
        if let Some(existing) = sqlx::query_as::<_, CharacterRelationship>(
            r#"SELECT * FROM character_relationships
               WHERE novel_id = $1 AND character_id = $2 AND related_character_id = $3
                 AND COALESCE(relation_type, '') = COALESCE($4, '')
               LIMIT 1"#,
        )
        .bind(novel_id)
        .bind(character_id)
        .bind(related_character_id)
        .bind(relation_type)
        .fetch_optional(&self.db)
        .await?
        {
            let updated = sqlx::query_as::<_, CharacterRelationship>(
                r#"UPDATE character_relationships SET
                    description = COALESCE($2, description),
                    intimacy = COALESCE($3, intimacy)
                   WHERE id = $1 RETURNING *"#,
            )
            .bind(existing.id)
            .bind(description)
            .bind(intimacy)
            .fetch_one(&self.db)
            .await?;
            Ok((updated, "updated"))
        } else {
            let created = sqlx::query_as::<_, CharacterRelationship>(
                r#"INSERT INTO character_relationships
                   (novel_id, character_id, related_character_id, relation_type, description, intimacy)
                   VALUES ($1, $2, $3, $4, $5, $6) RETURNING *"#,
            )
            .bind(novel_id)
            .bind(character_id)
            .bind(related_character_id)
            .bind(relation_type)
            .bind(description)
            .bind(intimacy)
            .fetch_one(&self.db)
            .await?;
            Ok((created, "created"))
        }
    }

    async fn upsert_location(
        &self,
        novel_id: i32,
        name: &str,
        parent_location_id: Option<i32>,
        description: Option<&str>,
        faction_id: Option<i32>,
    ) -> AppResult<(Location, &'static str)> {
        let description = clean_opt(description);
        if let Some(existing) = self.find_location_by_name(novel_id, name).await? {
            let updated = sqlx::query_as::<_, Location>(
                r#"UPDATE locations SET
                    parent_location_id = COALESCE($2, parent_location_id),
                    description = COALESCE($3, description),
                    faction_id = COALESCE($4, faction_id)
                   WHERE id = $1 RETURNING *"#,
            )
            .bind(existing.id)
            .bind(parent_location_id)
            .bind(description)
            .bind(faction_id)
            .fetch_one(&self.db)
            .await?;
            Ok((updated, "updated"))
        } else {
            let created = sqlx::query_as::<_, Location>(
                r#"INSERT INTO locations (novel_id, name, parent_location_id, description, faction_id)
                   VALUES ($1, $2, $3, $4, $5) RETURNING *"#,
            )
            .bind(novel_id)
            .bind(name)
            .bind(parent_location_id)
            .bind(description)
            .bind(faction_id)
            .fetch_one(&self.db)
            .await?;
            Ok((created, "created"))
        }
    }

    async fn upsert_item(
        &self,
        novel_id: i32,
        spec: &ItemSpec,
        name: &str,
        owner_character_id: Option<i32>,
        owner_force_id: Option<i32>,
        location_id: Option<i32>,
        first_chapter_id: Option<i32>,
    ) -> AppResult<(Item, &'static str)> {
        if let Some(existing) = self.find_item_by_name(novel_id, name).await? {
            let updated = sqlx::query_as::<_, Item>(
                r#"UPDATE items SET
                    category = COALESCE($2, category),
                    rarity = COALESCE($3, rarity),
                    description = COALESCE($4, description),
                    origin = COALESCE($5, origin),
                    ability = COALESCE($6, ability),
                    usage_rule = COALESCE($7, usage_rule),
                    side_effect = COALESCE($8, side_effect),
                    current_owner_character_id = COALESCE($9, current_owner_character_id),
                    current_owner_force_id = COALESCE($10, current_owner_force_id),
                    current_location_id = COALESCE($11, current_location_id),
                    status = COALESCE($12, status),
                    level = COALESCE($13, level),
                    is_plot_item = COALESCE($14, is_plot_item),
                    first_appearance_chapter_id = COALESCE($15, first_appearance_chapter_id),
                    notes = COALESCE($16, notes)
                   WHERE id = $1 RETURNING *"#,
            )
            .bind(existing.id)
            .bind(clean_opt(spec.category.as_deref()))
            .bind(clean_opt(spec.rarity.as_deref()))
            .bind(clean_opt(spec.description.as_deref()))
            .bind(clean_opt(spec.origin.as_deref()))
            .bind(clean_opt(spec.ability.as_deref()))
            .bind(clean_opt(spec.usage_rule.as_deref()))
            .bind(clean_opt(spec.side_effect.as_deref()))
            .bind(owner_character_id)
            .bind(owner_force_id)
            .bind(location_id)
            .bind(clean_opt(spec.status.as_deref()))
            .bind(clean_opt(spec.level.as_deref()))
            .bind(spec.is_plot_item)
            .bind(first_chapter_id)
            .bind(clean_opt(spec.notes.as_deref()))
            .fetch_one(&self.db)
            .await?;
            Ok((updated, "updated"))
        } else {
            let created = sqlx::query_as::<_, Item>(
                r#"INSERT INTO items
                   (novel_id, name, category, rarity, description, origin, ability, usage_rule,
                    side_effect, current_owner_character_id, current_owner_force_id,
                    current_location_id, status, level, is_plot_item, first_appearance_chapter_id, notes)
                   VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12,
                           COALESCE($13, 'idle'), $14, COALESCE($15, FALSE), $16, $17)
                   RETURNING *"#,
            )
            .bind(novel_id)
            .bind(name)
            .bind(clean_opt(spec.category.as_deref()))
            .bind(clean_opt(spec.rarity.as_deref()))
            .bind(clean_opt(spec.description.as_deref()))
            .bind(clean_opt(spec.origin.as_deref()))
            .bind(clean_opt(spec.ability.as_deref()))
            .bind(clean_opt(spec.usage_rule.as_deref()))
            .bind(clean_opt(spec.side_effect.as_deref()))
            .bind(owner_character_id)
            .bind(owner_force_id)
            .bind(location_id)
            .bind(clean_opt(spec.status.as_deref()))
            .bind(clean_opt(spec.level.as_deref()))
            .bind(spec.is_plot_item)
            .bind(first_chapter_id)
            .bind(clean_opt(spec.notes.as_deref()))
            .fetch_one(&self.db)
            .await?;
            Ok((created, "created"))
        }
    }

    async fn upsert_outline(
        &self,
        novel_id: i32,
        spec: &OutlineSpec,
    ) -> AppResult<(Outline, &'static str)> {
        let action = if self
            .find_outline_by_index(novel_id, spec.chapter_index)
            .await?
            .is_some()
        {
            "updated"
        } else {
            "created"
        };
        let outline = sqlx::query_as::<_, Outline>(
            r#"INSERT INTO outlines
               (novel_id, chapter_index, title, summary, goal, conflict, turning_point, result, foreshadowing)
               VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)
               ON CONFLICT (novel_id, chapter_index) DO UPDATE SET
                 title = COALESCE(EXCLUDED.title, outlines.title),
                 summary = COALESCE(EXCLUDED.summary, outlines.summary),
                 goal = COALESCE(EXCLUDED.goal, outlines.goal),
                 conflict = COALESCE(EXCLUDED.conflict, outlines.conflict),
                 turning_point = COALESCE(EXCLUDED.turning_point, outlines.turning_point),
                 result = COALESCE(EXCLUDED.result, outlines.result),
                 foreshadowing = COALESCE(EXCLUDED.foreshadowing, outlines.foreshadowing)
               RETURNING *"#,
        )
        .bind(novel_id)
        .bind(spec.chapter_index)
        .bind(clean_opt(spec.title.as_deref()))
        .bind(clean_opt(spec.summary.as_deref()))
        .bind(clean_opt(spec.goal.as_deref()))
        .bind(clean_opt(spec.conflict.as_deref()))
        .bind(clean_opt(spec.turning_point.as_deref()))
        .bind(clean_opt(spec.result.as_deref()))
        .bind(clean_opt(spec.foreshadowing.as_deref()))
        .fetch_one(&self.db)
        .await?;
        Ok((outline, action))
    }

    async fn upsert_plot_point(
        &self,
        novel_id: i32,
        spec: &PlotPointSpec,
        title: &str,
        chapter_id: Option<i32>,
        outline_id: Option<i32>,
        related_character_id: Option<i32>,
    ) -> AppResult<(PlotPoint, &'static str)> {
        if let Some(existing) = self.find_plot_point_by_title(novel_id, title).await? {
            let updated = sqlx::query_as::<_, PlotPoint>(
                r#"UPDATE plot_points SET
                    chapter_id = COALESCE($2, chapter_id),
                    outline_id = COALESCE($3, outline_id),
                    type = COALESCE($4, type),
                    content = COALESCE($5, content),
                    status = COALESCE($6, status),
                    related_character_id = COALESCE($7, related_character_id)
                   WHERE id = $1 RETURNING *"#,
            )
            .bind(existing.id)
            .bind(chapter_id)
            .bind(outline_id)
            .bind(clean_opt(spec.r#type.as_deref()))
            .bind(clean_opt(spec.content.as_deref()))
            .bind(clean_opt(spec.status.as_deref()))
            .bind(related_character_id)
            .fetch_one(&self.db)
            .await?;
            Ok((updated, "updated"))
        } else {
            let created = sqlx::query_as::<_, PlotPoint>(
                r#"INSERT INTO plot_points
                   (novel_id, chapter_id, outline_id, title, type, content, status, related_character_id)
                   VALUES ($1, $2, $3, $4, $5, $6, COALESCE($7, 'planned'), $8)
                   RETURNING *"#,
            )
            .bind(novel_id)
            .bind(chapter_id)
            .bind(outline_id)
            .bind(title)
            .bind(clean_opt(spec.r#type.as_deref()))
            .bind(clean_opt(spec.content.as_deref()))
            .bind(clean_opt(spec.status.as_deref()))
            .bind(related_character_id)
            .fetch_one(&self.db)
            .await?;
            Ok((created, "created"))
        }
    }

    #[allow(clippy::too_many_arguments)]
    async fn upsert_foreshadowing(
        &self,
        novel_id: i32,
        spec: &ForeshadowingSpec,
        title: &str,
        content: &str,
        source_outline_id: Option<i32>,
        source_chapter_id: Option<i32>,
        payoff_outline_id: Option<i32>,
        payoff_chapter_id: Option<i32>,
        related_character_id: Option<i32>,
        related_item_id: Option<i32>,
    ) -> AppResult<(Foreshadowing, &'static str)> {
        let status = normalize_foreshadowing_status(spec.status.as_deref());
        if let Some(existing) = self.find_foreshadowing_by_title(novel_id, title).await? {
            let updated = sqlx::query_as::<_, Foreshadowing>(
                r#"UPDATE foreshadowings SET
                    content = COALESCE($2, content),
                    category = COALESCE($3, category),
                    importance = COALESCE($4, importance),
                    source_outline_id = COALESCE($5, source_outline_id),
                    source_chapter_id = COALESCE($6, source_chapter_id),
                    expected_payoff = COALESCE($7, expected_payoff),
                    payoff_outline_id = COALESCE($8, payoff_outline_id),
                    payoff_chapter_id = COALESCE($9, payoff_chapter_id),
                    actual_payoff_text = COALESCE($10, actual_payoff_text),
                    status = COALESCE($11, status),
                    related_character_id = COALESCE($12, related_character_id),
                    related_item_id = COALESCE($13, related_item_id),
                    notes = COALESCE($14, notes)
                   WHERE id = $1 RETURNING *"#,
            )
            .bind(existing.id)
            .bind(content)
            .bind(clean_opt(spec.category.as_deref()))
            .bind(clean_opt(spec.importance.as_deref()))
            .bind(source_outline_id)
            .bind(source_chapter_id)
            .bind(clean_opt(spec.expected_payoff.as_deref()))
            .bind(payoff_outline_id)
            .bind(payoff_chapter_id)
            .bind(clean_opt(spec.actual_payoff_text.as_deref()))
            .bind(status)
            .bind(related_character_id)
            .bind(related_item_id)
            .bind(clean_opt(spec.notes.as_deref()))
            .fetch_one(&self.db)
            .await?;
            Ok((updated, "updated"))
        } else {
            let created = sqlx::query_as::<_, Foreshadowing>(
                r#"INSERT INTO foreshadowings
                   (novel_id, title, content, category, importance, source_outline_id, source_chapter_id,
                    expected_payoff, payoff_outline_id, payoff_chapter_id, actual_payoff_text, status,
                    related_character_id, related_item_id, notes)
                   VALUES ($1, $2, $3, $4, COALESCE($5, 'medium'), $6, $7, $8, $9, $10, $11,
                           COALESCE($12, 'planted'), $13, $14, $15)
                   RETURNING *"#,
            )
            .bind(novel_id)
            .bind(title)
            .bind(content)
            .bind(clean_opt(spec.category.as_deref()))
            .bind(clean_opt(spec.importance.as_deref()))
            .bind(source_outline_id)
            .bind(source_chapter_id)
            .bind(clean_opt(spec.expected_payoff.as_deref()))
            .bind(payoff_outline_id)
            .bind(payoff_chapter_id)
            .bind(clean_opt(spec.actual_payoff_text.as_deref()))
            .bind(status)
            .bind(related_character_id)
            .bind(related_item_id)
            .bind(clean_opt(spec.notes.as_deref()))
            .fetch_one(&self.db)
            .await?;
            Ok((created, "created"))
        }
    }

    async fn upsert_chapter(
        &self,
        novel_id: i32,
        chapter_index: i32,
        outline_id: Option<i32>,
        title: Option<&str>,
        summary: Option<&str>,
        main_text: Option<&str>,
        status: &str,
    ) -> AppResult<Chapter> {
        let word_count = main_text
            .map(|text| text.chars().count() as i32)
            .unwrap_or(0);
        sqlx::query_as::<_, Chapter>(
            r#"INSERT INTO chapters
               (novel_id, chapter_index, outline_id, title, summary, main_text, word_count, status)
               VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
               ON CONFLICT (novel_id, chapter_index) DO UPDATE SET
                 outline_id = COALESCE(EXCLUDED.outline_id, chapters.outline_id),
                 title = COALESCE(EXCLUDED.title, chapters.title),
                 summary = COALESCE(EXCLUDED.summary, chapters.summary),
                 main_text = COALESCE(EXCLUDED.main_text, chapters.main_text),
                 word_count = CASE WHEN EXCLUDED.main_text IS NULL THEN chapters.word_count ELSE EXCLUDED.word_count END,
                 status = EXCLUDED.status,
                 version = chapters.version + 1
               RETURNING *"#,
        )
        .bind(novel_id)
        .bind(chapter_index)
        .bind(outline_id)
        .bind(title)
        .bind(summary)
        .bind(main_text)
        .bind(word_count)
        .bind(status)
        .fetch_one(&self.db)
        .await
        .map_err(Into::into)
    }

    async fn insert_chapter_version_with_note(
        &self,
        chapter: &Chapter,
        main_text: &str,
        summary: Option<&str>,
        change_note: &str,
        prompt_tag: &str,
    ) -> AppResult<()> {
        sqlx::query(
            r#"INSERT INTO chapter_versions
               (chapter_id, version, main_text, summary, change_note, model_name, prompt)
               VALUES ($1, $2, $3, $4, $5, $6, $7)
               ON CONFLICT (chapter_id, version) DO NOTHING"#,
        )
        .bind(chapter.id)
        .bind(chapter.version)
        .bind(main_text)
        .bind(summary)
        .bind(change_note)
        .bind(&self.model_name)
        .bind(prompt_tag)
        .execute(&self.db)
        .await?;
        Ok(())
    }

    async fn find_force_by_name(&self, novel_id: i32, name: &str) -> AppResult<Option<Force>> {
        sqlx::query_as::<_, Force>("SELECT * FROM forces WHERE novel_id = $1 AND name = $2")
            .bind(novel_id)
            .bind(name)
            .fetch_optional(&self.db)
            .await
            .map_err(Into::into)
    }

    async fn find_character_by_name(
        &self,
        novel_id: i32,
        name: &str,
    ) -> AppResult<Option<Character>> {
        sqlx::query_as::<_, Character>(
            "SELECT * FROM characters WHERE novel_id = $1 AND name = $2 ORDER BY id LIMIT 1",
        )
        .bind(novel_id)
        .bind(name)
        .fetch_optional(&self.db)
        .await
        .map_err(Into::into)
    }

    async fn find_location_by_name(
        &self,
        novel_id: i32,
        name: &str,
    ) -> AppResult<Option<Location>> {
        sqlx::query_as::<_, Location>(
            "SELECT * FROM locations WHERE novel_id = $1 AND name = $2 ORDER BY id LIMIT 1",
        )
        .bind(novel_id)
        .bind(name)
        .fetch_optional(&self.db)
        .await
        .map_err(Into::into)
    }

    async fn find_item_by_name(&self, novel_id: i32, name: &str) -> AppResult<Option<Item>> {
        sqlx::query_as::<_, Item>(
            "SELECT * FROM items WHERE novel_id = $1 AND name = $2 ORDER BY id LIMIT 1",
        )
        .bind(novel_id)
        .bind(name)
        .fetch_optional(&self.db)
        .await
        .map_err(Into::into)
    }

    async fn find_outline_by_index(
        &self,
        novel_id: i32,
        chapter_index: i32,
    ) -> AppResult<Option<Outline>> {
        sqlx::query_as::<_, Outline>(
            "SELECT * FROM outlines WHERE novel_id = $1 AND chapter_index = $2",
        )
        .bind(novel_id)
        .bind(chapter_index)
        .fetch_optional(&self.db)
        .await
        .map_err(Into::into)
    }

    async fn find_chapter_by_index(
        &self,
        novel_id: i32,
        chapter_index: i32,
    ) -> AppResult<Option<Chapter>> {
        sqlx::query_as::<_, Chapter>(
            "SELECT * FROM chapters WHERE novel_id = $1 AND chapter_index = $2",
        )
        .bind(novel_id)
        .bind(chapter_index)
        .fetch_optional(&self.db)
        .await
        .map_err(Into::into)
    }

    async fn find_plot_point_by_title(
        &self,
        novel_id: i32,
        title: &str,
    ) -> AppResult<Option<PlotPoint>> {
        sqlx::query_as::<_, PlotPoint>(
            "SELECT * FROM plot_points WHERE novel_id = $1 AND title = $2 ORDER BY id LIMIT 1",
        )
        .bind(novel_id)
        .bind(title)
        .fetch_optional(&self.db)
        .await
        .map_err(Into::into)
    }

    async fn find_foreshadowing_by_title(
        &self,
        novel_id: i32,
        title: &str,
    ) -> AppResult<Option<Foreshadowing>> {
        sqlx::query_as::<_, Foreshadowing>(
            "SELECT * FROM foreshadowings WHERE novel_id = $1 AND title = $2 ORDER BY id LIMIT 1",
        )
        .bind(novel_id)
        .bind(title)
        .fetch_optional(&self.db)
        .await
        .map_err(Into::into)
    }

    async fn set_novel_protagonist(&self, novel_id: i32, character_id: i32) -> AppResult<()> {
        sqlx::query("UPDATE novels SET protagonist_id = $2 WHERE id = $1")
            .bind(novel_id)
            .bind(character_id)
            .execute(&self.db)
            .await?;
        Ok(())
    }

    async fn update_force_leader(&self, force_id: i32, leader_id: i32) -> AppResult<()> {
        sqlx::query("UPDATE forces SET leader_character_id = $2 WHERE id = $1")
            .bind(force_id)
            .bind(leader_id)
            .execute(&self.db)
            .await?;
        Ok(())
    }

    async fn update_location_parent(&self, location_id: i32, parent_id: i32) -> AppResult<()> {
        if location_id == parent_id {
            return Ok(());
        }
        sqlx::query("UPDATE locations SET parent_location_id = $2 WHERE id = $1")
            .bind(location_id)
            .bind(parent_id)
            .execute(&self.db)
            .await?;
        Ok(())
    }

    async fn load_name_id_map(
        &self,
        table: &'static str,
        novel_id: i32,
    ) -> AppResult<HashMap<String, i32>> {
        let query = match table {
            "forces" => "SELECT name, id FROM forces WHERE novel_id = $1",
            "characters" => "SELECT name, id FROM characters WHERE novel_id = $1",
            "locations" => "SELECT name, id FROM locations WHERE novel_id = $1",
            "items" => "SELECT name, id FROM items WHERE novel_id = $1",
            _ => return Ok(HashMap::new()),
        };
        let rows = sqlx::query_as::<_, (String, i32)>(query)
            .bind(novel_id)
            .fetch_all(&self.db)
            .await?;
        Ok(rows.into_iter().collect())
    }

    async fn load_outline_id_map(&self, novel_id: i32) -> AppResult<HashMap<i32, i32>> {
        let rows = sqlx::query_as::<_, (i32, i32)>(
            "SELECT chapter_index, id FROM outlines WHERE novel_id = $1",
        )
        .bind(novel_id)
        .fetch_all(&self.db)
        .await?;
        Ok(rows.into_iter().collect())
    }

    async fn load_chapter_id_map(&self, novel_id: i32) -> AppResult<HashMap<i32, i32>> {
        let rows = sqlx::query_as::<_, (i32, i32)>(
            "SELECT chapter_index, id FROM chapters WHERE novel_id = $1",
        )
        .bind(novel_id)
        .fetch_all(&self.db)
        .await?;
        Ok(rows.into_iter().collect())
    }
}

#[derive(Debug, sqlx::FromRow)]
struct GenerationLogRow {
    id: i32,
}

#[derive(Debug, sqlx::FromRow)]
struct AgentJobRow {
    id: i32,
    novel_id: i32,
    user_id: Uuid,
    job_type: String,
    status: String,
    progress_completed: i32,
    progress_total: i32,
    request_payload: Value,
    result_payload: Option<Value>,
    error_message: Option<String>,
    started_at: Option<OffsetDateTime>,
    finished_at: Option<OffsetDateTime>,
    created_at: OffsetDateTime,
    updated_at: OffsetDateTime,
}

#[derive(Debug, sqlx::FromRow)]
struct RecoveredAgentJobRow {
    id: i32,
    previous_status: String,
    status: String,
}

#[derive(Debug, sqlx::FromRow)]
struct AgentJobListRow {
    id: i32,
    novel_id: i32,
    user_id: Uuid,
    job_type: String,
    status: String,
    progress_completed: i32,
    progress_total: i32,
    has_result_payload: bool,
    error_message: Option<String>,
    started_at: Option<OffsetDateTime>,
    finished_at: Option<OffsetDateTime>,
    created_at: OffsetDateTime,
    updated_at: OffsetDateTime,
}

#[derive(Debug, sqlx::FromRow)]
struct ActiveWritingAgentJobRow {
    id: i32,
    job_type: String,
    status: String,
}

impl From<AgentJobRow> for AgentJobResponse {
    fn from(row: AgentJobRow) -> Self {
        Self {
            id: row.id,
            novel_id: row.novel_id,
            user_id: row.user_id,
            job_type: row.job_type,
            status: row.status,
            progress_completed: row.progress_completed,
            progress_total: row.progress_total,
            request_payload: row.request_payload,
            result_payload: row.result_payload,
            error_message: row.error_message,
            started_at: row.started_at,
            finished_at: row.finished_at,
            created_at: row.created_at,
            updated_at: row.updated_at,
        }
    }
}

impl From<AgentJobListRow> for AgentJobListItemResponse {
    fn from(row: AgentJobListRow) -> Self {
        Self {
            id: row.id,
            novel_id: row.novel_id,
            user_id: row.user_id,
            job_type: row.job_type,
            status: row.status,
            progress_completed: row.progress_completed,
            progress_total: row.progress_total,
            has_result_payload: row.has_result_payload,
            error_message: row.error_message,
            started_at: row.started_at,
            finished_at: row.finished_at,
            created_at: row.created_at,
            updated_at: row.updated_at,
        }
    }
}

#[derive(Debug, sqlx::FromRow)]
struct AgentJobEventRow {
    id: i32,
    job_id: i32,
    event_type: String,
    payload: Value,
    created_at: OffsetDateTime,
}

impl From<AgentJobEventRow> for AgentJobEventResponse {
    fn from(row: AgentJobEventRow) -> Self {
        Self {
            id: row.id,
            job_id: row.job_id,
            event_type: row.event_type,
            payload: row.payload,
            created_at: row.created_at,
        }
    }
}

async fn lock_agent_job_writer_slot(
    tx: &mut Transaction<'_, Postgres>,
    novel_id: i32,
) -> AppResult<()> {
    sqlx::query("SELECT pg_advisory_xact_lock($1, $2)")
        .bind(20260315_i32)
        .bind(novel_id)
        .execute(&mut **tx)
        .await?;
    Ok(())
}

async fn ensure_no_active_writing_agent_job(
    tx: &mut Transaction<'_, Postgres>,
    user_id: Uuid,
    novel_id: i32,
) -> AppResult<()> {
    let active = sqlx::query_as::<_, ActiveWritingAgentJobRow>(
        r#"SELECT id, job_type, status
           FROM agent_jobs
           WHERE novel_id = $1
             AND user_id = $2
             AND status IN ('queued', 'running', 'cancel_requested')
             AND job_type IN ('creation_run', 'chapter_batch', 'revision_run', 'full_pipeline')
           ORDER BY created_at DESC, id DESC
           LIMIT 1"#,
    )
    .bind(novel_id)
    .bind(user_id)
    .fetch_optional(&mut **tx)
    .await?;

    if let Some(active) = active {
        debug_assert!(is_writing_agent_job_type(&active.job_type));
        return Err(AppError::conflict(active_writing_agent_job_message(
            &active,
        )));
    }

    Ok(())
}

#[derive(Debug)]
struct StoryContext {
    novel: Novel,
    target_words_per_chapter: i32,
    writing_config: Option<WritingConfig>,
    blueprint: Option<String>,
    world_settings: Vec<String>,
    forces: Vec<String>,
    characters: Vec<String>,
    locations: Vec<String>,
    items: Vec<String>,
    outlines: Vec<String>,
    plot_points: Vec<String>,
    foreshadowings: Vec<String>,
    previous_chapter: Option<String>,
    current_outline_id: Option<i32>,
    current_outline: Option<Outline>,
}

#[derive(Debug, Deserialize, Default)]
struct CreationPackage {
    #[serde(default)]
    novel: Option<NovelSpec>,
    #[serde(default)]
    world_settings: Vec<WorldSettingSpec>,
    #[serde(default)]
    forces: Vec<ForceSpec>,
    #[serde(default)]
    characters: Vec<CharacterSpec>,
    #[serde(default)]
    relationships: Vec<RelationshipSpec>,
    #[serde(default)]
    locations: Vec<LocationSpec>,
    #[serde(default)]
    items: Vec<ItemSpec>,
    #[serde(default)]
    outlines: Vec<OutlineSpec>,
    #[serde(default)]
    plot_points: Vec<PlotPointSpec>,
    #[serde(default)]
    foreshadowings: Vec<ForeshadowingSpec>,
}

#[derive(Debug, Deserialize, Default)]
struct NovelSpec {
    name: Option<String>,
    description: Option<String>,
    genre: Option<String>,
    topic: Option<String>,
    worldview: Option<String>,
    outline: Option<String>,
    total_chapters: Option<i32>,
}

#[derive(Debug, Deserialize, Default)]
struct WorldSettingSpec {
    category: Option<String>,
    name: Option<String>,
    content: Option<String>,
}

#[derive(Debug, Deserialize, Default)]
struct ForceSpec {
    name: Option<String>,
    description: Option<String>,
    ideology: Option<String>,
    attitude: Option<String>,
    position: Option<String>,
    leader_name: Option<String>,
}

#[derive(Debug, Deserialize, Default)]
struct CharacterSpec {
    name: Option<String>,
    gender: Option<String>,
    age: Option<i32>,
    identity: Option<String>,
    nickname: Option<String>,
    personality: Option<String>,
    appearance: Option<String>,
    background: Option<String>,
    goal: Option<String>,
    secret: Option<String>,
    ability: Option<String>,
    level: Option<String>,
    force_name: Option<String>,
    attitude_to_protagonist: Option<String>,
    position: Option<String>,
    is_protagonist: Option<bool>,
    is_important: Option<bool>,
}

#[derive(Debug, Deserialize, Default)]
struct RelationshipSpec {
    character_name: Option<String>,
    related_character_name: Option<String>,
    relation_type: Option<String>,
    description: Option<String>,
    intimacy: Option<i32>,
}

#[derive(Debug, Deserialize, Default)]
struct LocationSpec {
    name: Option<String>,
    parent_name: Option<String>,
    description: Option<String>,
    faction_name: Option<String>,
}

#[derive(Debug, Deserialize, Default)]
struct ItemSpec {
    name: Option<String>,
    category: Option<String>,
    rarity: Option<String>,
    description: Option<String>,
    origin: Option<String>,
    ability: Option<String>,
    usage_rule: Option<String>,
    side_effect: Option<String>,
    owner_character_name: Option<String>,
    owner_force_name: Option<String>,
    location_name: Option<String>,
    status: Option<String>,
    level: Option<String>,
    is_plot_item: Option<bool>,
    notes: Option<String>,
}

#[derive(Debug, Deserialize, Default)]
struct OutlineSpec {
    chapter_index: i32,
    title: Option<String>,
    summary: Option<String>,
    goal: Option<String>,
    conflict: Option<String>,
    turning_point: Option<String>,
    result: Option<String>,
    foreshadowing: Option<String>,
}

#[derive(Debug, Deserialize, Default)]
struct PlotPointSpec {
    title: Option<String>,
    #[serde(rename = "type")]
    r#type: Option<String>,
    content: Option<String>,
    status: Option<String>,
    chapter_index: Option<i32>,
    related_character_name: Option<String>,
}

#[derive(Debug, Deserialize, Default)]
struct ForeshadowingSpec {
    title: Option<String>,
    content: Option<String>,
    category: Option<String>,
    importance: Option<String>,
    source_chapter_index: Option<i32>,
    expected_payoff: Option<String>,
    payoff_chapter_index: Option<i32>,
    actual_payoff_text: Option<String>,
    status: Option<String>,
    related_character_name: Option<String>,
    related_item_name: Option<String>,
    notes: Option<String>,
}

#[derive(Debug, Deserialize)]
struct ChapterDraftSpec {
    title: Option<String>,
    summary: Option<String>,
    main_text: String,
}

#[derive(Debug, Deserialize, Default)]
struct ChapterStatePackage {
    chapter_summary: Option<String>,
    #[serde(default)]
    character_updates: Vec<CharacterSpec>,
    #[serde(default)]
    relationship_updates: Vec<RelationshipSpec>,
    #[serde(default)]
    item_updates: Vec<ItemSpec>,
    #[serde(default)]
    plot_point_updates: Vec<PlotPointSpec>,
    #[serde(default)]
    foreshadowing_updates: Vec<ForeshadowingSpec>,
}

#[derive(Debug, Deserialize)]
struct ChapterRevisionSpec {
    title: Option<String>,
    summary: Option<String>,
    main_text: String,
    change_note: Option<String>,
}

#[derive(Debug, Deserialize, Default)]
struct ChapterQaPackage {
    #[serde(default)]
    overall_score: i32,
    summary: Option<String>,
    #[serde(default)]
    issues: Vec<ChapterQaIssueSpec>,
    #[serde(default)]
    suggestions: Vec<String>,
}

#[derive(Debug, Deserialize, Default)]
struct ChapterQaIssueSpec {
    category: Option<String>,
    severity: Option<String>,
    message: Option<String>,
    evidence: Option<String>,
    suggestion: Option<String>,
}

#[derive(Debug, Deserialize, Default)]
struct NovelQaPackage {
    #[serde(default)]
    overall_score: i32,
    summary: Option<String>,
    #[serde(default)]
    issues: Vec<NovelQaIssueSpec>,
    #[serde(default)]
    suggestions: Vec<String>,
}

#[derive(Debug, Deserialize, Default)]
struct NovelQaIssueSpec {
    category: Option<String>,
    severity: Option<String>,
    message: Option<String>,
    chapter_index: Option<i32>,
    related_entity: Option<String>,
    evidence: Option<String>,
    suggestion: Option<String>,
}

#[derive(Debug, Deserialize, Default)]
struct NovelRevisionPlanPackage {
    summary: Option<String>,
    #[serde(default)]
    tasks: Vec<NovelRevisionTaskSpec>,
}

#[derive(Debug, Deserialize, Default)]
struct NovelRevisionTaskSpec {
    chapter_index: Option<i32>,
    priority: Option<String>,
    category: Option<String>,
    problem: Option<String>,
    revision_goal: Option<String>,
    #[serde(default)]
    constraints: Vec<String>,
    #[serde(default)]
    depends_on_chapters: Vec<i32>,
}

fn normalize_stages(stages: Option<Vec<CreationStage>>) -> AppResult<Vec<CreationStage>> {
    let stages = stages.unwrap_or_else(default_bootstrap_stages);
    if stages.is_empty() {
        return Err(AppError::bad_request("至少需要选择一个创作阶段"));
    }
    Ok(stages)
}

fn validate_bootstrap_stages(stages: &[CreationStage]) -> AppResult<()> {
    if let Some(stage) = stages.iter().find(|stage| !is_bootstrap_stage(**stage)) {
        return Err(AppError::bad_request(format!(
            "{} 阶段需要使用章节专用接口或章节批处理执行",
            stage.as_str()
        )));
    }
    Ok(())
}

fn is_bootstrap_stage(stage: CreationStage) -> bool {
    matches!(
        stage,
        CreationStage::Novel
            | CreationStage::World
            | CreationStage::Cast
            | CreationStage::Locations
            | CreationStage::Items
            | CreationStage::Outline
            | CreationStage::PlotPoints
            | CreationStage::Foreshadowings
    )
}

fn count_unique_stages(stages: &[CreationStage]) -> usize {
    stages.iter().copied().collect::<HashSet<_>>().len()
}

fn creation_run_progress_completed(progress: CreationRunProgress, completed_stages: i32) -> i32 {
    progress.progress_offset + completed_stages
}

fn normalize_chapter_count(requested: Option<i32>, novel_total: i32) -> i32 {
    requested.unwrap_or(novel_total).clamp(1, 200)
}

fn validate_batch_request(req: &RunChapterBatchRequest) -> AppResult<()> {
    if req.start_chapter_index < 1 {
        return Err(AppError::bad_request("起始章节序号必须大于 0"));
    }
    if req.end_chapter_index < req.start_chapter_index {
        return Err(AppError::bad_request("结束章节序号不能小于起始章节序号"));
    }
    if req.end_chapter_index - req.start_chapter_index > 99 {
        return Err(AppError::bad_request("单次批量流程最多处理 100 章"));
    }
    if !req.draft.unwrap_or(true)
        && !req.qa.unwrap_or(false)
        && !req.state_update.unwrap_or(true)
        && !req.revise.unwrap_or(false)
        && !req.state_update_after_revision.unwrap_or(false)
    {
        return Err(AppError::bad_request("至少需要启用一个章节处理步骤"));
    }
    Ok(())
}

fn validate_chapter_index_range(start: Option<i32>, end: Option<i32>) -> AppResult<()> {
    if start.is_some_and(|value| value < 1) {
        return Err(AppError::bad_request("起始章节序号必须大于 0"));
    }
    if end.is_some_and(|value| value < 1) {
        return Err(AppError::bad_request("结束章节序号必须大于 0"));
    }
    if let (Some(start), Some(end)) = (start, end) {
        if end < start {
            return Err(AppError::bad_request("结束章节序号不能小于起始章节序号"));
        }
    }
    Ok(())
}

fn validate_novel_qa_range(start: Option<i32>, end: Option<i32>) -> AppResult<()> {
    validate_chapter_index_range(start, end)
}

fn failed_batch_step(step: BatchChapterStep, err: AppError) -> BatchStepResult {
    BatchStepResult {
        step,
        status: "failed".to_string(),
        message: err.to_string(),
        chapter_id: None,
        version: None,
        generation_log_id: None,
    }
}

fn batch_step_allows_continuation(result: &BatchStepResult, continue_on_error: bool) -> bool {
    result.status != "failed" || continue_on_error
}

fn qa_issue_from_spec(spec: ChapterQaIssueSpec) -> Option<ChapterQaIssue> {
    let message = spec.message.as_deref().and_then(clean_str)?.to_string();
    Some(ChapterQaIssue {
        category: spec
            .category
            .as_deref()
            .and_then(clean_str)
            .unwrap_or("general")
            .to_string(),
        severity: spec
            .severity
            .as_deref()
            .and_then(clean_str)
            .unwrap_or("minor")
            .to_string(),
        message,
        evidence: spec
            .evidence
            .and_then(|value| clean_str(&value).map(str::to_string)),
        suggestion: spec
            .suggestion
            .and_then(|value| clean_str(&value).map(str::to_string)),
    })
}

fn novel_qa_issue_from_spec(spec: NovelQaIssueSpec) -> Option<NovelQaIssue> {
    let message = spec.message.as_deref().and_then(clean_str)?.to_string();
    Some(NovelQaIssue {
        category: spec
            .category
            .as_deref()
            .and_then(clean_str)
            .unwrap_or("general")
            .to_string(),
        severity: spec
            .severity
            .as_deref()
            .and_then(clean_str)
            .unwrap_or("minor")
            .to_string(),
        message,
        chapter_index: spec.chapter_index,
        related_entity: spec
            .related_entity
            .and_then(|value| clean_str(&value).map(str::to_string)),
        evidence: spec
            .evidence
            .and_then(|value| clean_str(&value).map(str::to_string)),
        suggestion: spec
            .suggestion
            .and_then(|value| clean_str(&value).map(str::to_string)),
    })
}

fn novel_revision_task_from_spec(
    spec: NovelRevisionTaskSpec,
    allowed_chapter_indexes: &HashSet<i32>,
) -> Option<NovelRevisionTask> {
    let chapter_index = spec.chapter_index.filter(|value| {
        *value > 0
            && (allowed_chapter_indexes.is_empty() || allowed_chapter_indexes.contains(value))
    })?;
    let problem = spec.problem.as_deref().and_then(clean_str)?.to_string();
    let revision_goal = spec
        .revision_goal
        .as_deref()
        .and_then(clean_str)?
        .to_string();
    let mut depends_on_chapters = Vec::new();
    for chapter_index in spec.depends_on_chapters {
        if chapter_index > 0 && !depends_on_chapters.contains(&chapter_index) {
            depends_on_chapters.push(chapter_index);
        }
    }

    Some(NovelRevisionTask {
        chapter_index,
        priority: normalize_revision_priority(spec.priority.as_deref()).to_string(),
        category: normalize_revision_category(spec.category.as_deref()).to_string(),
        problem,
        revision_goal,
        constraints: spec
            .constraints
            .into_iter()
            .filter_map(|value| clean_str(&value).map(str::to_string))
            .collect(),
        depends_on_chapters,
    })
}

fn normalize_revision_priority(priority: Option<&str>) -> &'static str {
    let Some(priority) = priority.and_then(clean_str) else {
        return "medium";
    };
    match priority
        .to_ascii_lowercase()
        .replace([' ', '-'], "_")
        .as_str()
    {
        "low" => "low",
        "medium" | "normal" => "medium",
        "high" => "high",
        "critical" | "blocker" => "critical",
        _ => "medium",
    }
}

fn normalize_revision_category(category: Option<&str>) -> String {
    let Some(category) = category.and_then(clean_str) else {
        return "general".to_string();
    };
    let normalized = category.to_ascii_lowercase().replace([' ', '-'], "_");
    match normalized.as_str() {
        "continuity" | "motivation" | "item_state" | "plot" | "foreshadowing" | "timeline"
        | "style" | "pacing" | "structure" => normalized,
        _ => category.to_string(),
    }
}

fn group_revision_tasks_by_chapter(
    tasks: &[NovelRevisionTask],
) -> AppResult<BTreeMap<i32, Vec<NovelRevisionTask>>> {
    if tasks.is_empty() {
        return Err(AppError::bad_request("至少需要提供一个修订任务"));
    }
    if tasks.len() > 200 {
        return Err(AppError::bad_request("单次最多执行 200 个修订任务"));
    }

    let mut grouped = BTreeMap::<i32, Vec<NovelRevisionTask>>::new();
    for task in tasks {
        let task = normalize_revision_task(task)?;
        grouped.entry(task.chapter_index).or_default().push(task);
    }
    if grouped.len() > 100 {
        return Err(AppError::bad_request("单次最多修订 100 章"));
    }
    Ok(grouped)
}

fn normalize_revision_task(task: &NovelRevisionTask) -> AppResult<NovelRevisionTask> {
    if task.chapter_index < 1 {
        return Err(AppError::bad_request("修订任务章节序号必须大于 0"));
    }
    let problem = clean_str(&task.problem)
        .ok_or_else(|| AppError::bad_request("修订任务 problem 不能为空"))?
        .to_string();
    let revision_goal = clean_str(&task.revision_goal)
        .ok_or_else(|| AppError::bad_request("修订任务 revision_goal 不能为空"))?
        .to_string();
    let mut constraints = Vec::new();
    for constraint in &task.constraints {
        if let Some(value) = clean_str(constraint).map(str::to_string) {
            if !constraints.contains(&value) {
                constraints.push(value);
            }
        }
    }
    let mut depends_on_chapters = Vec::new();
    for chapter_index in &task.depends_on_chapters {
        if *chapter_index > 0 && !depends_on_chapters.contains(chapter_index) {
            depends_on_chapters.push(*chapter_index);
        }
    }

    Ok(NovelRevisionTask {
        chapter_index: task.chapter_index,
        priority: normalize_revision_priority(Some(&task.priority)).to_string(),
        category: normalize_revision_category(Some(&task.category)),
        problem,
        revision_goal,
        constraints,
        depends_on_chapters,
    })
}

fn revision_plan_focus(
    tasks: &[NovelRevisionTask],
    requested_focus: Option<&Vec<String>>,
) -> Vec<String> {
    let mut focus = Vec::new();
    if let Some(requested_focus) = requested_focus {
        for item in requested_focus {
            push_unique_clean(&mut focus, item);
        }
    }
    for task in tasks {
        push_unique_clean(&mut focus, &task.category);
    }
    if focus.is_empty() {
        focus.push("整书修订计划".to_string());
    }
    focus
}

fn format_revision_plan_extra_instructions(
    tasks: &[NovelRevisionTask],
    extra_instructions: Option<&str>,
) -> String {
    let mut sections = Vec::new();
    if let Some(extra) = extra_instructions.and_then(clean_str) {
        sections.push(format!("全局额外要求：{}", compact_single_line(extra)));
    }
    sections.push(format!(
        "请按以下整书修订计划修订本章；一次性解决本章列出的全部任务，不要改动无关情节。\n{}",
        format_revision_task_list(tasks)
    ));
    sections.join("\n\n")
}

fn format_revision_plan_state_extra_instructions(
    tasks: &[NovelRevisionTask],
    extra_instructions: Option<&str>,
) -> String {
    let mut sections = Vec::new();
    if let Some(extra) = extra_instructions.and_then(clean_str) {
        sections.push(format!("全局额外要求：{}", compact_single_line(extra)));
    }
    sections.push(format!(
        "本章刚按以下修订任务完成改写，请只回写修订后正文中已经成立的事实变化。\n{}",
        format_revision_task_list(tasks)
    ));
    sections.join("\n\n")
}

fn format_revision_task_list(tasks: &[NovelRevisionTask]) -> String {
    tasks
        .iter()
        .enumerate()
        .map(|(index, task)| {
            let constraints = if task.constraints.is_empty() {
                "无".to_string()
            } else {
                task.constraints.join("；")
            };
            let depends_on_chapters = if task.depends_on_chapters.is_empty() {
                "无".to_string()
            } else {
                task.depends_on_chapters
                    .iter()
                    .map(ToString::to_string)
                    .collect::<Vec<_>>()
                    .join("、")
            };
            format!(
                "{}. [{} / {}] 问题：{}；目标：{}；约束：{}；关联章节：{}",
                index + 1,
                task.priority,
                task.category,
                compact_single_line(&task.problem),
                compact_single_line(&task.revision_goal),
                constraints,
                depends_on_chapters
            )
        })
        .collect::<Vec<_>>()
        .join("\n")
}

fn push_unique_clean(values: &mut Vec<String>, value: &str) {
    if let Some(value) = clean_str(value).map(str::to_string) {
        if !values.contains(&value) {
            values.push(value);
        }
    }
}

fn count_batch_steps(chapters: &[BatchChapterResult]) -> (u32, u32) {
    let mut completed_steps = 0;
    let mut failed_steps = 0;
    for chapter in chapters {
        for step in &chapter.steps {
            if step.status == "succeeded" {
                completed_steps += 1;
            } else if step.status == "failed" {
                failed_steps += 1;
            }
        }
    }
    (completed_steps, failed_steps)
}

fn chapter_batch_response(
    novel_id: i32,
    req: &RunChapterBatchRequest,
    completed_steps: u32,
    failed_steps: u32,
    chapters: Vec<BatchChapterResult>,
) -> RunChapterBatchResponse {
    RunChapterBatchResponse {
        novel_id,
        start_chapter_index: req.start_chapter_index,
        end_chapter_index: req.end_chapter_index,
        completed_steps,
        failed_steps,
        chapters,
    }
}

fn revision_run_response(
    novel_id: i32,
    planned_chapters: usize,
    task_count: usize,
    completed_steps: u32,
    failed_steps: u32,
    chapters: Vec<BatchChapterResult>,
) -> ExecuteNovelRevisionPlanResponse {
    ExecuteNovelRevisionPlanResponse {
        novel_id,
        planned_chapters,
        task_count,
        completed_steps,
        failed_steps,
        chapters,
    }
}

fn estimate_batch_total_steps(req: &RunChapterBatchRequest) -> i32 {
    let chapter_count = req.end_chapter_index - req.start_chapter_index + 1;
    let mut steps_per_chapter = 0;
    if req.draft.unwrap_or(true) {
        steps_per_chapter += 1;
    }
    if req.qa.unwrap_or(false) {
        steps_per_chapter += 1;
    }
    if req.state_update.unwrap_or(true) {
        steps_per_chapter += 1;
    }
    if req.revise.unwrap_or(false) {
        steps_per_chapter += 1;
    }
    if req.state_update_after_revision.unwrap_or(false) {
        steps_per_chapter += 1;
    }
    chapter_count * steps_per_chapter
}

fn estimate_revision_run_total_steps(
    chapter_count: usize,
    req: &ExecuteNovelRevisionPlanRequest,
) -> i32 {
    let mut steps_per_chapter = 1;
    if req.state_update_after_revision.unwrap_or(false) {
        steps_per_chapter += 1;
    }
    chapter_count as i32 * steps_per_chapter
}

fn pipeline_revision_run_progress_weight(req: &ExecuteNovelRevisionPlanRequest) -> AppResult<i32> {
    let grouped = group_revision_tasks_by_chapter(&req.tasks)?;
    Ok(estimate_revision_run_total_steps(grouped.len(), req).max(1))
}

fn deferred_pipeline_revision_run_progress_delta(
    req: &RunCreationPipelineRequest,
    progress_weight: i32,
) -> i32 {
    if req.revision_run_request.is_some() || progress_weight <= 1 {
        0
    } else {
        progress_weight - 1
    }
}

fn creation_pipeline_step_enabled(
    req: &RunCreationPipelineRequest,
    step: CreationPipelineStep,
) -> bool {
    match step {
        CreationPipelineStep::CreationRun => req.creation_run.unwrap_or(true),
        CreationPipelineStep::ChapterBatch => req.chapter_batch.unwrap_or(true),
        CreationPipelineStep::NovelQa => req.novel_qa.unwrap_or(true),
        CreationPipelineStep::RevisionPlan => req.revision_plan.unwrap_or(true),
        CreationPipelineStep::RevisionRun => req.revision_run.unwrap_or_else(|| {
            req.revision_run_request.is_some() || req.revision_plan.unwrap_or(true)
        }),
        CreationPipelineStep::Export => req.export.unwrap_or_else(|| req.export_query.is_some()),
    }
}

fn creation_pipeline_steps(req: &RunCreationPipelineRequest) -> Vec<CreationPipelineStep> {
    [
        CreationPipelineStep::CreationRun,
        CreationPipelineStep::ChapterBatch,
        CreationPipelineStep::NovelQa,
        CreationPipelineStep::RevisionPlan,
        CreationPipelineStep::RevisionRun,
        CreationPipelineStep::Export,
    ]
    .into_iter()
    .filter(|step| creation_pipeline_step_enabled(req, *step))
    .collect()
}

fn creation_pipeline_chapter_range(
    novel: &Novel,
    req: &RunCreationPipelineRequest,
) -> AppResult<(i32, i32)> {
    if let Some(batch_req) = req.chapter_batch_request.as_ref() {
        validate_batch_request(batch_req)?;
        return Ok((batch_req.start_chapter_index, batch_req.end_chapter_index));
    }

    let start_chapter_index = req
        .novel_qa_request
        .as_ref()
        .and_then(|value| value.start_chapter_index)
        .or_else(|| {
            req.revision_plan_request
                .as_ref()
                .and_then(|value| value.start_chapter_index)
        })
        .or_else(|| {
            req.export_query
                .as_ref()
                .and_then(|value| value.start_chapter_index)
        })
        .unwrap_or(1);
    let end_chapter_index = req
        .novel_qa_request
        .as_ref()
        .and_then(|value| value.end_chapter_index)
        .or_else(|| {
            req.revision_plan_request
                .as_ref()
                .and_then(|value| value.end_chapter_index)
        })
        .or_else(|| {
            req.export_query
                .as_ref()
                .and_then(|value| value.end_chapter_index)
        })
        .or_else(|| {
            req.creation_run_request
                .as_ref()
                .and_then(|value| value.chapter_count)
        })
        .unwrap_or_else(|| normalize_chapter_count(None, novel.total_chapters));

    validate_chapter_index_range(Some(start_chapter_index), Some(end_chapter_index))?;
    Ok((start_chapter_index, end_chapter_index))
}

fn effective_pipeline_creation_run_request(
    novel: &Novel,
    req: &RunCreationPipelineRequest,
) -> AppResult<RunCreationRequest> {
    let (_, end_chapter_index) = creation_pipeline_chapter_range(novel, req)?;
    let mut creation_req = req
        .creation_run_request
        .clone()
        .unwrap_or(RunCreationRequest {
            stages: None,
            chapter_count: Some(end_chapter_index),
            extra_instructions: None,
        });
    if creation_req.chapter_count.is_none() {
        creation_req.chapter_count = Some(end_chapter_index);
    }
    Ok(creation_req)
}

fn effective_pipeline_chapter_batch_request(
    novel: &Novel,
    req: &RunCreationPipelineRequest,
) -> AppResult<RunChapterBatchRequest> {
    let continue_on_error = req.continue_on_error.unwrap_or(false);
    if let Some(mut batch_req) = req.chapter_batch_request.clone() {
        if batch_req.continue_on_error.is_none() {
            batch_req.continue_on_error = Some(continue_on_error);
        }
        return Ok(batch_req);
    }

    let (start_chapter_index, end_chapter_index) = creation_pipeline_chapter_range(novel, req)?;
    Ok(RunChapterBatchRequest {
        start_chapter_index,
        end_chapter_index,
        draft: Some(true),
        qa: Some(false),
        state_update: Some(true),
        revise: Some(false),
        state_update_after_revision: Some(false),
        continue_on_error: Some(continue_on_error),
        overwrite: None,
        target_words: None,
        draft_extra_instructions: None,
        qa_focus: None,
        qa_extra_instructions: None,
        state_extra_instructions: None,
        revision_focus: None,
        revision_extra_instructions: None,
    })
}

fn effective_pipeline_novel_qa_request(
    novel: &Novel,
    req: &RunCreationPipelineRequest,
) -> AppResult<QaNovelRequest> {
    let (start_chapter_index, end_chapter_index) = creation_pipeline_chapter_range(novel, req)?;
    let mut qa_req = req.novel_qa_request.clone().unwrap_or(QaNovelRequest {
        focus: None,
        extra_instructions: None,
        start_chapter_index: Some(start_chapter_index),
        end_chapter_index: Some(end_chapter_index),
        max_chapters: Some(end_chapter_index - start_chapter_index + 1),
    });
    if qa_req.start_chapter_index.is_none() {
        qa_req.start_chapter_index = Some(start_chapter_index);
    }
    if qa_req.end_chapter_index.is_none() {
        qa_req.end_chapter_index = Some(end_chapter_index);
    }
    if qa_req.max_chapters.is_none() {
        qa_req.max_chapters = Some(end_chapter_index - start_chapter_index + 1);
    }
    Ok(qa_req)
}

fn effective_pipeline_revision_plan_request(
    novel: &Novel,
    req: &RunCreationPipelineRequest,
    qa_result: Option<&QaNovelResponse>,
) -> AppResult<PlanNovelRevisionRequest> {
    let (start_chapter_index, end_chapter_index) = creation_pipeline_chapter_range(novel, req)?;
    let mut plan_req = req
        .revision_plan_request
        .clone()
        .unwrap_or(PlanNovelRevisionRequest {
            focus: None,
            extra_instructions: None,
            start_chapter_index: Some(start_chapter_index),
            end_chapter_index: Some(end_chapter_index),
            max_chapters: Some(end_chapter_index - start_chapter_index + 1),
            qa_summary: None,
            qa_issues: None,
        });
    if plan_req.start_chapter_index.is_none() {
        plan_req.start_chapter_index = Some(start_chapter_index);
    }
    if plan_req.end_chapter_index.is_none() {
        plan_req.end_chapter_index = Some(end_chapter_index);
    }
    if plan_req.max_chapters.is_none() {
        plan_req.max_chapters = Some(end_chapter_index - start_chapter_index + 1);
    }
    if let Some(qa_result) = qa_result {
        if plan_req.qa_summary.is_none() {
            plan_req.qa_summary = Some(qa_result.summary.clone());
        }
        if plan_req.qa_issues.is_none() {
            plan_req.qa_issues = Some(qa_result.issues.clone());
        }
    }
    Ok(plan_req)
}

fn effective_pipeline_revision_run_request(
    req: &RunCreationPipelineRequest,
    plan_result: Option<&PlanNovelRevisionResponse>,
) -> AppResult<Option<ExecuteNovelRevisionPlanRequest>> {
    let continue_on_error = req.continue_on_error.unwrap_or(false);
    if let Some(mut revision_req) = req.revision_run_request.clone() {
        if revision_req.continue_on_error.is_none() {
            revision_req.continue_on_error = Some(continue_on_error);
        }
        group_revision_tasks_by_chapter(&revision_req.tasks)?;
        return Ok(Some(revision_req));
    }

    let Some(plan_result) = plan_result else {
        return Ok(None);
    };
    if plan_result.tasks.is_empty() {
        return Ok(None);
    }

    Ok(Some(ExecuteNovelRevisionPlanRequest {
        tasks: plan_result.tasks.clone(),
        continue_on_error: Some(continue_on_error),
        state_update_after_revision: Some(true),
        target_words: None,
        revision_focus: None,
        revision_extra_instructions: None,
        state_extra_instructions: None,
    }))
}

fn effective_pipeline_export_query(
    novel: &Novel,
    req: &RunCreationPipelineRequest,
) -> AppResult<ExportNovelQuery> {
    let (start_chapter_index, end_chapter_index) = creation_pipeline_chapter_range(novel, req)?;
    let mut export_query = req.export_query.clone().unwrap_or(ExportNovelQuery {
        format: Some("markdown".to_string()),
        status: None,
        include_empty: None,
        include_metadata: Some(true),
        start_chapter_index: Some(start_chapter_index),
        end_chapter_index: Some(end_chapter_index),
    });
    if export_query.format.is_none() {
        export_query.format = Some("markdown".to_string());
    }
    if export_query.include_metadata.is_none() {
        export_query.include_metadata = Some(true);
    }
    if export_query.start_chapter_index.is_none() {
        export_query.start_chapter_index = Some(start_chapter_index);
    }
    if export_query.end_chapter_index.is_none() {
        export_query.end_chapter_index = Some(end_chapter_index);
    }
    Ok(export_query)
}

fn validate_creation_pipeline_request(
    novel: &Novel,
    req: &RunCreationPipelineRequest,
) -> AppResult<()> {
    if creation_pipeline_steps(req).is_empty() {
        return Err(AppError::bad_request("至少需要启用一个完整流水线阶段"));
    }

    if creation_pipeline_step_enabled(req, CreationPipelineStep::CreationRun) {
        let creation_req = effective_pipeline_creation_run_request(novel, req)?;
        let stages = normalize_stages(creation_req.stages)?;
        validate_bootstrap_stages(&stages)?;
    }
    if creation_pipeline_step_enabled(req, CreationPipelineStep::ChapterBatch) {
        let batch_req = effective_pipeline_chapter_batch_request(novel, req)?;
        validate_batch_request(&batch_req)?;
    }
    if creation_pipeline_step_enabled(req, CreationPipelineStep::NovelQa) {
        let qa_req = effective_pipeline_novel_qa_request(novel, req)?;
        validate_novel_qa_range(qa_req.start_chapter_index, qa_req.end_chapter_index)?;
    }
    if creation_pipeline_step_enabled(req, CreationPipelineStep::RevisionPlan) {
        let plan_req = effective_pipeline_revision_plan_request(novel, req, None)?;
        validate_chapter_index_range(plan_req.start_chapter_index, plan_req.end_chapter_index)?;
    }
    if creation_pipeline_step_enabled(req, CreationPipelineStep::RevisionRun) {
        if !creation_pipeline_step_enabled(req, CreationPipelineStep::RevisionPlan)
            && req.revision_run_request.is_none()
        {
            return Err(AppError::bad_request(
                "未启用修订计划时，执行修订阶段必须提供 revision_run_request.tasks",
            ));
        }
        let _ = effective_pipeline_revision_run_request(req, None)?;
    }
    if creation_pipeline_step_enabled(req, CreationPipelineStep::Export) {
        let export_query = effective_pipeline_export_query(novel, req)?;
        normalize_export_format(export_query.format.as_deref())?;
        validate_chapter_index_range(
            export_query.start_chapter_index,
            export_query.end_chapter_index,
        )?;
    }

    Ok(())
}

fn estimate_creation_pipeline_total_steps(
    novel: &Novel,
    req: &RunCreationPipelineRequest,
) -> AppResult<i32> {
    validate_creation_pipeline_request(novel, req)?;

    let mut total = 0;
    if creation_pipeline_step_enabled(req, CreationPipelineStep::CreationRun) {
        let creation_req = effective_pipeline_creation_run_request(novel, req)?;
        total += count_unique_stages(&normalize_stages(creation_req.stages)?) as i32;
    }
    if creation_pipeline_step_enabled(req, CreationPipelineStep::ChapterBatch) {
        let batch_req = effective_pipeline_chapter_batch_request(novel, req)?;
        total += estimate_batch_total_steps(&batch_req);
    }
    if creation_pipeline_step_enabled(req, CreationPipelineStep::NovelQa) {
        total += 1;
    }
    if creation_pipeline_step_enabled(req, CreationPipelineStep::RevisionPlan) {
        total += 1;
    }
    if creation_pipeline_step_enabled(req, CreationPipelineStep::RevisionRun) {
        total += if let Some(revision_req) = req.revision_run_request.as_ref() {
            pipeline_revision_run_progress_weight(revision_req)?
        } else {
            1
        };
    }
    if creation_pipeline_step_enabled(req, CreationPipelineStep::Export) {
        total += 1;
    }

    Ok(total.max(1))
}

fn preview_creation_pipeline(
    novel: &Novel,
    req: &RunCreationPipelineRequest,
) -> AppResult<CreationPipelinePreviewResponse> {
    validate_creation_pipeline_request(novel, req)?;
    let (start_chapter_index, end_chapter_index) = creation_pipeline_chapter_range(novel, req)?;
    let mut stages = Vec::new();

    if creation_pipeline_step_enabled(req, CreationPipelineStep::CreationRun) {
        let creation_req = effective_pipeline_creation_run_request(novel, req)?;
        let progress_weight =
            count_unique_stages(&normalize_stages(creation_req.stages.clone())?) as i32;
        stages.push(pipeline_preview_stage(
            CreationPipelineStep::CreationRun,
            progress_weight,
            "ready",
            "将生成并落库 story bible、章节纲和基础规划数据",
            Some(pipeline_result_value(&creation_req)?),
        ));
    }

    if creation_pipeline_step_enabled(req, CreationPipelineStep::ChapterBatch) {
        let batch_req = effective_pipeline_chapter_batch_request(novel, req)?;
        let progress_weight = estimate_batch_total_steps(&batch_req);
        stages.push(pipeline_preview_stage(
            CreationPipelineStep::ChapterBatch,
            progress_weight,
            "ready",
            "将按章节范围执行草稿、QA、状态回写和修订流水线",
            Some(pipeline_result_value(&batch_req)?),
        ));
    }

    if creation_pipeline_step_enabled(req, CreationPipelineStep::NovelQa) {
        let qa_req = effective_pipeline_novel_qa_request(novel, req)?;
        stages.push(pipeline_preview_stage(
            CreationPipelineStep::NovelQa,
            1,
            "ready",
            "将对章节样本进行整书连续性和一致性 QA",
            Some(pipeline_result_value(&qa_req)?),
        ));
    }

    if creation_pipeline_step_enabled(req, CreationPipelineStep::RevisionPlan) {
        let plan_req = effective_pipeline_revision_plan_request(novel, req, None)?;
        stages.push(pipeline_preview_stage(
            CreationPipelineStep::RevisionPlan,
            1,
            "ready",
            "将基于整书 QA 和章节样本生成逐章修订任务",
            Some(pipeline_result_value(&plan_req)?),
        ));
    }

    if creation_pipeline_step_enabled(req, CreationPipelineStep::RevisionRun) {
        if let Some(revision_req) = req.revision_run_request.as_ref() {
            stages.push(pipeline_preview_stage(
                CreationPipelineStep::RevisionRun,
                pipeline_revision_run_progress_weight(revision_req)?,
                "ready",
                "将使用请求中提供的修订任务直接执行逐章修订",
                Some(pipeline_result_value(revision_req)?),
            ));
        } else {
            stages.push(pipeline_preview_stage(
                CreationPipelineStep::RevisionRun,
                1,
                "deferred",
                "将使用本次修订计划阶段生成的 tasks；如果没有有效任务则自动跳过",
                None,
            ));
        }
    }

    if creation_pipeline_step_enabled(req, CreationPipelineStep::Export) {
        let export_query = effective_pipeline_export_query(novel, req)?;
        stages.push(pipeline_preview_stage(
            CreationPipelineStep::Export,
            1,
            "ready",
            "将按章节范围汇编导出章节内容",
            Some(pipeline_result_value(&export_query)?),
        ));
    }

    Ok(CreationPipelinePreviewResponse {
        novel_id: novel.id,
        start_chapter_index,
        end_chapter_index,
        continue_on_error: req.continue_on_error.unwrap_or(false),
        progress_total: estimate_creation_pipeline_total_steps(novel, req)?,
        stages,
    })
}

fn pipeline_preview_stage(
    step: CreationPipelineStep,
    progress_weight: i32,
    status: &str,
    message: impl Into<String>,
    request: Option<Value>,
) -> CreationPipelinePreviewStage {
    CreationPipelinePreviewStage {
        step,
        title: step.title(),
        progress_weight,
        status: status.to_string(),
        message: message.into(),
        request,
    }
}

fn pipeline_result_value<T: serde::Serialize>(result: &T) -> AppResult<Value> {
    serde_json::to_value(result)
        .map_err(|err| AppError::internal(format!("流水线阶段结果序列化失败: {err}")))
}

fn pipeline_stage_result(
    step: CreationPipelineStep,
    status: &str,
    message: impl Into<String>,
    result: Option<Value>,
) -> CreationPipelineStageResult {
    CreationPipelineStageResult {
        step,
        title: step.title(),
        status: status.to_string(),
        message: message.into(),
        result,
    }
}

fn pipeline_failed_stage_result(
    step: CreationPipelineStep,
    message: impl Into<String>,
) -> CreationPipelineStageResult {
    pipeline_stage_result(step, "failed", message, None)
}

fn cancelled_pipeline_response(
    novel_id: i32,
    completed_steps: u32,
    failed_steps: u32,
    stages: Vec<CreationPipelineStageResult>,
) -> CreationPipelineResponse {
    CreationPipelineResponse {
        novel_id,
        status: "cancelled".to_string(),
        completed_steps,
        failed_steps,
        stages,
    }
}

fn pipeline_batch_status(failed_steps: u32, continue_on_error: bool) -> &'static str {
    if failed_steps == 0 {
        "succeeded"
    } else if continue_on_error {
        "completed_with_errors"
    } else {
        "failed"
    }
}

fn pipeline_response_status(
    stages: &[CreationPipelineStageResult],
    continue_on_error: bool,
) -> &'static str {
    if stages.iter().any(|stage| stage.status == "cancelled") {
        return "cancelled";
    }
    let has_failed_stage = stages.iter().any(|stage| stage.status == "failed");
    let has_error_stage = stages
        .iter()
        .any(|stage| matches!(stage.status.as_str(), "failed" | "completed_with_errors"));
    if !has_error_stage {
        "succeeded"
    } else if continue_on_error || !has_failed_stage {
        "completed_with_errors"
    } else {
        "failed"
    }
}

fn preview_agent_job_resume(job: &AgentJobRow) -> AppResult<AgentJobResumePreviewResponse> {
    if !is_retryable_agent_job_status(&job.status) {
        return Ok(non_resumable_agent_job_preview(
            job,
            "任务尚未进入可续跑终态",
        ));
    }

    match job.job_type.as_str() {
        "creation_run" => preview_creation_run_resume(job),
        "chapter_batch" => preview_chapter_batch_resume(job),
        "revision_run" => preview_revision_run_resume(job),
        "full_pipeline" => preview_full_pipeline_resume(job),
        "novel_qa" | "revision_plan" => Ok(resumable_agent_job_preview(
            job,
            &job.job_type,
            &agent_job_resume_endpoint(job.novel_id, &job.job_type),
            Some(job.request_payload.clone()),
            Vec::new(),
            Vec::new(),
        )),
        _ => Ok(non_resumable_agent_job_preview(
            job,
            "未知任务类型，无法生成续跑预览",
        )),
    }
}

fn preview_creation_run_resume(job: &AgentJobRow) -> AppResult<AgentJobResumePreviewResponse> {
    let mut req = serde_json::from_value::<RunCreationRequest>(job.request_payload.clone())
        .map_err(|err| AppError::internal(format!("任务请求反序列化失败: {err}")))?;
    let stages = normalize_stages(req.stages.clone())?;
    let completed_stages = completed_creation_stages(job.result_payload.as_ref());
    let remaining_stages = stages
        .into_iter()
        .filter(|stage| {
            !completed_stages
                .iter()
                .any(|completed| completed == stage.as_str())
        })
        .collect::<Vec<_>>();
    if remaining_stages.is_empty() {
        return Ok(non_resumable_agent_job_preview_with_progress(
            job,
            "基础创作阶段已全部完成",
            completed_stages,
            Vec::new(),
        ));
    }

    req.stages = Some(remaining_stages);
    Ok(resumable_agent_job_preview(
        job,
        "creation_run",
        &agent_job_resume_endpoint(job.novel_id, "creation_run"),
        Some(pipeline_result_value(&req)?),
        completed_stages,
        Vec::new(),
    ))
}

fn preview_chapter_batch_resume(job: &AgentJobRow) -> AppResult<AgentJobResumePreviewResponse> {
    let mut req = serde_json::from_value::<RunChapterBatchRequest>(job.request_payload.clone())
        .map_err(|err| AppError::internal(format!("任务请求反序列化失败: {err}")))?;
    let required_steps = required_batch_step_names(&req);
    let completed_chapters =
        completed_chapters_from_payload(job.result_payload.as_ref(), &required_steps);
    let Some(next_chapter_index) = next_unfinished_chapter_index(
        req.start_chapter_index,
        req.end_chapter_index,
        &completed_chapters,
    ) else {
        return Ok(non_resumable_agent_job_preview_with_progress(
            job,
            "章节批处理范围已全部完成",
            Vec::new(),
            completed_chapters,
        ));
    };
    req.start_chapter_index = next_chapter_index;

    Ok(resumable_agent_job_preview(
        job,
        "chapter_batch",
        &agent_job_resume_endpoint(job.novel_id, "chapter_batch"),
        Some(pipeline_result_value(&req)?),
        Vec::new(),
        completed_chapters,
    ))
}

fn preview_revision_run_resume(job: &AgentJobRow) -> AppResult<AgentJobResumePreviewResponse> {
    let mut req =
        serde_json::from_value::<ExecuteNovelRevisionPlanRequest>(job.request_payload.clone())
            .map_err(|err| AppError::internal(format!("任务请求反序列化失败: {err}")))?;
    let required_steps = required_revision_run_step_names(&req);
    let completed_chapters =
        completed_chapters_from_payload(job.result_payload.as_ref(), &required_steps);
    req.tasks
        .retain(|task| !completed_chapters.contains(&task.chapter_index));
    if req.tasks.is_empty() {
        return Ok(non_resumable_agent_job_preview_with_progress(
            job,
            "整书修订任务已全部完成",
            Vec::new(),
            completed_chapters,
        ));
    }

    Ok(resumable_agent_job_preview(
        job,
        "revision_run",
        &agent_job_resume_endpoint(job.novel_id, "revision_run"),
        Some(pipeline_result_value(&req)?),
        Vec::new(),
        completed_chapters,
    ))
}

fn preview_full_pipeline_resume(job: &AgentJobRow) -> AppResult<AgentJobResumePreviewResponse> {
    let mut req = serde_json::from_value::<RunCreationPipelineRequest>(job.request_payload.clone())
        .map_err(|err| AppError::internal(format!("任务请求反序列化失败: {err}")))?;
    let Some(result_payload) = job.result_payload.as_ref() else {
        return Ok(resumable_agent_job_preview(
            job,
            "full_pipeline",
            &agent_job_resume_endpoint(job.novel_id, "full_pipeline"),
            Some(job.request_payload.clone()),
            Vec::new(),
            Vec::new(),
        ));
    };

    let mut completed_stages = Vec::new();
    let mut completed_chapters = Vec::new();
    let revision_run_originally_enabled =
        creation_pipeline_step_enabled(&req, CreationPipelineStep::RevisionRun);
    if let Some(stages) = result_payload.get("stages").and_then(Value::as_array) {
        for stage in stages {
            let Some(step) = stage.get("step").and_then(Value::as_str) else {
                continue;
            };
            let status = stage.get("status").and_then(Value::as_str).unwrap_or("");
            if is_completed_pipeline_stage_status(status) {
                completed_stages.push(step.to_string());
                disable_pipeline_step(&mut req, step);
            }
            if step == CreationPipelineStep::ChapterBatch.as_str() {
                if let Some((request, chapters)) =
                    effective_resume_chapter_batch_request(&req, stage)?
                {
                    completed_chapters.extend(chapters);
                    req.chapter_batch = Some(true);
                    req.chapter_batch_request = Some(request);
                }
            } else if step == CreationPipelineStep::RevisionPlan.as_str() {
                if is_completed_pipeline_stage_status(status) && revision_run_originally_enabled {
                    req.revision_run = Some(true);
                    if req.revision_run_request.is_none() {
                        if let Some(revision_req) =
                            revision_run_request_from_plan_stage(&req, stage)?
                        {
                            req.revision_run_request = Some(revision_req);
                        }
                    }
                }
            } else if step == CreationPipelineStep::RevisionRun.as_str() {
                if let Some((request, chapters)) =
                    effective_resume_revision_run_request(&req, stage)?
                {
                    completed_chapters.extend(chapters);
                    req.revision_run = Some(true);
                    req.revision_run_request = Some(request);
                }
            }
        }
    }
    completed_chapters.sort_unstable();
    completed_chapters.dedup();

    if creation_pipeline_steps(&req).is_empty() {
        return Ok(non_resumable_agent_job_preview_with_progress(
            job,
            "完整流水线阶段已全部完成",
            completed_stages,
            completed_chapters,
        ));
    }

    Ok(resumable_agent_job_preview(
        job,
        "full_pipeline",
        &agent_job_resume_endpoint(job.novel_id, "full_pipeline"),
        Some(pipeline_result_value(&req)?),
        completed_stages,
        completed_chapters,
    ))
}

fn completed_creation_stages(result_payload: Option<&Value>) -> Vec<String> {
    let Some(stages) = result_payload
        .and_then(|payload| payload.get("stages"))
        .and_then(Value::as_array)
    else {
        return Vec::new();
    };

    let mut completed = Vec::new();
    for stage in stages {
        let Some(stage_name) = stage.get("stage").and_then(Value::as_str) else {
            continue;
        };
        let status = stage.get("status").and_then(Value::as_str).unwrap_or("");
        if is_completed_creation_stage_status(status)
            && !completed.iter().any(|value| value == stage_name)
        {
            completed.push(stage_name.to_string());
        }
    }
    completed
}

fn is_completed_creation_stage_status(status: &str) -> bool {
    !matches!(status, "" | "failed" | "cancelled")
}

fn required_batch_step_names(req: &RunChapterBatchRequest) -> Vec<&'static str> {
    let mut steps = Vec::new();
    if req.draft.unwrap_or(true) {
        steps.push(BatchChapterStep::Draft.as_str());
    }
    if req.qa.unwrap_or(false) {
        steps.push(BatchChapterStep::Qa.as_str());
    }
    if req.state_update.unwrap_or(true) {
        steps.push(BatchChapterStep::StateUpdate.as_str());
    }
    if req.revise.unwrap_or(false) {
        steps.push(BatchChapterStep::Revise.as_str());
    }
    if req.state_update_after_revision.unwrap_or(false) {
        steps.push(BatchChapterStep::StateUpdateAfterRevision.as_str());
    }
    steps
}

fn required_revision_run_step_names(req: &ExecuteNovelRevisionPlanRequest) -> Vec<&'static str> {
    let mut steps = vec![BatchChapterStep::Revise.as_str()];
    if req.state_update_after_revision.unwrap_or(false) {
        steps.push(BatchChapterStep::StateUpdateAfterRevision.as_str());
    }
    steps
}

fn completed_chapters_from_payload(
    result_payload: Option<&Value>,
    required_steps: &[&str],
) -> Vec<i32> {
    if required_steps.is_empty() {
        return Vec::new();
    }
    let Some(chapters) = result_payload
        .and_then(|payload| payload.get("chapters"))
        .and_then(Value::as_array)
    else {
        return Vec::new();
    };

    let mut completed = Vec::new();
    for chapter in chapters {
        let Some(chapter_index) = chapter
            .get("chapter_index")
            .and_then(Value::as_i64)
            .and_then(|value| i32::try_from(value).ok())
        else {
            continue;
        };
        let Some(steps) = chapter.get("steps").and_then(Value::as_array) else {
            continue;
        };
        let succeeded_steps = steps
            .iter()
            .filter_map(|step| {
                let step_name = step.get("step").and_then(Value::as_str)?;
                let status = step.get("status").and_then(Value::as_str)?;
                (status == "succeeded").then_some(step_name)
            })
            .collect::<HashSet<_>>();
        if required_steps
            .iter()
            .all(|required| succeeded_steps.contains(required))
        {
            completed.push(chapter_index);
        }
    }
    completed.sort_unstable();
    completed.dedup();
    completed
}

fn next_unfinished_chapter_index(
    start_chapter_index: i32,
    end_chapter_index: i32,
    completed_chapters: &[i32],
) -> Option<i32> {
    (start_chapter_index..=end_chapter_index)
        .find(|chapter_index| !completed_chapters.contains(chapter_index))
}

fn is_completed_pipeline_stage_status(status: &str) -> bool {
    matches!(status, "succeeded" | "completed_with_errors" | "skipped")
}

fn disable_pipeline_step(req: &mut RunCreationPipelineRequest, step: &str) {
    match step {
        "creation_run" => req.creation_run = Some(false),
        "chapter_batch" => req.chapter_batch = Some(false),
        "novel_qa" => req.novel_qa = Some(false),
        "revision_plan" => req.revision_plan = Some(false),
        "revision_run" => req.revision_run = Some(false),
        "export" => req.export = Some(false),
        _ => {}
    }
}

fn effective_resume_chapter_batch_request(
    pipeline_req: &RunCreationPipelineRequest,
    stage: &Value,
) -> AppResult<Option<(RunChapterBatchRequest, Vec<i32>)>> {
    let Some(result_payload) = stage.get("result") else {
        return Ok(None);
    };
    let mut req = if let Some(req) = pipeline_req.chapter_batch_request.clone() {
        req
    } else {
        let Some(start_chapter_index) = result_payload
            .get("start_chapter_index")
            .and_then(Value::as_i64)
            .and_then(|value| i32::try_from(value).ok())
        else {
            return Ok(None);
        };
        let Some(end_chapter_index) = result_payload
            .get("end_chapter_index")
            .and_then(Value::as_i64)
            .and_then(|value| i32::try_from(value).ok())
        else {
            return Ok(None);
        };
        RunChapterBatchRequest {
            start_chapter_index,
            end_chapter_index,
            draft: Some(true),
            qa: Some(false),
            state_update: Some(true),
            revise: Some(false),
            state_update_after_revision: Some(false),
            continue_on_error: Some(pipeline_req.continue_on_error.unwrap_or(false)),
            overwrite: None,
            target_words: None,
            draft_extra_instructions: None,
            qa_focus: None,
            qa_extra_instructions: None,
            state_extra_instructions: None,
            revision_focus: None,
            revision_extra_instructions: None,
        }
    };
    if req.continue_on_error.is_none() {
        req.continue_on_error = Some(pipeline_req.continue_on_error.unwrap_or(false));
    }

    let required_steps = required_batch_step_names(&req);
    let completed_chapters = completed_chapters_from_payload(Some(result_payload), &required_steps);
    let Some(next_chapter_index) = next_unfinished_chapter_index(
        req.start_chapter_index,
        req.end_chapter_index,
        &completed_chapters,
    ) else {
        return Ok(None);
    };
    req.start_chapter_index = next_chapter_index;
    Ok(Some((req, completed_chapters)))
}

fn revision_run_request_from_plan_stage(
    pipeline_req: &RunCreationPipelineRequest,
    stage: &Value,
) -> AppResult<Option<ExecuteNovelRevisionPlanRequest>> {
    let Some(tasks_value) = stage.get("result").and_then(|result| result.get("tasks")) else {
        return Ok(None);
    };
    let tasks = serde_json::from_value::<Vec<NovelRevisionTask>>(tasks_value.clone())
        .map_err(|err| AppError::internal(format!("修订计划结果反序列化失败: {err}")))?;
    if tasks.is_empty() {
        return Ok(None);
    }
    group_revision_tasks_by_chapter(&tasks)?;
    Ok(Some(ExecuteNovelRevisionPlanRequest {
        tasks,
        continue_on_error: Some(pipeline_req.continue_on_error.unwrap_or(false)),
        state_update_after_revision: Some(true),
        target_words: None,
        revision_focus: None,
        revision_extra_instructions: None,
        state_extra_instructions: None,
    }))
}

fn effective_resume_revision_run_request(
    pipeline_req: &RunCreationPipelineRequest,
    stage: &Value,
) -> AppResult<Option<(ExecuteNovelRevisionPlanRequest, Vec<i32>)>> {
    let Some(result_payload) = stage.get("result") else {
        return Ok(None);
    };
    let Some(mut req) = pipeline_req.revision_run_request.clone() else {
        return Ok(None);
    };
    if req.continue_on_error.is_none() {
        req.continue_on_error = Some(pipeline_req.continue_on_error.unwrap_or(false));
    }

    let required_steps = required_revision_run_step_names(&req);
    let completed_chapters = completed_chapters_from_payload(Some(result_payload), &required_steps);
    req.tasks
        .retain(|task| !completed_chapters.contains(&task.chapter_index));
    if req.tasks.is_empty() {
        return Ok(None);
    }
    group_revision_tasks_by_chapter(&req.tasks)?;
    Ok(Some((req, completed_chapters)))
}

fn non_resumable_agent_job_preview(
    job: &AgentJobRow,
    reason: impl Into<String>,
) -> AgentJobResumePreviewResponse {
    non_resumable_agent_job_preview_with_progress(job, reason, Vec::new(), Vec::new())
}

fn non_resumable_agent_job_preview_with_progress(
    job: &AgentJobRow,
    reason: impl Into<String>,
    completed_stages: Vec<String>,
    completed_chapters: Vec<i32>,
) -> AgentJobResumePreviewResponse {
    AgentJobResumePreviewResponse {
        job_id: job.id,
        job_type: job.job_type.clone(),
        status: job.status.clone(),
        resumable: false,
        reason: Some(reason.into()),
        resume_job_type: None,
        resume_endpoint: None,
        request_payload: None,
        completed_stages,
        completed_chapters,
    }
}

fn resumable_agent_job_preview(
    job: &AgentJobRow,
    resume_job_type: &str,
    resume_endpoint: &str,
    request_payload: Option<Value>,
    completed_stages: Vec<String>,
    completed_chapters: Vec<i32>,
) -> AgentJobResumePreviewResponse {
    AgentJobResumePreviewResponse {
        job_id: job.id,
        job_type: job.job_type.clone(),
        status: job.status.clone(),
        resumable: true,
        reason: None,
        resume_job_type: Some(resume_job_type.to_string()),
        resume_endpoint: Some(resume_endpoint.to_string()),
        request_payload,
        completed_stages,
        completed_chapters,
    }
}

fn agent_job_resume_endpoint(novel_id: i32, job_type: &str) -> String {
    let suffix = match job_type {
        "creation_run" => "creation-run",
        "chapter_batch" => "chapter-batch",
        "novel_qa" => "novel-qa",
        "revision_plan" => "revision-plan",
        "revision_run" => "revision-run",
        "full_pipeline" => "full-pipeline",
        _ => job_type,
    };
    format!("/api/v1/novels/{novel_id}/agents/creation/jobs/{suffix}")
}

fn stream_error_agent_job_event(
    job_id: i32,
    after_event_id: i32,
    err: AppError,
) -> AgentJobEventResponse {
    AgentJobEventResponse {
        id: after_event_id,
        job_id,
        event_type: "stream_error".to_string(),
        payload: json!({
            "type": "stream_error",
            "message": err.to_string(),
        }),
        created_at: OffsetDateTime::now_utc(),
    }
}

fn next_agent_job_event_cursor(after_event_id: i32, events: &[AgentJobEventResponse]) -> i32 {
    events.last().map_or(after_event_id, |event| event.id)
}

fn cancellable_agent_job_target_status(status: &str) -> Option<&'static str> {
    match status {
        "queued" => Some("cancelled"),
        "running" => Some("cancel_requested"),
        _ => None,
    }
}

fn is_agent_job_cancel_requested_status(status: &str) -> bool {
    matches!(status, "cancel_requested" | "cancelled")
}

fn is_terminal_agent_job_status(status: &str) -> bool {
    matches!(
        status,
        "succeeded" | "completed_with_errors" | "failed" | "cancelled"
    )
}

fn is_retryable_agent_job_status(status: &str) -> bool {
    matches!(status, "failed" | "completed_with_errors" | "cancelled")
}

fn is_writing_agent_job_type(job_type: &str) -> bool {
    matches!(
        job_type,
        "creation_run" | "chapter_batch" | "revision_run" | "full_pipeline"
    )
}

fn active_writing_agent_job_message(active: &ActiveWritingAgentJobRow) -> String {
    format!(
        "当前小说已有写入型后台任务正在执行：{}#{}（{}），请等待完成或取消后重试",
        active.job_type, active.id, active.status
    )
}

fn recovered_agent_job_status(previous_status: &str) -> Option<&'static str> {
    match previous_status {
        "queued" | "running" => Some("failed"),
        "cancel_requested" => Some("cancelled"),
        _ => None,
    }
}

fn recovered_agent_job_event_type(status: &str) -> &'static str {
    if status == "cancelled" {
        "cancelled"
    } else {
        "error"
    }
}

fn recovered_agent_job_message(previous_status: &str) -> &'static str {
    if previous_status == "cancel_requested" {
        "服务重启时任务已处于取消请求状态，已标记为取消"
    } else {
        "服务重启导致后台任务中断，请重试"
    }
}

fn batch_event_type(event: &BatchChapterEvent) -> &'static str {
    match event {
        BatchChapterEvent::Started { .. } => "started",
        BatchChapterEvent::ChapterStarted { .. } => "chapter_started",
        BatchChapterEvent::StepFinished { .. } => "step_finished",
        BatchChapterEvent::ChapterFinished { .. } => "chapter_finished",
        BatchChapterEvent::Error { .. } => "error",
        BatchChapterEvent::Finished { .. } => "finished",
    }
}

fn pipeline_batch_event_type(
    _pipeline_step: CreationPipelineStep,
    event: &BatchChapterEvent,
) -> &'static str {
    match event {
        BatchChapterEvent::Started { .. } => "stage_batch_started",
        BatchChapterEvent::Finished { .. } => "stage_batch_finished",
        _ => batch_event_type(event),
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ExportFormat {
    Markdown,
    PlainText,
}

impl ExportFormat {
    fn as_str(self) -> &'static str {
        match self {
            Self::Markdown => "markdown",
            Self::PlainText => "plain_text",
        }
    }
}

fn normalize_export_format(format: Option<&str>) -> AppResult<ExportFormat> {
    let format = format
        .and_then(clean_str)
        .unwrap_or("markdown")
        .to_ascii_lowercase();
    match format.as_str() {
        "markdown" | "md" => Ok(ExportFormat::Markdown),
        "plain_text" | "text" | "txt" => Ok(ExportFormat::PlainText),
        _ => Err(AppError::bad_request(
            "导出格式只支持 markdown 或 plain_text",
        )),
    }
}

fn normalize_foreshadowing_status(status: Option<&str>) -> Option<&'static str> {
    let status = status.and_then(clean_str)?;
    let normalized = status.to_ascii_lowercase().replace([' ', '-'], "_");
    match normalized.as_str() {
        "planted" => Some("planted"),
        "pending" => Some("pending"),
        "paid_off" | "paidoff" | "resolved" => Some("paid_off"),
        "abandoned" => Some("abandoned"),
        _ => None,
    }
}

fn format_exported_novel(
    novel: &Novel,
    chapters: &[Chapter],
    format: ExportFormat,
    include_metadata: bool,
) -> String {
    match format {
        ExportFormat::Markdown => format_markdown_export(novel, chapters, include_metadata),
        ExportFormat::PlainText => format_plain_text_export(novel, chapters, include_metadata),
    }
}

fn format_markdown_export(novel: &Novel, chapters: &[Chapter], include_metadata: bool) -> String {
    let mut content = format!("# {}\n\n", novel.name);
    if let Some(description) = novel.description.as_deref().and_then(clean_str) {
        content.push_str(description);
        content.push_str("\n\n");
    }

    for chapter in chapters {
        content.push_str(&format!("## {}\n\n", chapter_export_title(chapter)));
        if include_metadata {
            content.push_str(&format_markdown_chapter_metadata(chapter));
            content.push_str("\n\n");
        }
        if let Some(main_text) = chapter.main_text.as_deref().and_then(clean_str) {
            content.push_str(main_text);
        }
        content.push_str("\n\n");
    }

    content.trim_end().to_string()
}

fn format_plain_text_export(novel: &Novel, chapters: &[Chapter], include_metadata: bool) -> String {
    let mut content = format!("{}\n\n", novel.name);
    if let Some(description) = novel.description.as_deref().and_then(clean_str) {
        content.push_str(description);
        content.push_str("\n\n");
    }

    for chapter in chapters {
        content.push_str(&chapter_export_title(chapter));
        content.push_str("\n\n");
        if include_metadata {
            content.push_str(&format_plain_text_chapter_metadata(chapter));
            content.push_str("\n\n");
        }
        if let Some(main_text) = chapter.main_text.as_deref().and_then(clean_str) {
            content.push_str(main_text);
        }
        content.push_str("\n\n");
    }

    content.trim_end().to_string()
}

fn chapter_export_title(chapter: &Chapter) -> String {
    match chapter.title.as_deref().and_then(clean_str) {
        Some(title) => format!("第 {} 章 {}", chapter.chapter_index, title),
        None => format!("第 {} 章", chapter.chapter_index),
    }
}

fn format_markdown_chapter_metadata(chapter: &Chapter) -> String {
    let mut lines = vec![format!(
        "> 状态：{} | 字数：{} | 版本：{}",
        chapter.status, chapter.word_count, chapter.version
    )];
    if let Some(summary) = chapter.summary.as_deref().and_then(clean_str) {
        lines.push(format!("> 摘要：{}", compact_single_line(summary)));
    }
    lines.join("\n")
}

fn format_plain_text_chapter_metadata(chapter: &Chapter) -> String {
    let mut lines = vec![
        format!("状态：{}", chapter.status),
        format!("字数：{}", chapter.word_count),
        format!("版本：{}", chapter.version),
    ];
    if let Some(summary) = chapter.summary.as_deref().and_then(clean_str) {
        lines.push(format!("摘要：{}", compact_single_line(summary)));
    }
    lines.join("\n")
}

fn compact_single_line(value: &str) -> String {
    value.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn clean_opt(value: Option<&str>) -> Option<&str> {
    value.and_then(clean_str)
}

fn clean_str(value: &str) -> Option<&str> {
    let value = value.trim();
    if value.is_empty() { None } else { Some(value) }
}

fn record(kind: &str, id: i32, name: Option<String>, action: &str) -> AgentRecord {
    AgentRecord {
        kind: kind.to_string(),
        id,
        name,
        action: action.to_string(),
    }
}

fn stage_result(
    stage: CreationStage,
    status: impl Into<String>,
    summary: impl Into<String>,
    records: Vec<AgentRecord>,
) -> AgentStageResult {
    AgentStageResult {
        stage,
        status: status.into(),
        summary: summary.into(),
        records,
    }
}

fn build_bootstrap_prompt(
    context: &StoryContext,
    stages: &[CreationStage],
    chapter_count: i32,
    extra_instructions: Option<String>,
) -> String {
    let stage_names = stages
        .iter()
        .map(|stage| stage.as_str())
        .collect::<Vec<_>>()
        .join(", ");
    format!(
        r#"请基于当前小说资料生成 AI 小说创作包。

目标阶段：{stage_names}
目标章节数：{chapter_count}
额外要求：{extra}

当前小说：
- 名称：{name}
- 简介：{description}
- 题材：{genre}
- 主题：{topic}
- 世界观：{worldview}
- 总纲：{outline}
- 写作配置：{writing_config}
- 蓝图：{blueprint}

已有设定：
{world_settings}

已有势力：
{forces}

已有角色：
{characters}

已有地点：
{locations}

已有物品：
{items}

已有章节纲：
{outlines}

请只返回 JSON，结构必须完全符合：
{{
  "novel": {{
    "name": "书名",
    "description": "作品简介",
    "genre": "题材",
    "topic": "主题",
    "worldview": "世界观概述",
    "outline": "全书总纲",
    "total_chapters": 章节数
  }},
  "world_settings": [
    {{"category": "体系/历史/地理/规则/文化", "name": "设定名", "content": "设定内容"}}
  ],
  "forces": [
    {{"name": "势力名", "description": "描述", "ideology": "理念", "attitude": "对主角态度", "position": "定位", "leader_name": "首领角色名"}}
  ],
  "characters": [
    {{"name": "角色名", "gender": "性别", "age": 18, "identity": "身份", "nickname": "别名", "personality": "性格", "appearance": "外貌", "background": "背景", "goal": "目标", "secret": "秘密", "ability": "能力", "level": "等级", "force_name": "势力名", "attitude_to_protagonist": "态度", "position": "主角/反派/配角", "is_protagonist": false, "is_important": true}}
  ],
  "relationships": [
    {{"character_name": "角色A", "related_character_name": "角色B", "relation_type": "关系", "description": "关系描述", "intimacy": 0}}
  ],
  "locations": [
    {{"name": "地点名", "parent_name": "上级地点名", "description": "地点描述", "faction_name": "归属势力名"}}
  ],
  "items": [
    {{"name": "物品名", "category": "类别", "rarity": "稀有度", "description": "描述", "origin": "来源", "ability": "功能", "usage_rule": "规则", "side_effect": "副作用", "owner_character_name": "持有角色名", "owner_force_name": "所属势力名", "location_name": "所在地点名", "status": "idle", "level": "等级", "is_plot_item": true, "notes": "备注"}}
  ],
  "outlines": [
    {{"chapter_index": 1, "title": "章节标题", "summary": "章节大纲", "goal": "目标", "conflict": "冲突", "turning_point": "转折", "result": "结果", "foreshadowing": "伏笔摘要"}}
  ],
  "plot_points": [
    {{"title": "剧情点", "type": "主线/支线/反转/高潮", "content": "内容", "status": "planned", "chapter_index": 1, "related_character_name": "相关角色"}}
  ],
  "foreshadowings": [
    {{"title": "伏笔", "content": "投放内容", "category": "类别", "importance": "medium", "source_chapter_index": 1, "expected_payoff": "预期回收", "payoff_chapter_index": 10, "status": "planted", "related_character_name": "相关角色", "related_item_name": "相关物品", "notes": "备注"}}
  ]
}}

生成规则：
- 若目标阶段未包含某类数据，该数组可以为空。
- 人名、势力名、地点名、物品名必须前后一致，引用必须使用同名。
- 章节纲必须覆盖第 1 章到第 {chapter_count} 章。
- 内容要可直接入库，不要使用占位符。"#,
        extra = extra_instructions
            .as_deref()
            .and_then(clean_str)
            .unwrap_or("无"),
        name = context.novel.name,
        description = context.novel.description.as_deref().unwrap_or("未设定"),
        genre = context.novel.genre.as_deref().unwrap_or("未设定"),
        topic = context.novel.topic.as_deref().unwrap_or("未设定"),
        worldview = context.novel.worldview.as_deref().unwrap_or("未设定"),
        outline = context.novel.outline.as_deref().unwrap_or("未设定"),
        writing_config = format_writing_config(context.writing_config.as_ref()),
        blueprint = context.blueprint.as_deref().unwrap_or("未生成"),
        world_settings = join_lines(&context.world_settings),
        forces = join_lines(&context.forces),
        characters = join_lines(&context.characters),
        locations = join_lines(&context.locations),
        items = join_lines(&context.items),
        outlines = join_lines(&context.outlines),
    )
}

fn build_chapter_prompt(
    context: &StoryContext,
    chapter_index: i32,
    target_words: i32,
    extra_instructions: Option<String>,
) -> String {
    let outline = context.current_outline.as_ref();
    format!(
        r#"请生成第 {chapter_index} 章正文。

目标字数：约 {target_words} 字
额外要求：{extra}

小说资料：
- 名称：{name}
- 题材：{genre}
- 主题：{topic}
- 世界观：{worldview}
- 总纲：{novel_outline}
- 写作配置：{writing_config}
- 蓝图：{blueprint}

当前章节纲：
- 标题：{chapter_title}
- 大纲：{chapter_summary}
- 目标：{chapter_goal}
- 冲突：{chapter_conflict}
- 转折：{chapter_turning_point}
- 结果：{chapter_result}
- 伏笔：{chapter_foreshadowing}

上一章摘要：
{previous_chapter}

人物：
{characters}

设定：
{world_settings}

地点：
{locations}

物品：
{items}

剧情点：
{plot_points}

伏笔计划：
{foreshadowings}

请只返回 JSON：
{{
  "title": "章节标题",
  "summary": "本章摘要",
  "main_text": "完整章节正文"
}}

要求：
- 正文必须自然承接前文和章节纲。
- 保持人物目标、能力限制、物品状态和伏笔一致。
- 不要输出章节之外的解释。"#,
        extra = extra_instructions
            .as_deref()
            .and_then(clean_str)
            .unwrap_or("无"),
        name = context.novel.name,
        genre = context.novel.genre.as_deref().unwrap_or("未设定"),
        topic = context.novel.topic.as_deref().unwrap_or("未设定"),
        worldview = context.novel.worldview.as_deref().unwrap_or("未设定"),
        novel_outline = context.novel.outline.as_deref().unwrap_or("未设定"),
        writing_config = format_writing_config(context.writing_config.as_ref()),
        blueprint = context.blueprint.as_deref().unwrap_or("未生成"),
        chapter_title = outline
            .and_then(|value| value.title.as_deref())
            .unwrap_or("未设定"),
        chapter_summary = outline
            .and_then(|value| value.summary.as_deref())
            .unwrap_or("未设定"),
        chapter_goal = outline
            .and_then(|value| value.goal.as_deref())
            .unwrap_or("未设定"),
        chapter_conflict = outline
            .and_then(|value| value.conflict.as_deref())
            .unwrap_or("未设定"),
        chapter_turning_point = outline
            .and_then(|value| value.turning_point.as_deref())
            .unwrap_or("未设定"),
        chapter_result = outline
            .and_then(|value| value.result.as_deref())
            .unwrap_or("未设定"),
        chapter_foreshadowing = outline
            .and_then(|value| value.foreshadowing.as_deref())
            .unwrap_or("未设定"),
        previous_chapter = context.previous_chapter.as_deref().unwrap_or("无"),
        characters = join_lines(&context.characters),
        world_settings = join_lines(&context.world_settings),
        locations = join_lines(&context.locations),
        items = join_lines(&context.items),
        plot_points = join_lines(&context.plot_points),
        foreshadowings = join_lines(&context.foreshadowings),
    )
}

fn build_state_update_prompt(
    context: &StoryContext,
    chapter: &Chapter,
    main_text: &str,
    extra_instructions: Option<String>,
) -> String {
    format!(
        r#"请从第 {chapter_index} 章正文中抽取需要回写到 story bible 的状态变化。

额外要求：{extra}

小说资料：
- 名称：{name}
- 题材：{genre}
- 总纲：{novel_outline}

现有人物：
{characters}

现有物品：
{items}

现有剧情点：
{plot_points}

现有伏笔：
{foreshadowings}

章节标题：{chapter_title}
章节正文：
{main_text}

请只返回 JSON：
{{
  "chapter_summary": "本章事实摘要，写给后续章节上下文使用",
  "character_updates": [
    {{"name": "角色名", "personality": "新表现", "goal": "当前目标", "secret": "新增秘密", "ability": "能力变化", "level": "等级变化", "force_name": "势力名", "attitude_to_protagonist": "态度变化", "position": "定位", "is_important": true}}
  ],
  "relationship_updates": [
    {{"character_name": "角色A", "related_character_name": "角色B", "relation_type": "敌人/盟友/师徒/亲属", "description": "本章关系变化", "intimacy": 10}}
  ],
  "item_updates": [
    {{"name": "物品名", "description": "状态描述", "owner_character_name": "当前持有人", "owner_force_name": "当前所属势力", "location_name": "当前地点", "status": "idle/equipped/used/lost/consumed/destroyed", "is_plot_item": true, "notes": "变化说明"}}
  ],
  "plot_point_updates": [
    {{"title": "剧情点标题", "type": "主线/支线/反转/高潮", "content": "本章推进情况", "status": "planned/used/resolved", "chapter_index": {chapter_index}, "related_character_name": "相关角色"}}
  ],
  "foreshadowing_updates": [
    {{"title": "伏笔标题", "content": "投放或回收内容", "category": "线索/物品/人物/设定", "importance": "low/medium/high", "source_chapter_index": {chapter_index}, "expected_payoff": "预期回收", "payoff_chapter_index": null, "actual_payoff_text": null, "status": "planted/paid_off", "related_character_name": "相关角色", "related_item_name": "相关物品", "notes": "说明"}}
  ]
}}

规则：
- 只输出正文中已经发生或明确投放的变化，不要发明正文没有支持的新事实。
- 引用已有人物、物品、剧情点、伏笔时尽量使用原名称。
- 如果没有某类变化，返回空数组。
- 若伏笔在本章回收，填写 actual_payoff_text，status 用 paid_off。"#,
        chapter_index = chapter.chapter_index,
        extra = extra_instructions
            .as_deref()
            .and_then(clean_str)
            .unwrap_or("无"),
        name = context.novel.name,
        genre = context.novel.genre.as_deref().unwrap_or("未设定"),
        novel_outline = context.novel.outline.as_deref().unwrap_or("未设定"),
        characters = join_lines(&context.characters),
        items = join_lines(&context.items),
        plot_points = join_lines(&context.plot_points),
        foreshadowings = join_lines(&context.foreshadowings),
        chapter_title = chapter.title.as_deref().unwrap_or("未命名"),
        main_text = main_text,
    )
}

fn build_chapter_qa_prompt(
    context: &StoryContext,
    chapter: &Chapter,
    main_text: &str,
    focus: Option<Vec<String>>,
    extra_instructions: Option<String>,
) -> String {
    let outline = context.current_outline.as_ref();
    let focus = focus
        .unwrap_or_else(|| {
            vec![
                "连续性".to_string(),
                "人物动机".to_string(),
                "物品状态".to_string(),
                "剧情点推进".to_string(),
                "伏笔投放与回收".to_string(),
                "文风一致性".to_string(),
                "节奏与可读性".to_string(),
            ]
        })
        .into_iter()
        .filter_map(|item| clean_str(&item).map(str::to_string))
        .collect::<Vec<_>>()
        .join("、");

    format!(
        r#"请对第 {chapter_index} 章正文进行 QA 和一致性检查。

检查重点：{focus}
额外要求：{extra}

小说资料：
- 名称：{name}
- 题材：{genre}
- 主题：{topic}
- 世界观：{worldview}
- 写作配置：{writing_config}

当前章节纲：
- 标题：{chapter_title}
- 大纲：{chapter_summary}
- 目标：{chapter_goal}
- 冲突：{chapter_conflict}
- 转折：{chapter_turning_point}
- 结果：{chapter_result}
- 伏笔：{chapter_foreshadowing}

上一章摘要：
{previous_chapter}

人物：
{characters}

设定：
{world_settings}

物品：
{items}

剧情点：
{plot_points}

伏笔计划：
{foreshadowings}

待检查正文：
{main_text}

请只返回 JSON：
{{
  "overall_score": 85,
  "summary": "整体 QA 结论",
  "issues": [
    {{
      "category": "continuity/motivation/item_state/plot/foreshadowing/style/pacing",
      "severity": "info/minor/major/critical",
      "message": "问题说明",
      "evidence": "正文片段或与设定冲突的依据",
      "suggestion": "可执行修改建议"
    }}
  ],
  "suggestions": ["全局修订建议"]
}}

规则：
- 只指出正文或上下文可支持的问题，不要臆造未提供的设定。
- 若没有明显问题，issues 返回空数组，overall_score 应不低于 85。
- critical 表示会破坏主线、人物核心动机、关键物品状态或伏笔回收；major 表示需要修订但不阻断阅读；minor/info 表示局部优化。
- evidence 应尽量引用正文片段或具体设定名。
- 不要输出 JSON 之外的解释。"#,
        chapter_index = chapter.chapter_index,
        focus = if focus.is_empty() {
            "综合 QA".to_string()
        } else {
            focus
        },
        extra = extra_instructions
            .as_deref()
            .and_then(clean_str)
            .unwrap_or("无"),
        name = context.novel.name,
        genre = context.novel.genre.as_deref().unwrap_or("未设定"),
        topic = context.novel.topic.as_deref().unwrap_or("未设定"),
        worldview = context.novel.worldview.as_deref().unwrap_or("未设定"),
        writing_config = format_writing_config(context.writing_config.as_ref()),
        chapter_title = outline
            .and_then(|value| value.title.as_deref())
            .or(chapter.title.as_deref())
            .unwrap_or("未设定"),
        chapter_summary = outline
            .and_then(|value| value.summary.as_deref())
            .or(chapter.summary.as_deref())
            .unwrap_or("未设定"),
        chapter_goal = outline
            .and_then(|value| value.goal.as_deref())
            .unwrap_or("未设定"),
        chapter_conflict = outline
            .and_then(|value| value.conflict.as_deref())
            .unwrap_or("未设定"),
        chapter_turning_point = outline
            .and_then(|value| value.turning_point.as_deref())
            .unwrap_or("未设定"),
        chapter_result = outline
            .and_then(|value| value.result.as_deref())
            .unwrap_or("未设定"),
        chapter_foreshadowing = outline
            .and_then(|value| value.foreshadowing.as_deref())
            .unwrap_or("未设定"),
        previous_chapter = context.previous_chapter.as_deref().unwrap_or("无"),
        characters = join_lines(&context.characters),
        world_settings = join_lines(&context.world_settings),
        items = join_lines(&context.items),
        plot_points = join_lines(&context.plot_points),
        foreshadowings = join_lines(&context.foreshadowings),
        main_text = main_text,
    )
}

fn build_novel_qa_prompt(
    context: &StoryContext,
    chapters: &[Chapter],
    req: &QaNovelRequest,
) -> String {
    let focus = req
        .focus
        .clone()
        .unwrap_or_else(|| {
            vec![
                "跨章节连续性".to_string(),
                "人物动机和成长线".to_string(),
                "物品状态和归属".to_string(),
                "剧情点推进".to_string(),
                "伏笔投放与回收".to_string(),
                "时间线和因果".to_string(),
                "文风一致性".to_string(),
                "节奏和重复信息".to_string(),
            ]
        })
        .into_iter()
        .filter_map(|item| clean_str(&item).map(str::to_string))
        .collect::<Vec<_>>()
        .join("、");
    let chapter_scope = match (chapters.first(), chapters.last()) {
        (Some(first), Some(last)) if first.chapter_index == last.chapter_index => {
            format!("第 {} 章", first.chapter_index)
        }
        (Some(first), Some(last)) => {
            format!(
                "第 {} 章到第 {} 章",
                first.chapter_index, last.chapter_index
            )
        }
        _ => "无章节".to_string(),
    };

    format!(
        r#"请对当前小说进行整书级 QA 和一致性审校。

检查范围：{chapter_scope}
检查重点：{focus}
额外要求：{extra}

小说资料：
- 名称：{name}
- 简介：{description}
- 题材：{genre}
- 主题：{topic}
- 世界观：{worldview}
- 总纲：{novel_outline}
- 写作配置：{writing_config}
- 蓝图：{blueprint}

世界设定：
{world_settings}

人物：
{characters}

地点：
{locations}

物品：
{items}

剧情点：
{plot_points}

伏笔：
{foreshadowings}

章节样本：
{chapter_snapshots}

请只返回 JSON：
{{
  "overall_score": 85,
  "summary": "整书 QA 结论，概括主要风险和整体可读性",
  "issues": [
    {{
      "category": "continuity/motivation/item_state/plot/foreshadowing/timeline/style/pacing",
      "severity": "info/minor/major/critical",
      "message": "问题说明",
      "chapter_index": 1,
      "related_entity": "相关人物、物品、剧情点或伏笔名称",
      "evidence": "章节或设定中的依据",
      "suggestion": "可执行修改建议"
    }}
  ],
  "suggestions": ["整书层面的修订建议"]
}}

规则：
- 只指出章节样本和 story bible 可支持的问题，不要臆造未提供的设定。
- 如果问题跨多章，chapter_index 可填最先出现问题的章节；无法定位则填 null。
- critical 表示会破坏主线、核心动机、关键物品状态或伏笔回收；major 表示需要修订但不阻断阅读；minor/info 表示局部优化。
- 如果没有明显问题，issues 返回空数组，overall_score 应不低于 85。
- 不要输出 JSON 之外的解释。"#,
        chapter_scope = chapter_scope,
        focus = if focus.is_empty() {
            "综合整书 QA".to_string()
        } else {
            focus
        },
        extra = req
            .extra_instructions
            .as_deref()
            .and_then(clean_str)
            .unwrap_or("无"),
        name = context.novel.name,
        description = context.novel.description.as_deref().unwrap_or("未设定"),
        genre = context.novel.genre.as_deref().unwrap_or("未设定"),
        topic = context.novel.topic.as_deref().unwrap_or("未设定"),
        worldview = context.novel.worldview.as_deref().unwrap_or("未设定"),
        novel_outline = context.novel.outline.as_deref().unwrap_or("未设定"),
        writing_config = format_writing_config(context.writing_config.as_ref()),
        blueprint = context.blueprint.as_deref().unwrap_or("未生成"),
        world_settings = join_lines(&context.world_settings),
        characters = join_lines(&context.characters),
        locations = join_lines(&context.locations),
        items = join_lines(&context.items),
        plot_points = join_lines(&context.plot_points),
        foreshadowings = join_lines(&context.foreshadowings),
        chapter_snapshots = format_novel_qa_chapters(chapters),
    )
}

fn build_novel_revision_plan_prompt(
    context: &StoryContext,
    chapters: &[Chapter],
    req: &PlanNovelRevisionRequest,
) -> String {
    let focus = req
        .focus
        .clone()
        .unwrap_or_else(|| {
            vec![
                "连续性修订".to_string(),
                "人物动机补强".to_string(),
                "物品状态校正".to_string(),
                "剧情点推进".to_string(),
                "伏笔回收".to_string(),
                "时间线和因果".to_string(),
                "节奏压缩".to_string(),
                "文风统一".to_string(),
            ]
        })
        .into_iter()
        .filter_map(|item| clean_str(&item).map(str::to_string))
        .collect::<Vec<_>>()
        .join("、");
    let chapter_scope = match (chapters.first(), chapters.last()) {
        (Some(first), Some(last)) if first.chapter_index == last.chapter_index => {
            format!("第 {} 章", first.chapter_index)
        }
        (Some(first), Some(last)) => {
            format!(
                "第 {} 章到第 {} 章",
                first.chapter_index, last.chapter_index
            )
        }
        _ => "无章节".to_string(),
    };

    format!(
        r#"请基于整书 QA、story bible 和章节样本，生成逐章修订任务计划。

范围：{chapter_scope}
修订重点：{focus}
额外要求：{extra}

重要：本步骤只生成可审阅的修订任务，不要直接改写正文。

小说资料：
- 名称：{name}
- 简介：{description}
- 题材：{genre}
- 主题：{topic}
- 世界观：{worldview}
- 总纲：{novel_outline}
- 写作配置：{writing_config}
- 蓝图：{blueprint}

世界设定：
{world_settings}

人物：
{characters}

地点：
{locations}

物品：
{items}

剧情点：
{plot_points}

伏笔：
{foreshadowings}

已知 QA 结果：
{qa_context}

章节样本：
{chapter_snapshots}

请只返回 JSON：
{{
  "summary": "修订计划总体摘要，说明主要修订方向和优先级",
  "tasks": [
    {{
      "chapter_index": 1,
      "priority": "low/medium/high/critical",
      "category": "continuity/motivation/item_state/plot/foreshadowing/timeline/style/pacing/structure",
      "problem": "需要修订的具体问题",
      "revision_goal": "本章修订后应达到的目标",
      "constraints": ["必须保留的事实、伏笔、语气或情节边界"],
      "depends_on_chapters": [1, 2]
    }}
  ]
}}

规则：
- 只为范围内的章节输出任务，chapter_index 必须对应章节样本。
- 每个任务必须能直接交给章节修订接口使用，problem 和 revision_goal 要具体、可执行。
- critical 表示必须先修，否则会破坏主线、核心动机、关键物品状态或伏笔回收；high 表示影响明显；medium/low 表示局部优化。
- depends_on_chapters 只填写该修订依赖或会影响的其他章节序号；没有依赖则返回空数组。
- 如果某章没有必要修订，不要为了凑数输出任务。
- 不要输出 JSON 之外的解释。"#,
        chapter_scope = chapter_scope,
        focus = if focus.is_empty() {
            "综合整书修订".to_string()
        } else {
            focus
        },
        extra = req
            .extra_instructions
            .as_deref()
            .and_then(clean_str)
            .unwrap_or("无"),
        name = context.novel.name,
        description = context.novel.description.as_deref().unwrap_or("未设定"),
        genre = context.novel.genre.as_deref().unwrap_or("未设定"),
        topic = context.novel.topic.as_deref().unwrap_or("未设定"),
        worldview = context.novel.worldview.as_deref().unwrap_or("未设定"),
        novel_outline = context.novel.outline.as_deref().unwrap_or("未设定"),
        writing_config = format_writing_config(context.writing_config.as_ref()),
        blueprint = context.blueprint.as_deref().unwrap_or("未生成"),
        world_settings = join_lines(&context.world_settings),
        characters = join_lines(&context.characters),
        locations = join_lines(&context.locations),
        items = join_lines(&context.items),
        plot_points = join_lines(&context.plot_points),
        foreshadowings = join_lines(&context.foreshadowings),
        qa_context = format_revision_qa_context(req),
        chapter_snapshots = format_novel_qa_chapters(chapters),
    )
}

fn build_revision_prompt(
    context: &StoryContext,
    chapter: &Chapter,
    main_text: &str,
    target_words: i32,
    focus: Option<Vec<String>>,
    extra_instructions: Option<String>,
) -> String {
    let outline = context.current_outline.as_ref();
    let focus = focus
        .unwrap_or_else(|| {
            vec![
                "连续性".to_string(),
                "人物动机".to_string(),
                "节奏".to_string(),
                "文风一致性".to_string(),
                "伏笔一致性".to_string(),
            ]
        })
        .into_iter()
        .filter_map(|item| clean_str(&item).map(str::to_string))
        .collect::<Vec<_>>()
        .join("、");

    format!(
        r#"请修订第 {chapter_index} 章正文。

修订重点：{focus}
目标字数：约 {target_words} 字
额外要求：{extra}

小说资料：
- 名称：{name}
- 题材：{genre}
- 主题：{topic}
- 世界观：{worldview}
- 写作配置：{writing_config}

当前章节纲：
- 标题：{chapter_title}
- 大纲：{chapter_summary}
- 目标：{chapter_goal}
- 冲突：{chapter_conflict}
- 转折：{chapter_turning_point}
- 结果：{chapter_result}
- 伏笔：{chapter_foreshadowing}

人物：
{characters}

设定：
{world_settings}

剧情点：
{plot_points}

伏笔计划：
{foreshadowings}

原正文：
{main_text}

请只返回 JSON：
{{
  "title": "修订后的章节标题",
  "summary": "修订后的章节摘要",
  "main_text": "修订后的完整章节正文",
  "change_note": "说明修订了哪些问题"
}}

要求：
- 保留原章节核心事件，不要把剧情改成另一章。
- 修复逻辑、节奏、措辞、连续性和伏笔一致性问题。
- 不要输出 JSON 之外的解释。"#,
        chapter_index = chapter.chapter_index,
        focus = if focus.is_empty() {
            "综合审校".to_string()
        } else {
            focus
        },
        target_words = target_words,
        extra = extra_instructions
            .as_deref()
            .and_then(clean_str)
            .unwrap_or("无"),
        name = context.novel.name,
        genre = context.novel.genre.as_deref().unwrap_or("未设定"),
        topic = context.novel.topic.as_deref().unwrap_or("未设定"),
        worldview = context.novel.worldview.as_deref().unwrap_or("未设定"),
        writing_config = format_writing_config(context.writing_config.as_ref()),
        chapter_title = outline
            .and_then(|value| value.title.as_deref())
            .or(chapter.title.as_deref())
            .unwrap_or("未设定"),
        chapter_summary = outline
            .and_then(|value| value.summary.as_deref())
            .or(chapter.summary.as_deref())
            .unwrap_or("未设定"),
        chapter_goal = outline
            .and_then(|value| value.goal.as_deref())
            .unwrap_or("未设定"),
        chapter_conflict = outline
            .and_then(|value| value.conflict.as_deref())
            .unwrap_or("未设定"),
        chapter_turning_point = outline
            .and_then(|value| value.turning_point.as_deref())
            .unwrap_or("未设定"),
        chapter_result = outline
            .and_then(|value| value.result.as_deref())
            .unwrap_or("未设定"),
        chapter_foreshadowing = outline
            .and_then(|value| value.foreshadowing.as_deref())
            .unwrap_or("未设定"),
        characters = join_lines(&context.characters),
        world_settings = join_lines(&context.world_settings),
        plot_points = join_lines(&context.plot_points),
        foreshadowings = join_lines(&context.foreshadowings),
        main_text = main_text,
    )
}

fn format_writing_config(config: Option<&WritingConfig>) -> String {
    match config {
        Some(config) => format!(
            "language={}, style={}, tense={}, perspective={}, target_words={}",
            config.language,
            config.style.as_deref().unwrap_or("未设定"),
            config.tense.as_deref().unwrap_or("未设定"),
            config.perspective.as_deref().unwrap_or("未设定"),
            config.target_words_per_chapter
        ),
        None => "未设定".to_string(),
    }
}

fn format_novel_qa_chapters(chapters: &[Chapter]) -> String {
    if chapters.is_empty() {
        return "无".to_string();
    }

    chapters
        .iter()
        .map(|chapter| {
            let title = chapter.title.as_deref().and_then(clean_str).unwrap_or("未命名");
            let summary = chapter
                .summary
                .as_deref()
                .and_then(clean_str)
                .unwrap_or("未生成摘要");
            let main_text = chapter
                .main_text
                .as_deref()
                .and_then(clean_str)
                .unwrap_or("");
            format!(
                "第 {index} 章 {title}\n状态：{status}，字数：{word_count}\n摘要：{summary}\n正文摘录：{excerpt}",
                index = chapter.chapter_index,
                title = title,
                status = chapter.status,
                word_count = chapter.word_count,
                summary = summary,
                excerpt = bounded_text_excerpt(main_text, 700),
            )
        })
        .collect::<Vec<_>>()
        .join("\n\n")
}

fn format_revision_qa_context(req: &PlanNovelRevisionRequest) -> String {
    let mut sections = Vec::new();

    if let Some(summary) = req.qa_summary.as_deref().and_then(clean_str) {
        sections.push(format!("QA 摘要：{}", compact_single_line(summary)));
    }

    if let Some(issues) = req.qa_issues.as_ref() {
        let issue_lines = issues
            .iter()
            .filter_map(|issue| {
                let message = clean_str(&issue.message)?;
                let chapter = issue
                    .chapter_index
                    .map(|index| format!("第 {index} 章"))
                    .unwrap_or_else(|| "全局".to_string());
                let mut line = format!(
                    "- [{severity}/{category}] {chapter}: {message}",
                    severity = issue.severity,
                    category = issue.category,
                    chapter = chapter,
                    message = compact_single_line(message),
                );
                if let Some(entity) = issue.related_entity.as_deref().and_then(clean_str) {
                    line.push_str(&format!("；相关：{}", compact_single_line(entity)));
                }
                if let Some(evidence) = issue.evidence.as_deref().and_then(clean_str) {
                    line.push_str(&format!(
                        "；依据：{}",
                        bounded_text_excerpt(&compact_single_line(evidence), 180)
                    ));
                }
                if let Some(suggestion) = issue.suggestion.as_deref().and_then(clean_str) {
                    line.push_str(&format!(
                        "；建议：{}",
                        bounded_text_excerpt(&compact_single_line(suggestion), 180)
                    ));
                }
                Some(line)
            })
            .collect::<Vec<_>>();
        if !issue_lines.is_empty() {
            sections.push(format!("QA 问题：\n{}", issue_lines.join("\n")));
        }
    }

    if sections.is_empty() {
        "未提供，可仅依据 story bible 与章节样本规划。".to_string()
    } else {
        sections.join("\n\n")
    }
}

fn bounded_text_excerpt(text: &str, max_chars: usize) -> String {
    let text = text.trim();
    let char_count = text.chars().count();
    if char_count <= max_chars {
        return text.to_string();
    }

    let head_len = max_chars.saturating_mul(2) / 3;
    let tail_len = max_chars.saturating_sub(head_len);
    let head = text.chars().take(head_len).collect::<String>();
    let tail = text
        .chars()
        .rev()
        .take(tail_len)
        .collect::<Vec<_>>()
        .into_iter()
        .rev()
        .collect::<String>();
    format!("{head}\n...[省略]...\n{tail}")
}

fn join_lines(lines: &[String]) -> String {
    if lines.is_empty() {
        "无".to_string()
    } else {
        lines.join("\n")
    }
}

fn parse_json_response<T: DeserializeOwned>(response: &str) -> AppResult<T> {
    let json = extract_json_candidate(response)
        .ok_or_else(|| AppError::internal("AI 响应中没有 JSON 对象"))?;
    serde_json::from_str(json)
        .map_err(|err| AppError::internal(format!("JSON 反序列化失败: {err}")))
}

fn extract_json_candidate(response: &str) -> Option<&str> {
    let trimmed = response.trim();
    for (start, ch) in trimmed.char_indices() {
        if !matches!(ch, '{' | '[') {
            continue;
        }

        let candidate = &trimmed[start..];
        let mut stream = serde_json::Deserializer::from_str(candidate).into_iter::<Value>();
        if let Some(Ok(_)) = stream.next() {
            let end = stream.byte_offset();
            if end > 0 {
                return Some(candidate[..end].trim());
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    fn batch_request() -> RunChapterBatchRequest {
        RunChapterBatchRequest {
            start_chapter_index: 1,
            end_chapter_index: 3,
            draft: None,
            qa: None,
            state_update: None,
            revise: None,
            state_update_after_revision: None,
            continue_on_error: None,
            overwrite: None,
            target_words: None,
            draft_extra_instructions: None,
            qa_focus: None,
            qa_extra_instructions: None,
            state_extra_instructions: None,
            revision_focus: None,
            revision_extra_instructions: None,
        }
    }

    fn revision_task(chapter_index: i32, problem: &str, revision_goal: &str) -> NovelRevisionTask {
        NovelRevisionTask {
            chapter_index,
            priority: "high".to_string(),
            category: "continuity".to_string(),
            problem: problem.to_string(),
            revision_goal: revision_goal.to_string(),
            constraints: Vec::new(),
            depends_on_chapters: Vec::new(),
        }
    }

    fn revision_run_request() -> ExecuteNovelRevisionPlanRequest {
        ExecuteNovelRevisionPlanRequest {
            tasks: vec![revision_task(1, "问题", "目标")],
            continue_on_error: None,
            state_update_after_revision: None,
            target_words: None,
            revision_focus: None,
            revision_extra_instructions: None,
            state_extra_instructions: None,
        }
    }

    fn pipeline_request() -> RunCreationPipelineRequest {
        RunCreationPipelineRequest {
            creation_run: None,
            chapter_batch: None,
            novel_qa: None,
            revision_plan: None,
            revision_run: None,
            export: None,
            continue_on_error: None,
            creation_run_request: None,
            chapter_batch_request: None,
            novel_qa_request: None,
            revision_plan_request: None,
            revision_run_request: None,
            export_query: None,
        }
    }

    fn agent_job_event(id: i32) -> AgentJobEventResponse {
        AgentJobEventResponse {
            id,
            job_id: 7,
            event_type: "progress".to_string(),
            payload: serde_json::json!({}),
            created_at: OffsetDateTime::UNIX_EPOCH,
        }
    }

    fn agent_job_row<T: serde::Serialize>(
        job_type: &str,
        status: &str,
        request: &T,
        result_payload: Option<Value>,
    ) -> AgentJobRow {
        AgentJobRow {
            id: 7,
            novel_id: 1,
            user_id: Uuid::nil(),
            job_type: job_type.to_string(),
            status: status.to_string(),
            progress_completed: 0,
            progress_total: 0,
            request_payload: pipeline_result_value(request).expect("request should serialize"),
            result_payload,
            error_message: None,
            started_at: Some(OffsetDateTime::UNIX_EPOCH),
            finished_at: Some(OffsetDateTime::UNIX_EPOCH),
            created_at: OffsetDateTime::UNIX_EPOCH,
            updated_at: OffsetDateTime::UNIX_EPOCH,
        }
    }

    fn batch_step(status: &str) -> BatchStepResult {
        batch_step_for(BatchChapterStep::Draft, status)
    }

    fn batch_step_for(step: BatchChapterStep, status: &str) -> BatchStepResult {
        BatchStepResult {
            step,
            status: status.to_string(),
            message: "测试步骤".to_string(),
            chapter_id: None,
            version: None,
            generation_log_id: None,
        }
    }

    fn batch_chapter(chapter_index: i32, steps: Vec<BatchStepResult>) -> BatchChapterResult {
        BatchChapterResult {
            chapter_index,
            steps,
        }
    }

    fn export_test_novel() -> Novel {
        Novel {
            id: 1,
            user_id: Uuid::nil(),
            name: "测试小说".to_string(),
            description: Some("简介".to_string()),
            genre: None,
            topic: None,
            worldview: None,
            outline: None,
            protagonist_id: None,
            status: "ongoing".to_string(),
            total_chapters: 1,
            created_at: OffsetDateTime::UNIX_EPOCH,
            updated_at: OffsetDateTime::UNIX_EPOCH,
        }
    }

    fn export_test_chapter() -> Chapter {
        Chapter {
            id: 1,
            novel_id: 1,
            outline_id: None,
            chapter_index: 2,
            title: Some("雨夜".to_string()),
            summary: Some("第一行\n第二行".to_string()),
            main_text: Some("正文".to_string()),
            word_count: 2,
            status: "revised".to_string(),
            version: 3,
            created_at: OffsetDateTime::UNIX_EPOCH,
            updated_at: OffsetDateTime::UNIX_EPOCH,
        }
    }

    #[test]
    fn extracts_plain_json_object() {
        assert_eq!(
            extract_json_candidate("prefix {\"ok\": true} suffix"),
            Some("{\"ok\": true}")
        );
    }

    #[test]
    fn extracts_fenced_json() {
        assert_eq!(
            extract_json_candidate("```json\n{\"ok\":true}\n```"),
            Some("{\"ok\":true}")
        );
    }

    #[test]
    fn extracts_json_after_non_json_bracket_prefix() {
        assert_eq!(
            extract_json_candidate("[INFO] model output: {\"ok\": true}"),
            Some("{\"ok\": true}")
        );
    }

    #[test]
    fn extracts_json_array_candidate() {
        assert_eq!(
            extract_json_candidate("prefix [{\"ok\": true}] suffix"),
            Some("[{\"ok\": true}]")
        );
    }

    #[test]
    fn cleans_optional_agent_text_fields() {
        assert_eq!(clean_opt(Some("  value  ")), Some("value"));
        assert_eq!(clean_opt(Some("   ")), None);
        assert_eq!(clean_opt(None), None);
    }

    #[test]
    fn estimates_default_batch_progress_steps() {
        let req = batch_request();
        assert_eq!(estimate_batch_total_steps(&req), 6);
    }

    #[test]
    fn estimates_full_batch_progress_steps() {
        let mut req = batch_request();
        req.end_chapter_index = 4;
        req.qa = Some(true);
        req.revise = Some(true);
        req.state_update_after_revision = Some(true);
        assert_eq!(estimate_batch_total_steps(&req), 20);
    }

    #[test]
    fn estimates_revision_run_progress_steps() {
        let mut req = revision_run_request();
        assert_eq!(estimate_revision_run_total_steps(3, &req), 3);

        req.state_update_after_revision = Some(true);
        assert_eq!(estimate_revision_run_total_steps(3, &req), 6);
    }

    #[test]
    fn computes_pipeline_revision_run_progress_weight() {
        let mut req = revision_run_request();
        req.tasks.push(revision_task(3, "问题二", "目标二"));
        assert_eq!(pipeline_revision_run_progress_weight(&req).unwrap(), 2);

        req.state_update_after_revision = Some(true);
        assert_eq!(pipeline_revision_run_progress_weight(&req).unwrap(), 4);
    }

    #[test]
    fn computes_deferred_pipeline_revision_run_progress_delta() {
        let mut pipeline_req = pipeline_request();
        let mut revision_req = revision_run_request();
        revision_req
            .tasks
            .push(revision_task(3, "问题二", "目标二"));
        revision_req.state_update_after_revision = Some(true);
        let progress_weight = pipeline_revision_run_progress_weight(&revision_req).unwrap();

        assert_eq!(
            deferred_pipeline_revision_run_progress_delta(&pipeline_req, progress_weight),
            3
        );

        pipeline_req.revision_run_request = Some(revision_req);
        assert_eq!(
            deferred_pipeline_revision_run_progress_delta(&pipeline_req, progress_weight),
            0
        );
    }

    #[test]
    fn defaults_creation_pipeline_steps() {
        let req = pipeline_request();

        assert_eq!(
            creation_pipeline_steps(&req),
            vec![
                CreationPipelineStep::CreationRun,
                CreationPipelineStep::ChapterBatch,
                CreationPipelineStep::NovelQa,
                CreationPipelineStep::RevisionPlan,
                CreationPipelineStep::RevisionRun,
            ]
        );
    }

    #[test]
    fn enables_pipeline_revision_run_when_explicit_request_is_present() {
        let novel = export_test_novel();
        let mut req = pipeline_request();
        req.creation_run = Some(false);
        req.chapter_batch = Some(false);
        req.novel_qa = Some(false);
        req.revision_plan = Some(false);
        req.revision_run_request = Some(revision_run_request());

        assert_eq!(
            creation_pipeline_steps(&req),
            vec![CreationPipelineStep::RevisionRun]
        );
        assert!(validate_creation_pipeline_request(&novel, &req).is_ok());
    }

    #[test]
    fn enables_pipeline_export_when_explicit_query_is_present() {
        let novel = export_test_novel();
        let mut req = pipeline_request();
        req.creation_run = Some(false);
        req.chapter_batch = Some(false);
        req.novel_qa = Some(false);
        req.revision_plan = Some(false);
        req.revision_run = Some(false);
        req.export_query = Some(ExportNovelQuery {
            format: Some("markdown".to_string()),
            status: None,
            include_empty: None,
            include_metadata: Some(true),
            start_chapter_index: Some(1),
            end_chapter_index: Some(1),
        });

        let preview = preview_creation_pipeline(&novel, &req).expect("preview should be valid");

        assert_eq!(
            creation_pipeline_steps(&req),
            vec![CreationPipelineStep::Export]
        );
        assert_eq!(preview.progress_total, 1);
        assert_eq!(preview.stages.len(), 1);
        assert_eq!(preview.stages[0].step, CreationPipelineStep::Export);
    }

    #[test]
    fn expands_pipeline_defaults_from_chapter_range() {
        let novel = export_test_novel();
        let mut req = pipeline_request();
        req.creation_run_request = Some(RunCreationRequest {
            stages: None,
            chapter_count: Some(4),
            extra_instructions: None,
        });

        assert_eq!(
            creation_pipeline_chapter_range(&novel, &req).unwrap(),
            (1, 4)
        );

        let batch_req = effective_pipeline_chapter_batch_request(&novel, &req).unwrap();
        assert_eq!(batch_req.start_chapter_index, 1);
        assert_eq!(batch_req.end_chapter_index, 4);
        assert_eq!(batch_req.draft, Some(true));
        assert_eq!(batch_req.state_update, Some(true));
        assert_eq!(batch_req.continue_on_error, Some(false));

        let qa_req = effective_pipeline_novel_qa_request(&novel, &req).unwrap();
        assert_eq!(qa_req.start_chapter_index, Some(1));
        assert_eq!(qa_req.end_chapter_index, Some(4));
        assert_eq!(qa_req.max_chapters, Some(4));
    }

    #[test]
    fn estimates_creation_pipeline_progress_steps() {
        let novel = export_test_novel();
        let mut req = pipeline_request();
        req.creation_run_request = Some(RunCreationRequest {
            stages: Some(vec![CreationStage::Novel, CreationStage::Outline]),
            chapter_count: Some(3),
            extra_instructions: None,
        });
        req.export = Some(true);

        assert_eq!(
            estimate_creation_pipeline_total_steps(&novel, &req).unwrap(),
            12
        );
    }

    #[test]
    fn previews_creation_pipeline_defaults() {
        let novel = export_test_novel();
        let mut req = pipeline_request();
        req.creation_run_request = Some(RunCreationRequest {
            stages: Some(vec![CreationStage::Novel, CreationStage::Outline]),
            chapter_count: Some(3),
            extra_instructions: None,
        });
        req.export = Some(true);

        let preview = preview_creation_pipeline(&novel, &req).expect("preview should be valid");

        assert_eq!(preview.novel_id, 1);
        assert_eq!(preview.start_chapter_index, 1);
        assert_eq!(preview.end_chapter_index, 3);
        assert_eq!(preview.progress_total, 12);
        assert_eq!(preview.stages.len(), 6);
        assert_eq!(preview.stages[0].step, CreationPipelineStep::CreationRun);
        assert_eq!(preview.stages[0].progress_weight, 2);
        assert_eq!(preview.stages[0].status, "ready");
        assert!(preview.stages[0].request.is_some());

        let revision_run = preview
            .stages
            .iter()
            .find(|stage| stage.step == CreationPipelineStep::RevisionRun)
            .expect("revision run stage should be present");
        assert_eq!(revision_run.status, "deferred");
        assert_eq!(revision_run.progress_weight, 1);
        assert!(revision_run.request.is_none());
    }

    #[test]
    fn previews_pipeline_revision_run_with_explicit_tasks() {
        let novel = export_test_novel();
        let mut req = pipeline_request();
        req.creation_run = Some(false);
        req.chapter_batch = Some(false);
        req.novel_qa = Some(false);
        req.revision_plan = Some(false);
        req.revision_run = Some(true);
        let mut revision_req = revision_run_request();
        revision_req.state_update_after_revision = Some(true);
        req.revision_run_request = Some(revision_req);

        let preview = preview_creation_pipeline(&novel, &req).expect("preview should be valid");

        assert_eq!(preview.progress_total, 2);
        assert_eq!(preview.stages.len(), 1);
        assert_eq!(preview.stages[0].step, CreationPipelineStep::RevisionRun);
        assert_eq!(preview.stages[0].status, "ready");
        assert_eq!(preview.stages[0].progress_weight, 2);
        assert!(preview.stages[0].request.is_some());
    }

    #[test]
    fn rejects_pipeline_revision_run_without_plan_or_tasks() {
        let novel = export_test_novel();
        let mut req = pipeline_request();
        req.creation_run = Some(false);
        req.chapter_batch = Some(false);
        req.novel_qa = Some(false);
        req.revision_plan = Some(false);
        req.revision_run = Some(true);

        assert!(matches!(
            validate_creation_pipeline_request(&novel, &req),
            Err(AppError::BadRequest(_))
        ));
    }

    #[test]
    fn derives_pipeline_revision_run_from_plan_result() {
        let mut req = pipeline_request();
        req.continue_on_error = Some(true);
        let plan = PlanNovelRevisionResponse {
            novel_id: 1,
            planned_chapters: 1,
            summary: "修订计划".to_string(),
            tasks: vec![revision_task(2, "问题", "目标")],
            generation_log_id: None,
        };

        let revision_req = effective_pipeline_revision_run_request(&req, Some(&plan))
            .unwrap()
            .expect("plan tasks should create revision run request");

        assert_eq!(revision_req.tasks.len(), 1);
        assert_eq!(revision_req.tasks[0].chapter_index, 2);
        assert_eq!(revision_req.continue_on_error, Some(true));
        assert_eq!(revision_req.state_update_after_revision, Some(true));
    }

    #[test]
    fn marks_pipeline_completed_with_errors() {
        let stages = vec![
            pipeline_stage_result(CreationPipelineStep::CreationRun, "succeeded", "ok", None),
            pipeline_stage_result(
                CreationPipelineStep::ChapterBatch,
                "completed_with_errors",
                "partial",
                None,
            ),
        ];

        assert_eq!(
            pipeline_response_status(&stages, false),
            "completed_with_errors"
        );
    }

    #[test]
    fn marks_pipeline_cancelled_when_any_stage_is_cancelled() {
        let stages = vec![pipeline_stage_result(
            CreationPipelineStep::CreationRun,
            "cancelled",
            "cancelled",
            None,
        )];

        assert_eq!(pipeline_response_status(&stages, false), "cancelled");
    }

    #[test]
    fn builds_cancelled_pipeline_response_with_partial_stages() {
        let response = cancelled_pipeline_response(
            1,
            2,
            0,
            vec![pipeline_stage_result(
                CreationPipelineStep::CreationRun,
                "cancelled",
                "基础创作已取消",
                None,
            )],
        );

        assert_eq!(response.status, "cancelled");
        assert_eq!(response.completed_steps, 2);
        assert_eq!(response.failed_steps, 0);
        assert_eq!(response.stages.len(), 1);
        assert_eq!(response.stages[0].status, "cancelled");
    }

    #[test]
    fn builds_cancelled_pipeline_response_with_completed_prior_stages() {
        let response = cancelled_pipeline_response(
            1,
            2,
            0,
            vec![
                pipeline_stage_result(CreationPipelineStep::CreationRun, "succeeded", "ok", None),
                pipeline_stage_result(CreationPipelineStep::ChapterBatch, "succeeded", "ok", None),
            ],
        );

        assert_eq!(response.status, "cancelled");
        assert_eq!(response.completed_steps, 2);
        assert_eq!(
            response
                .stages
                .iter()
                .map(|stage| stage.step)
                .collect::<Vec<_>>(),
            vec![
                CreationPipelineStep::CreationRun,
                CreationPipelineStep::ChapterBatch
            ]
        );
        assert!(
            response
                .stages
                .iter()
                .all(|stage| stage.status == "succeeded")
        );
    }

    #[test]
    fn builds_partial_batch_responses_for_cancelled_pipeline_stages() {
        let chapter = BatchChapterResult {
            chapter_index: 1,
            steps: vec![batch_step("succeeded")],
        };
        let batch_response = chapter_batch_response(1, &batch_request(), 1, 0, vec![chapter]);

        assert_eq!(batch_response.novel_id, 1);
        assert_eq!(batch_response.completed_steps, 1);
        assert_eq!(batch_response.failed_steps, 0);
        assert_eq!(batch_response.chapters.len(), 1);

        let revision_response = revision_run_response(1, 3, 5, 1, 0, batch_response.chapters);

        assert_eq!(revision_response.planned_chapters, 3);
        assert_eq!(revision_response.task_count, 5);
        assert_eq!(revision_response.completed_steps, 1);
        assert_eq!(revision_response.chapters.len(), 1);
    }

    #[test]
    fn previews_chapter_batch_resume_from_first_unfinished_chapter() {
        let req = batch_request();
        let result = chapter_batch_response(
            1,
            &req,
            2,
            0,
            vec![
                batch_chapter(
                    1,
                    vec![
                        batch_step_for(BatchChapterStep::Draft, "succeeded"),
                        batch_step_for(BatchChapterStep::StateUpdate, "succeeded"),
                    ],
                ),
                batch_chapter(
                    2,
                    vec![batch_step_for(BatchChapterStep::Draft, "succeeded")],
                ),
            ],
        );
        let job = agent_job_row(
            "chapter_batch",
            "cancelled",
            &req,
            Some(pipeline_result_value(&result).unwrap()),
        );

        let preview = preview_agent_job_resume(&job).expect("preview should succeed");
        let payload = preview
            .request_payload
            .expect("resume payload should be present");
        let resume_req: RunChapterBatchRequest =
            serde_json::from_value(payload).expect("payload should deserialize");

        assert!(preview.resumable);
        assert_eq!(preview.resume_job_type.as_deref(), Some("chapter_batch"));
        assert_eq!(preview.completed_chapters, vec![1]);
        assert_eq!(resume_req.start_chapter_index, 2);
        assert_eq!(resume_req.end_chapter_index, 3);
    }

    #[test]
    fn previews_finished_chapter_batch_as_not_resumable_with_completed_chapters() {
        let req = batch_request();
        let result = chapter_batch_response(
            1,
            &req,
            6,
            0,
            (1..=3)
                .map(|chapter_index| {
                    batch_chapter(
                        chapter_index,
                        vec![
                            batch_step_for(BatchChapterStep::Draft, "succeeded"),
                            batch_step_for(BatchChapterStep::StateUpdate, "succeeded"),
                        ],
                    )
                })
                .collect(),
        );
        let job = agent_job_row(
            "chapter_batch",
            "cancelled",
            &req,
            Some(pipeline_result_value(&result).unwrap()),
        );

        let preview = preview_agent_job_resume(&job).expect("preview should succeed");

        assert!(!preview.resumable);
        assert_eq!(preview.completed_chapters, vec![1, 2, 3]);
        assert!(preview.request_payload.is_none());
    }

    #[test]
    fn previews_revision_run_resume_without_completed_chapter_tasks() {
        let mut req = revision_run_request();
        req.tasks.push(revision_task(2, "问题二", "目标二"));
        req.state_update_after_revision = Some(true);
        let result = revision_run_response(
            1,
            2,
            2,
            2,
            0,
            vec![batch_chapter(
                1,
                vec![
                    batch_step_for(BatchChapterStep::Revise, "succeeded"),
                    batch_step_for(BatchChapterStep::StateUpdateAfterRevision, "succeeded"),
                ],
            )],
        );
        let job = agent_job_row(
            "revision_run",
            "failed",
            &req,
            Some(pipeline_result_value(&result).unwrap()),
        );

        let preview = preview_agent_job_resume(&job).expect("preview should succeed");
        let payload = preview
            .request_payload
            .expect("resume payload should be present");
        let resume_req: ExecuteNovelRevisionPlanRequest =
            serde_json::from_value(payload).expect("payload should deserialize");

        assert!(preview.resumable);
        assert_eq!(preview.resume_job_type.as_deref(), Some("revision_run"));
        assert_eq!(preview.completed_chapters, vec![1]);
        assert_eq!(resume_req.tasks.len(), 1);
        assert_eq!(resume_req.tasks[0].chapter_index, 2);
        assert_eq!(resume_req.state_update_after_revision, Some(true));
    }

    #[test]
    fn previews_full_pipeline_resume_with_partial_chapter_batch() {
        let mut req = pipeline_request();
        req.chapter_batch_request = Some(batch_request());
        req.novel_qa = Some(false);
        req.revision_plan = Some(false);
        req.revision_run = Some(false);
        req.export = Some(false);

        let creation_result = CreationRunResponse {
            novel_id: 1,
            stages: vec![stage_result(
                CreationStage::Novel,
                "succeeded",
                "基础设定已完成",
                Vec::new(),
            )],
            generation_log_id: None,
        };
        let batch_result = chapter_batch_response(
            1,
            req.chapter_batch_request.as_ref().unwrap(),
            2,
            0,
            vec![batch_chapter(
                1,
                vec![
                    batch_step_for(BatchChapterStep::Draft, "succeeded"),
                    batch_step_for(BatchChapterStep::StateUpdate, "succeeded"),
                ],
            )],
        );
        let pipeline_result = CreationPipelineResponse {
            novel_id: 1,
            status: "cancelled".to_string(),
            completed_steps: 1,
            failed_steps: 0,
            stages: vec![
                pipeline_stage_result(
                    CreationPipelineStep::CreationRun,
                    "succeeded",
                    "基础创作完成",
                    Some(pipeline_result_value(&creation_result).unwrap()),
                ),
                pipeline_stage_result(
                    CreationPipelineStep::ChapterBatch,
                    "cancelled",
                    "章节流水线已取消",
                    Some(pipeline_result_value(&batch_result).unwrap()),
                ),
            ],
        };
        let job = agent_job_row(
            "full_pipeline",
            "cancelled",
            &req,
            Some(pipeline_result_value(&pipeline_result).unwrap()),
        );

        let preview = preview_agent_job_resume(&job).expect("preview should succeed");
        let payload = preview
            .request_payload
            .expect("resume payload should be present");
        let resume_req: RunCreationPipelineRequest =
            serde_json::from_value(payload).expect("payload should deserialize");

        assert!(preview.resumable);
        assert_eq!(preview.resume_job_type.as_deref(), Some("full_pipeline"));
        assert_eq!(preview.completed_stages, vec!["creation_run"]);
        assert_eq!(preview.completed_chapters, vec![1]);
        assert_eq!(resume_req.creation_run, Some(false));
        assert_eq!(resume_req.chapter_batch, Some(true));
        assert_eq!(
            resume_req
                .chapter_batch_request
                .expect("batch request should be present")
                .start_chapter_index,
            2
        );
    }

    #[test]
    fn previews_non_retryable_agent_job_as_not_resumable() {
        let req = batch_request();
        let job = agent_job_row("chapter_batch", "running", &req, None);

        let preview = preview_agent_job_resume(&job).expect("preview should succeed");

        assert!(!preview.resumable);
        assert_eq!(preview.job_type, "chapter_batch");
        assert_eq!(preview.status, "running");
        assert!(preview.reason.is_some());
        assert!(preview.request_payload.is_none());
    }

    #[test]
    fn rejects_batch_without_enabled_steps() {
        let mut req = batch_request();
        req.draft = Some(false);
        req.qa = Some(false);
        req.state_update = Some(false);
        req.revise = Some(false);
        req.state_update_after_revision = Some(false);

        assert!(matches!(
            validate_batch_request(&req),
            Err(AppError::BadRequest(_))
        ));
    }

    #[test]
    fn validates_novel_qa_chapter_range() {
        assert!(validate_novel_qa_range(Some(1), Some(3)).is_ok());
        assert!(matches!(
            validate_novel_qa_range(Some(3), Some(1)),
            Err(AppError::BadRequest(_))
        ));
        assert!(matches!(
            validate_novel_qa_range(Some(0), None),
            Err(AppError::BadRequest(_))
        ));
    }

    #[test]
    fn rejects_chapter_stages_in_bootstrap_run() {
        assert!(matches!(
            validate_bootstrap_stages(&[CreationStage::Novel, CreationStage::ChapterDraft]),
            Err(AppError::BadRequest(_))
        ));
    }

    #[test]
    fn counts_unique_bootstrap_stages_for_job_progress() {
        let stages = vec![
            CreationStage::Novel,
            CreationStage::World,
            CreationStage::Novel,
            CreationStage::Outline,
        ];

        assert_eq!(count_unique_stages(&stages), 3);
    }

    #[test]
    fn offsets_creation_run_progress_for_pipeline_stage() {
        let progress = CreationRunProgress {
            job_id: 7,
            progress_offset: 3,
            stage_event_type: "bootstrap_stage_finished",
        };

        assert_eq!(creation_run_progress_completed(progress, 2), 5);
    }

    #[test]
    fn batch_step_continuation_respects_status_and_continue_on_error() {
        assert!(batch_step_allows_continuation(
            &batch_step("succeeded"),
            false
        ));
        assert!(!batch_step_allows_continuation(
            &batch_step("failed"),
            false
        ));
        assert!(batch_step_allows_continuation(&batch_step("failed"), true));
    }

    #[test]
    fn normalizes_export_format_aliases() {
        assert_eq!(
            normalize_export_format(None).unwrap(),
            ExportFormat::Markdown
        );
        assert_eq!(
            normalize_export_format(Some("MD")).unwrap(),
            ExportFormat::Markdown
        );
        assert_eq!(
            normalize_export_format(Some("txt")).unwrap(),
            ExportFormat::PlainText
        );
    }

    #[test]
    fn rejects_unknown_export_format() {
        assert!(matches!(
            normalize_export_format(Some("pdf")),
            Err(AppError::BadRequest(_))
        ));
    }

    #[test]
    fn validates_export_chapter_range() {
        assert!(validate_chapter_index_range(Some(1), Some(2)).is_ok());
        assert!(matches!(
            validate_chapter_index_range(Some(2), Some(1)),
            Err(AppError::BadRequest(_))
        ));
    }

    #[test]
    fn normalizes_novel_revision_tasks() {
        let allowed = [2].into_iter().collect::<HashSet<_>>();
        let task = novel_revision_task_from_spec(
            NovelRevisionTaskSpec {
                chapter_index: Some(2),
                priority: Some("BLOCKER".to_string()),
                category: Some("item state".to_string()),
                problem: Some(" 物品归属前后冲突 ".to_string()),
                revision_goal: Some("明确物品在本章的持有人".to_string()),
                constraints: vec![" 保留伏笔 ".to_string(), " ".to_string()],
                depends_on_chapters: vec![1, 1, 0, -1],
            },
            &allowed,
        )
        .expect("valid task should be kept");

        assert_eq!(task.chapter_index, 2);
        assert_eq!(task.priority, "critical");
        assert_eq!(task.category, "item_state");
        assert_eq!(task.problem, "物品归属前后冲突");
        assert_eq!(task.constraints, vec!["保留伏笔"]);
        assert_eq!(task.depends_on_chapters, vec![1]);
    }

    #[test]
    fn rejects_invalid_novel_revision_tasks() {
        let allowed = [1].into_iter().collect::<HashSet<_>>();

        assert!(
            novel_revision_task_from_spec(
                NovelRevisionTaskSpec {
                    chapter_index: None,
                    problem: Some("问题".to_string()),
                    revision_goal: Some("目标".to_string()),
                    ..Default::default()
                },
                &allowed,
            )
            .is_none()
        );
        assert!(
            novel_revision_task_from_spec(
                NovelRevisionTaskSpec {
                    chapter_index: Some(1),
                    problem: Some(" ".to_string()),
                    revision_goal: Some("目标".to_string()),
                    ..Default::default()
                },
                &allowed,
            )
            .is_none()
        );
        assert!(
            novel_revision_task_from_spec(
                NovelRevisionTaskSpec {
                    chapter_index: Some(2),
                    problem: Some("问题".to_string()),
                    revision_goal: Some("目标".to_string()),
                    ..Default::default()
                },
                &allowed,
            )
            .is_none()
        );
    }

    #[test]
    fn groups_revision_run_tasks_by_chapter() {
        let mut first = revision_task(3, "  物品状态冲突  ", "明确当前持有人");
        first.priority = "BLOCKER".to_string();
        first.category = "item state".to_string();
        first.constraints = vec![
            " 保留伏笔 ".to_string(),
            "保留伏笔".to_string(),
            " ".to_string(),
        ];
        first.depends_on_chapters = vec![1, 1, 0, -1];
        let tasks = vec![
            first,
            revision_task(1, "动机不足", "补足行动理由"),
            revision_task(3, "节奏拖沓", "压缩重复信息"),
        ];

        let grouped = group_revision_tasks_by_chapter(&tasks).expect("tasks should be valid");

        assert_eq!(grouped.keys().copied().collect::<Vec<_>>(), vec![1, 3]);
        let chapter_three = grouped.get(&3).expect("chapter 3 should exist");
        assert_eq!(chapter_three.len(), 2);
        assert_eq!(chapter_three[0].priority, "critical");
        assert_eq!(chapter_three[0].category, "item_state");
        assert_eq!(chapter_three[0].problem, "物品状态冲突");
        assert_eq!(chapter_three[0].constraints, vec!["保留伏笔"]);
        assert_eq!(chapter_three[0].depends_on_chapters, vec![1]);
    }

    #[test]
    fn rejects_invalid_revision_run_tasks() {
        assert!(matches!(
            group_revision_tasks_by_chapter(&[]),
            Err(AppError::BadRequest(_))
        ));
        assert!(matches!(
            group_revision_tasks_by_chapter(&[revision_task(0, "问题", "目标")]),
            Err(AppError::BadRequest(_))
        ));
        assert!(matches!(
            group_revision_tasks_by_chapter(&[revision_task(1, " ", "目标")]),
            Err(AppError::BadRequest(_))
        ));
        assert!(matches!(
            group_revision_tasks_by_chapter(&[revision_task(1, "问题", " ")]),
            Err(AppError::BadRequest(_))
        ));
    }

    #[test]
    fn markdown_export_can_include_metadata() {
        let novel = export_test_novel();
        let chapter = export_test_chapter();
        let content = format_exported_novel(&novel, &[chapter], ExportFormat::Markdown, true);

        assert!(content.contains("> 状态：revised | 字数：2 | 版本：3"));
        assert!(content.contains("> 摘要：第一行 第二行"));
        assert!(content.contains("正文"));
    }

    #[test]
    fn bounds_long_text_excerpts() {
        let excerpt = bounded_text_excerpt("abcdefg", 4);

        assert_eq!(excerpt, "ab\n...[省略]...\nfg");
    }

    #[test]
    fn maps_cancellable_agent_job_statuses() {
        assert_eq!(
            cancellable_agent_job_target_status("queued"),
            Some("cancelled")
        );
        assert_eq!(
            cancellable_agent_job_target_status("running"),
            Some("cancel_requested")
        );
        assert_eq!(cancellable_agent_job_target_status("succeeded"), None);
    }

    #[test]
    fn detects_terminal_agent_job_statuses() {
        assert!(is_terminal_agent_job_status("succeeded"));
        assert!(is_terminal_agent_job_status("completed_with_errors"));
        assert!(is_terminal_agent_job_status("failed"));
        assert!(is_terminal_agent_job_status("cancelled"));
        assert!(!is_terminal_agent_job_status("running"));
        assert!(!is_terminal_agent_job_status("cancel_requested"));
    }

    #[test]
    fn detects_retryable_agent_job_statuses() {
        assert!(is_retryable_agent_job_status("failed"));
        assert!(is_retryable_agent_job_status("completed_with_errors"));
        assert!(is_retryable_agent_job_status("cancelled"));
        assert!(!is_retryable_agent_job_status("succeeded"));
        assert!(!is_retryable_agent_job_status("running"));
    }

    #[test]
    fn keeps_agent_job_event_cursor_when_page_is_empty() {
        assert_eq!(next_agent_job_event_cursor(42, &[]), 42);
    }

    #[test]
    fn advances_agent_job_event_cursor_to_last_event() {
        let events = vec![agent_job_event(43), agent_job_event(44)];

        assert_eq!(next_agent_job_event_cursor(42, &events), 44);
    }

    #[test]
    fn detects_writing_agent_job_types() {
        assert!(is_writing_agent_job_type("creation_run"));
        assert!(is_writing_agent_job_type("chapter_batch"));
        assert!(is_writing_agent_job_type("revision_run"));
        assert!(is_writing_agent_job_type("full_pipeline"));
        assert!(!is_writing_agent_job_type("novel_qa"));
        assert!(!is_writing_agent_job_type("revision_plan"));
    }

    #[test]
    fn formats_active_writing_agent_job_conflict_message() {
        let active = ActiveWritingAgentJobRow {
            id: 42,
            job_type: "full_pipeline".to_string(),
            status: "running".to_string(),
        };

        let message = active_writing_agent_job_message(&active);

        assert!(message.contains("full_pipeline#42"));
        assert!(message.contains("running"));
        assert!(message.contains("取消后重试"));
    }

    #[test]
    fn maps_interrupted_agent_job_recovery_statuses() {
        assert_eq!(recovered_agent_job_status("queued"), Some("failed"));
        assert_eq!(recovered_agent_job_status("running"), Some("failed"));
        assert_eq!(
            recovered_agent_job_status("cancel_requested"),
            Some("cancelled")
        );
        assert_eq!(recovered_agent_job_status("succeeded"), None);
    }

    #[test]
    fn maps_interrupted_agent_job_recovery_events() {
        assert_eq!(recovered_agent_job_event_type("failed"), "error");
        assert_eq!(recovered_agent_job_event_type("cancelled"), "cancelled");
        assert_eq!(
            recovered_agent_job_message("running"),
            "服务重启导致后台任务中断，请重试"
        );
        assert_eq!(
            recovered_agent_job_message("cancel_requested"),
            "服务重启时任务已处于取消请求状态，已标记为取消"
        );
    }

    #[test]
    fn converts_agent_job_list_rows_without_payloads() {
        let row = AgentJobListRow {
            id: 7,
            novel_id: 1,
            user_id: Uuid::nil(),
            job_type: "full_pipeline".to_string(),
            status: "succeeded".to_string(),
            progress_completed: 10,
            progress_total: 10,
            has_result_payload: true,
            error_message: None,
            started_at: Some(OffsetDateTime::UNIX_EPOCH),
            finished_at: Some(OffsetDateTime::UNIX_EPOCH),
            created_at: OffsetDateTime::UNIX_EPOCH,
            updated_at: OffsetDateTime::UNIX_EPOCH,
        };

        let response = AgentJobListItemResponse::from(row);

        assert_eq!(response.id, 7);
        assert_eq!(response.job_type, "full_pipeline");
        assert_eq!(response.status, "succeeded");
        assert!(response.has_result_payload);
        assert_eq!(response.progress_completed, response.progress_total);
    }

    #[test]
    fn maps_pipeline_batch_event_types() {
        assert_eq!(
            pipeline_batch_event_type(
                CreationPipelineStep::ChapterBatch,
                &BatchChapterEvent::Started {
                    novel_id: 1,
                    start_chapter_index: 1,
                    end_chapter_index: 2,
                },
            ),
            "stage_batch_started"
        );
        assert_eq!(
            pipeline_batch_event_type(
                CreationPipelineStep::RevisionRun,
                &BatchChapterEvent::ChapterStarted { chapter_index: 2 },
            ),
            "chapter_started"
        );
        assert_eq!(
            pipeline_batch_event_type(
                CreationPipelineStep::RevisionRun,
                &BatchChapterEvent::Finished {
                    completed_steps: 2,
                    failed_steps: 0,
                },
            ),
            "stage_batch_finished"
        );
    }

    #[test]
    fn normalizes_foreshadowing_status_aliases() {
        assert_eq!(
            normalize_foreshadowing_status(Some("planted")),
            Some("planted")
        );
        assert_eq!(
            normalize_foreshadowing_status(Some("paid off")),
            Some("paid_off")
        );
        assert_eq!(
            normalize_foreshadowing_status(Some("resolved")),
            Some("paid_off")
        );
        assert_eq!(normalize_foreshadowing_status(Some("unknown")), None);
    }
}
