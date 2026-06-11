use std::sync::Arc;

use axum::{
    Router,
    routing::{get, post},
};

use crate::state::AppState;

pub mod dto;
pub mod handler;
pub mod service;

pub use service::CreationAgentService;

pub fn routes() -> Router<Arc<AppState>> {
    Router::new()
        .route("/plan", get(handler::plan))
        .route("/run", post(handler::run))
        .route("/export", get(handler::export_novel))
        .route("/qa", post(handler::qa_novel))
        .route("/revision-plan", post(handler::plan_novel_revision))
        .route("/revision-plan/run", post(handler::execute_revision_plan))
        .route("/chapters/batch", post(handler::run_chapter_batch))
        .route(
            "/chapters/batch/stream",
            post(handler::stream_chapter_batch),
        )
        .route("/jobs", get(handler::list_jobs))
        .route(
            "/jobs/chapter-batch",
            post(handler::create_chapter_batch_job),
        )
        .route("/jobs/creation-run", post(handler::create_creation_run_job))
        .route(
            "/jobs/full-pipeline/preview",
            post(handler::preview_full_pipeline),
        )
        .route(
            "/jobs/full-pipeline",
            post(handler::create_full_pipeline_job),
        )
        .route("/jobs/novel-qa", post(handler::create_novel_qa_job))
        .route(
            "/jobs/revision-plan",
            post(handler::create_revision_plan_job),
        )
        .route("/jobs/revision-run", post(handler::create_revision_run_job))
        .route("/jobs/{job_id}/cancel", post(handler::cancel_job))
        .route("/jobs/{job_id}/retry", post(handler::retry_job))
        .route("/jobs/{job_id}/resume", post(handler::resume_job))
        .route(
            "/jobs/{job_id}/resume-preview",
            get(handler::preview_job_resume),
        )
        .route("/jobs/{job_id}", get(handler::get_job))
        .route("/jobs/{job_id}/events", get(handler::list_job_events))
        .route(
            "/jobs/{job_id}/events/stream",
            get(handler::stream_job_events),
        )
        .route(
            "/chapters/{chapter_index}/draft",
            post(handler::draft_chapter),
        )
        .route(
            "/chapters/{chapter_index}/state-update",
            post(handler::update_chapter_state),
        )
        .route(
            "/chapters/{chapter_index}/revise",
            post(handler::revise_chapter),
        )
        .route("/chapters/{chapter_index}/qa", post(handler::qa_chapter))
}
