CREATE TABLE IF NOT EXISTS evaluations (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    interview_id UUID NOT NULL UNIQUE REFERENCES interviews(id),
    evaluator_id UUID NOT NULL REFERENCES accounts(id),
    skill_assessed VARCHAR(255) NOT NULL,
    score INT,
    max_score INT NOT NULL DEFAULT 10 CHECK (max_score > 0),
    observations TEXT NOT NULL,
    reasoning TEXT NOT NULL,
    overall_assessment VARCHAR(50)
        CHECK (overall_assessment IN ('excellent', 'good', 'average', 'poor')),
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    CHECK (score IS NULL OR (score >= 0 AND score <= max_score))
);
