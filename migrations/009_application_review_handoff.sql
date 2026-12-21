ALTER TYPE review_status ADD VALUE IF NOT EXISTS 'pending_manager';

ALTER TABLE application_reviews
    ADD COLUMN IF NOT EXISTS advancement_documents JSONB;
