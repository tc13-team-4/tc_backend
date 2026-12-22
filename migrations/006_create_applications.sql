CREATE TABLE IF NOT EXISTS applications (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    job_post_id UUID NOT NULL REFERENCES job_posts(id),
    job_post_version INT NOT NULL,
    candidate_id UUID NOT NULL REFERENCES accounts(id),
    resume_url TEXT NOT NULL,
    documents JSONB NOT NULL DEFAULT '[]'::jsonb,
    submitted_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    UNIQUE (candidate_id, job_post_id, job_post_version),
    CONSTRAINT applications_identity_unique
        UNIQUE (id, candidate_id, job_post_id, job_post_version)
);
