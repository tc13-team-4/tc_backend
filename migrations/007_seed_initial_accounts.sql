INSERT INTO accounts (id, name, email, password, role) VALUES
    ('10000000-0000-4000-8000-000000000001', 'Ines', 'ines@gmail.com', '$2b$12$w3iVK87btgHFBf20xuQZIOCf72k8ai5Z8ucnqJVm7ljmad9Wxdxuq', 'internal_recruiter'),
    ('10000000-0000-4000-8000-000000000002', 'Nassim', 'nassim@gmail.com', '$2b$12$pWZk/OhaDWfhRLQfztni8uBCBi.BAdzT1vOU9tcCT/8/3BF7tpHNq', 'hiring_manager'),
    ('10000000-0000-4000-8000-000000000003', 'Samira', 'samira@gmail.com', '$2b$12$MS5NGwu6tLbTMMr3MMVUQOkFZwsiSjeY8UEKDrknjEx2ryzd.KdkS', 'hr_director'),
    ('10000000-0000-4000-8000-000000000004', 'Mehdi', 'mehdi@gmail.com', '$2b$12$NEYf/lTQCVc.bUFIXnRcHOnR3B3gI.1hpWpnng3crLnT.wOgkbVxO', 'operational_assessor'),
    ('10000000-0000-4000-8000-000000000005', 'Sarah', 'sarah@gmail.com', '$2b$12$62jzDzWKorOo1HpfkP/t6uZnm5UuVQCvlsueBqVlJE8V2Q8HJ8CkO', 'candidate'),
    ('10000000-0000-4000-8000-000000000006', 'Yasser', 'yasser@gmail.com', '$2b$12$XQdOouq3KfdvTPEn1bF.zO00g0csydUgTUwRRlh4b.MU7Y4Xl3nvm', 'candidate')
ON CONFLICT (email) DO NOTHING;
