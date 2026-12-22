CREATE TABLE IF NOT EXISTS application_reviews (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    application_id UUID NOT NULL UNIQUE REFERENCES applications(id),
    reviewer_id UUID NOT NULL REFERENCES accounts(id),
    score INT,
    assessment_notes TEXT,
    status review_status NOT NULL,
    advancement_documents JSONB,
    manager_consulted BOOLEAN NOT NULL DEFAULT FALSE,
    manager_feedback TEXT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
