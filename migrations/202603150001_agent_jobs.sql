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

CREATE INDEX IF NOT EXISTS idx_agent_jobs_novel_id ON agent_jobs (novel_id);
CREATE INDEX IF NOT EXISTS idx_agent_jobs_user_id ON agent_jobs (user_id);
CREATE INDEX IF NOT EXISTS idx_agent_jobs_status ON agent_jobs (status);
CREATE INDEX IF NOT EXISTS idx_agent_jobs_created_at ON agent_jobs (created_at DESC);

CREATE OR REPLACE TRIGGER trg_agent_jobs_updated_at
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

CREATE INDEX IF NOT EXISTS idx_agent_job_events_job_id ON agent_job_events (job_id, id);
CREATE INDEX IF NOT EXISTS idx_agent_job_events_created_at ON agent_job_events (created_at);
