CREATE TABLE IF NOT EXISTS evaluation_rounds (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    job_post_id UUID NOT NULL REFERENCES job_posts(id),
    job_post_version INT NOT NULL,
    coordinator_id UUID REFERENCES accounts(id),
    status round_status NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
