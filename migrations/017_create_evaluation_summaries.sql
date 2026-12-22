CREATE TABLE IF NOT EXISTS evaluation_summaries (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    application_id UUID NOT NULL UNIQUE
        REFERENCES applications(id) ON DELETE CASCADE,
    recruiter_id UUID NOT NULL REFERENCES accounts(id),
    summary TEXT NOT NULL DEFAULT '',
    criteria_comparison JSONB NOT NULL DEFAULT '[]'::jsonb
        CHECK (jsonb_typeof(criteria_comparison) = 'array'),
    status summary_status NOT NULL DEFAULT 'draft',
    submitted_to_hr_at TIMESTAMPTZ,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    CHECK (
        (status = 'submitted_to_hr') = (submitted_to_hr_at IS NOT NULL)
    ),
    CHECK (
        status <> 'submitted_to_hr' OR btrim(summary) <> ''
    )
);
