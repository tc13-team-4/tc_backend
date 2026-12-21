CREATE TABLE IF NOT EXISTS manager_requests (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    manager_id UUID NOT NULL REFERENCES accounts(id),
    job_title VARCHAR(255) NOT NULL,
    job_responsibility TEXT NOT NULL,
    required_skills TEXT[] NOT NULL,
    number_of_positions INT NOT NULL CHECK (number_of_positions > 0),
    additional_info TEXT,
    status request_status NOT NULL DEFAULT 'pending',
    returned_reason TEXT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
