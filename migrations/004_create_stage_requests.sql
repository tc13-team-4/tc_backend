CREATE TABLE IF NOT EXISTS stage_requests (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    entity_type VARCHAR(50) NOT NULL,
    entity_id UUID NOT NULL,
    stage VARCHAR(100) NOT NULL,
    changed_by UUID REFERENCES accounts(id),
    changed_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    note TEXT
);
