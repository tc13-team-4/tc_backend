CREATE TABLE IF NOT EXISTS interviews (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    round_id UUID NOT NULL REFERENCES evaluation_rounds(id),
    application_id UUID NOT NULL,
    candidate_id UUID NOT NULL,
    job_post_id UUID NOT NULL,
    job_post_version INT NOT NULL,
    interview_type_id UUID NOT NULL REFERENCES interview_types(id),
    evaluator_id UUID NOT NULL REFERENCES accounts(id),
    scheduled_at TIMESTAMPTZ NOT NULL,
    status interview_status NOT NULL,
    candidate_response interview_response_status NOT NULL DEFAULT 'pending',
    location VARCHAR(255),
    type VARCHAR(100),
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    FOREIGN KEY (application_id, candidate_id, job_post_id, job_post_version)
        REFERENCES applications(id, candidate_id, job_post_id, job_post_version)
);
