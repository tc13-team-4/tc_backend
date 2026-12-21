-- Core recruitment tables from prd.md (Section 3) required for finalist
-- ownership, application isolation, assessor evaluations, and audit trails.

CREATE TABLE IF NOT EXISTS manager_requests (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    manager_id UUID NOT NULL REFERENCES accounts(id),
    job_title VARCHAR(255) NOT NULL,
    job_responsibility TEXT NOT NULL,
    required_skills TEXT[] NOT NULL,
    number_of_positions INT NOT NULL CHECK (number_of_positions > 0),
    additional_info TEXT NULL,
    status request_status NOT NULL DEFAULT 'pending',
    returned_reason TEXT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TABLE IF NOT EXISTS job_posts (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    manager_request_id UUID NOT NULL UNIQUE REFERENCES manager_requests(id),
    recruiter_id UUID NOT NULL REFERENCES accounts(id),
    title VARCHAR(255) NOT NULL,
    description TEXT NOT NULL,
    location VARCHAR(255) NOT NULL,
    qualifications TEXT NOT NULL,
    terms_of_employment TEXT NULL,
    version INT NOT NULL DEFAULT 1 CHECK (version >= 1),
    is_active BOOLEAN NOT NULL DEFAULT TRUE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TABLE IF NOT EXISTS applications (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    job_post_id UUID NOT NULL REFERENCES job_posts(id),
    job_post_version INT NOT NULL CHECK (job_post_version >= 1),
    candidate_id UUID NOT NULL REFERENCES accounts(id),
    resume_url TEXT NOT NULL,
    documents JSONB NOT NULL DEFAULT '[]'::jsonb,
    evidence_revision INT NOT NULL DEFAULT 1 CHECK (evidence_revision >= 1),
    submitted_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TABLE IF NOT EXISTS application_reviews (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    application_id UUID NOT NULL UNIQUE REFERENCES applications(id) ON DELETE CASCADE,
    reviewer_id UUID NOT NULL REFERENCES accounts(id),
    score INT NULL,
    assessment_notes TEXT NULL,
    status review_status NOT NULL,
    manager_consulted BOOLEAN NOT NULL DEFAULT FALSE,
    manager_feedback TEXT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TABLE IF NOT EXISTS evaluation_rounds (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    application_review_id UUID NOT NULL REFERENCES application_reviews(id) ON DELETE CASCADE,
    job_post_id UUID NOT NULL REFERENCES job_posts(id),
    coordinator_id UUID NOT NULL REFERENCES accounts(id),
    interview_type_id UUID NOT NULL REFERENCES interview_types(id),
    status round_status NOT NULL DEFAULT 'planning',
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TABLE IF NOT EXISTS interviews (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    round_id UUID NOT NULL REFERENCES evaluation_rounds(id) ON DELETE CASCADE,
    candidate_id UUID NOT NULL REFERENCES accounts(id),
    job_post_id UUID NOT NULL REFERENCES job_posts(id),
    interview_type_id UUID NOT NULL REFERENCES interview_types(id),
    scheduled_at TIMESTAMPTZ NOT NULL,
    status interview_status NOT NULL DEFAULT 'scheduled',
    location VARCHAR(255) NULL,
    type VARCHAR(100) NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

-- Stage 7 operational assessor evaluations. Kept strictly separate from
-- hiring manager / HR director finalist criterion marks (B11).
CREATE TABLE IF NOT EXISTS evaluations (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    interview_id UUID NOT NULL UNIQUE REFERENCES interviews(id) ON DELETE CASCADE,
    evaluator_id UUID NOT NULL REFERENCES accounts(id),
    skill_assessed VARCHAR(255) NOT NULL,
    score INT NULL,
    max_score INT NOT NULL DEFAULT 10,
    observations TEXT NOT NULL,
    reasoning TEXT NOT NULL,
    overall_assessment VARCHAR(50) NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TABLE IF NOT EXISTS evaluation_summaries (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    application_review_id UUID NOT NULL REFERENCES application_reviews(id) ON DELETE CASCADE,
    job_post_id UUID NOT NULL REFERENCES job_posts(id),
    compiled_by UUID NOT NULL REFERENCES accounts(id),
    summary TEXT NOT NULL,
    ranking INT NULL,
    recommendation VARCHAR(50) NULL,
    status summary_status NOT NULL DEFAULT 'draft',
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TABLE IF NOT EXISTS final_decisions (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    evaluation_summary_id UUID NOT NULL REFERENCES evaluation_summaries(id) ON DELETE CASCADE,
    job_post_id UUID NOT NULL REFERENCES job_posts(id),
    candidate_id UUID NOT NULL REFERENCES accounts(id),
    application_review_id UUID NOT NULL REFERENCES application_reviews(id) ON DELETE CASCADE,
    manager_approved BOOLEAN NOT NULL DEFAULT FALSE,
    manager_approved_at TIMESTAMPTZ NULL,
    manager_decision_note TEXT NULL,
    hr_director_approved BOOLEAN NOT NULL DEFAULT FALSE,
    hr_director_approved_at TIMESTAMPTZ NULL,
    hr_director_decision_note TEXT NULL,
    final_status final_status NOT NULL DEFAULT 'pending',
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TABLE IF NOT EXISTS stage_requests (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    entity_type VARCHAR(50) NOT NULL,
    entity_id UUID NOT NULL,
    stage VARCHAR(100) NOT NULL,
    changed_by UUID NULL REFERENCES accounts(id),
    changed_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    note TEXT NULL
);

CREATE INDEX IF NOT EXISTS idx_applications_job_post_id ON applications (job_post_id);
CREATE INDEX IF NOT EXISTS idx_stage_requests_entity ON stage_requests (entity_type, entity_id);
