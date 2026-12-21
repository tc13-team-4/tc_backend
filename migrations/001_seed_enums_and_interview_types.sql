-- Create PostgreSQL enum types before tables that reference them.

CREATE TYPE account_role AS ENUM (
  'hiring_manager', 'hr_director', 'internal_recruiter',
  'internal_evaluator', 'operational_assessor', 'candidate'
);

CREATE TYPE request_status AS ENUM (
  'pending', 'approved', 'rejected', 'returned_for_clarification'
);

CREATE TYPE strategy_status AS ENUM (
  'draft', 'pending_approval', 'approved', 'rejected'
);

CREATE TYPE review_status AS ENUM (
  'reviewed', 'advanced', 'rejected'
);

CREATE TYPE round_status AS ENUM (
  'planning', 'scheduled', 'in_progress', 'completed'
);

CREATE TYPE interview_status AS ENUM (
  'scheduled', 'not_scheduled'
);

CREATE TYPE summary_status AS ENUM (
  'draft', 'submitted_to_hr'
);

CREATE TYPE final_status AS ENUM (
  'pending', 'hired', 'rejected', 'additional_eval_required'
);

CREATE TYPE candidate_app_status AS ENUM (
  'submitted', 'under_review', 'shortlisted',
  'interview_scheduled', 'interview_in_progress',
  'evaluations_complete', 'final_decision_pending',
  'hired', 'rejected'
);

CREATE TABLE IF NOT EXISTS interview_types (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  name VARCHAR(100) NOT NULL UNIQUE,
  description TEXT NOT NULL
);

INSERT INTO interview_types (id, name, description) VALUES
  (gen_random_uuid(), 'technical', 'Technical skills assessment interview'),
  (gen_random_uuid(), 'behavioral', 'Behavioral and situational interview'),
  (gen_random_uuid(), 'culture_fit', 'Culture and values alignment interview'),
  (gen_random_uuid(), 'system_design', 'System design and architecture interview'),
  (gen_random_uuid(), 'coding', 'Live coding and problem-solving interview'),
  (gen_random_uuid(), 'final_round', 'Final executive/leadership interview')
ON CONFLICT (name) DO NOTHING;
