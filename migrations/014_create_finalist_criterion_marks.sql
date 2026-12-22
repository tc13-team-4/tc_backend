-- B11: Hiring Manager and HR Director per-finalist, per-criterion marks
-- with private drafts, whole-number 0-100 percentages, and attributed revisions.

ALTER TABLE applications
    ADD COLUMN evidence_revision INT NOT NULL DEFAULT 1 CHECK (evidence_revision >= 1);

DO $$ BEGIN
  CREATE TYPE criterion_mark_status AS ENUM ('draft', 'submitted');
EXCEPTION WHEN duplicate_object THEN NULL;
END $$;

-- Current state per (application, criterion, author).
-- Assessor scores remain untouched in the separate `evaluations` table.
CREATE TABLE IF NOT EXISTS finalist_criterion_marks (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    application_id UUID NOT NULL REFERENCES applications(id) ON DELETE CASCADE,
    criterion VARCHAR(255) NOT NULL CHECK (btrim(criterion) <> ''),
    author_id UUID NOT NULL REFERENCES accounts(id),
    author_role account_role NOT NULL CHECK (author_role IN ('hiring_manager', 'hr_director')),
    status criterion_mark_status NOT NULL,
    percentage SMALLINT NULL CHECK (percentage IS NULL OR (percentage >= 0 AND percentage <= 100)),
    note TEXT NULL,
    evidence_revision INT NOT NULL CHECK (evidence_revision >= 1),
    current_revision INT NOT NULL CHECK (current_revision >= 1),
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    CONSTRAINT uq_finalist_mark_app_criterion_author UNIQUE (application_id, criterion, author_id),
    CONSTRAINT chk_finalist_mark_submitted_complete CHECK (
        status <> 'submitted'
        OR (percentage IS NOT NULL AND note IS NOT NULL AND btrim(note) <> '')
    )
);

-- Append-only revision history preserving author, role, date, application,
-- criterion, and evidence revision for every draft save and submission.
CREATE TABLE IF NOT EXISTS finalist_criterion_mark_revisions (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    mark_id UUID NOT NULL REFERENCES finalist_criterion_marks(id) ON DELETE CASCADE,
    revision_number INT NOT NULL CHECK (revision_number >= 1),
    application_id UUID NOT NULL REFERENCES applications(id) ON DELETE CASCADE,
    criterion VARCHAR(255) NOT NULL CHECK (btrim(criterion) <> ''),
    author_id UUID NOT NULL REFERENCES accounts(id),
    author_role account_role NOT NULL CHECK (author_role IN ('hiring_manager', 'hr_director')),
    status criterion_mark_status NOT NULL,
    percentage SMALLINT NULL CHECK (percentage IS NULL OR (percentage >= 0 AND percentage <= 100)),
    note TEXT NULL,
    evidence_revision INT NOT NULL CHECK (evidence_revision >= 1),
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    CONSTRAINT uq_finalist_mark_revision UNIQUE (mark_id, revision_number),
    CONSTRAINT chk_finalist_mark_rev_submitted_complete CHECK (
        status <> 'submitted'
        OR (percentage IS NOT NULL AND note IS NOT NULL AND btrim(note) <> '')
    )
);

CREATE INDEX IF NOT EXISTS idx_finalist_marks_app_criterion
    ON finalist_criterion_marks (application_id, criterion);

CREATE INDEX IF NOT EXISTS idx_finalist_marks_author
    ON finalist_criterion_marks (author_id);

CREATE INDEX IF NOT EXISTS idx_finalist_mark_revisions_app_criterion
    ON finalist_criterion_mark_revisions (application_id, criterion, created_at, revision_number);

CREATE INDEX IF NOT EXISTS idx_finalist_mark_revisions_mark
    ON finalist_criterion_mark_revisions (mark_id, revision_number);
