INSERT INTO accounts (id, name, email, password, role) VALUES
    ('10000000-0000-4000-8000-000000000001', 'Ines', 'ines@gmail.com', '$2b$12$InQzm2dC05fwSHoyjv0AYushZ.cBIy1Jo.699IuKmsWTpNxRwEbOC', 'internal_recruiter'),
    ('10000000-0000-4000-8000-000000000002', 'Nassim', 'nassim@gmail.com', '$2b$12$InQzm2dC05fwSHoyjv0AYushZ.cBIy1Jo.699IuKmsWTpNxRwEbOC', 'hiring_manager'),
    ('10000000-0000-4000-8000-000000000003', 'Samira', 'samira@gmail.com', '$2b$12$InQzm2dC05fwSHoyjv0AYushZ.cBIy1Jo.699IuKmsWTpNxRwEbOC', 'hr_director'),
    ('10000000-0000-4000-8000-000000000004', 'Mehdi', 'mehdi@gmail.com', '$2b$12$InQzm2dC05fwSHoyjv0AYushZ.cBIy1Jo.699IuKmsWTpNxRwEbOC', 'operational_assessor'),
    ('10000000-0000-4000-8000-000000000005', 'Sarah', 'sarah@gmail.com', '$2b$12$InQzm2dC05fwSHoyjv0AYushZ.cBIy1Jo.699IuKmsWTpNxRwEbOC', 'candidate'),
    ('10000000-0000-4000-8000-000000000006', 'Yasser', 'yasser@gmail.com', '$2b$12$InQzm2dC05fwSHoyjv0AYushZ.cBIy1Jo.699IuKmsWTpNxRwEbOC', 'candidate')
ON CONFLICT (email) DO NOTHING;
