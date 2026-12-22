CREATE TABLE IF NOT EXISTS search_strategy_types (
    code TEXT PRIMARY KEY,
    label TEXT NOT NULL
);

INSERT INTO search_strategy_types (code, label) VALUES
    ('internal_posting', 'Internal job posting'),
    ('job_board', 'Job boards'),
    ('professional_network', 'Professional networks'),
    ('recruitment_firm', 'Specialized recruitment firm')
ON CONFLICT (code) DO NOTHING;
