CREATE TABLE IF NOT EXISTS final_decisions (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    application_id UUID NOT NULL UNIQUE,
    job_post_id UUID NOT NULL,
    job_post_version INT NOT NULL,
    candidate_id UUID NOT NULL,
    manager_approved BOOLEAN NOT NULL DEFAULT FALSE,
    manager_approved_at TIMESTAMPTZ,
    manager_decision_note TEXT,
    hr_director_approved BOOLEAN NOT NULL DEFAULT FALSE,
    hr_director_approved_at TIMESTAMPTZ,
    hr_director_decision_note TEXT,
    final_status final_status NOT NULL DEFAULT 'pending',
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    FOREIGN KEY (application_id, candidate_id, job_post_id, job_post_version)
        REFERENCES applications(id, candidate_id, job_post_id, job_post_version),
    CHECK (
        final_status <> 'hired'
        OR (
            manager_approved
            AND hr_director_approved
            AND manager_approved_at IS NOT NULL
            AND hr_director_approved_at IS NOT NULL
        )
    ),
    CHECK (
        final_status <> 'rejected'
        OR (
            NOT manager_approved
            AND NOT hr_director_approved
            AND manager_approved_at IS NOT NULL
            AND hr_director_approved_at IS NOT NULL
        )
    )
);
