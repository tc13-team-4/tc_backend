CREATE TABLE IF NOT EXISTS job_posts (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    manager_request_id UUID NOT NULL UNIQUE REFERENCES manager_requests(id),
    recruiter_id UUID NOT NULL REFERENCES accounts(id),
    title VARCHAR(255) NOT NULL,
    description TEXT NOT NULL,
    location VARCHAR(255) NOT NULL,
    qualifications TEXT NOT NULL,
    terms_of_employment TEXT,
    search_methods JSONB NOT NULL DEFAULT '[]'::jsonb,
    search_methods_status strategy_status NOT NULL DEFAULT 'draft',
    search_methods_approved_by UUID REFERENCES accounts(id),
    search_methods_approved_at TIMESTAMPTZ,
    version INT NOT NULL DEFAULT 1,
    is_active BOOLEAN NOT NULL DEFAULT TRUE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
