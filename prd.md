# Product Requirements Document — Doxa Recruitment Platform (Backend API)

**Project:** Training Camp XIII — Recruitment System for Doxa  
**Tech Stack:** Axum (Rust) + PostgreSQL  
**Auth:** JWT (access + refresh tokens), bcrypt password hashing  
**Role-Based Access Control:** Every endpoint enforces `Account.role`

---

## 1. Context from TC XIII Specifications

Doxa identified challenges in their recruitment process: information is scattered, decisions are poorly documented, teams struggle to coordinate, and access to confidential candidate data is poorly controlled. This system must digitize the full recruitment workflow from the manager's initial request through the HR Director's final decision.

**6 distinct spaces required:** hiring_manager, hr_director, internal_recruiter, internal_evaluator, operational_assessor, candidate.

**Out of scope:** External job posting and external application collection. Resumes are already available and linked to job postings.

---

## 2. 9-Stage Recruitment Process Flow

| # | Stage | Owner |
|---|-------|-------|
| 1 | **Identification of the Need** | Manager submits hiring request (job responsibilities, required skills, number of positions) |
| 2 | **Review and Launch** | HR Director reviews request, consults manager if needed, approves or denies |
| 3 | **Defining the Profile** | Internal Recruiter drafts job posting based on approved manager request |
| 4 | **Search Strategy and Distribution** | Internal Recruiter proposes search methods (internal, job boards, professional networks, specialized firm), HR Director approves |
| 5 | **Receiving Applications** | Internal Recruiter receives, records, and links applications by job opening (resume + supporting documents) |
| 6 | **Preliminary Screening** | Internal Recruiter reviews applications against the desired profile, decides whether to advance/reject or refer to the hiring manager, and may attach supporting document links |
| 7 | **Candidate Evaluation** | Internal Evaluator designates operational evaluators, schedules interviews. Candidate confirms or requests alternative. Evaluators conduct interviews/tests, record results on evaluation form. |
| 8 | **Summary of Evaluations** | Internal Recruiter compiles reports, test results, evaluations. Compares candidates based on job criteria. Forwards to HR Director. |
| 9 | **Final Decision** | HR Director AND Manager review. Both must approve. If additional evaluations needed, process loops. Ends when HR Director records the approved decision. |

---

## 3. Database Schema

### 3.1 `accounts` — Login entity for every stakeholder

| Column       | Type           | Constraints                          |
|--------------|----------------|--------------------------------------|
| id           | UUID           | PK, default gen_random_uuid()        |
| name         | VARCHAR(255)   | NOT NULL                             |
| email        | VARCHAR(255)   | NOT NULL, UNIQUE                     |
| password     | VARCHAR(255)   | NOT NULL (bcrypt hash)               |
| role         | account_role   | NOT NULL, CHECK IN 6 roles           |
| created_at   | TIMESTAMPTZ    | default now()                        |
| updated_at   | TIMESTAMPTZ    | default now()                        |

**Role enum values:** `hiring_manager`, `hr_director`, `internal_recruiter`, `internal_evaluator`, `operational_assessor`, `candidate`

---

### 3.2 `manager_requests` — Step 1: Manager identifies staffing need

| Column                | Type           | Constraints                          |
|-----------------------|----------------|--------------------------------------|
| id                    | UUID           | PK                                   |
| manager_id            | UUID           | FK → accounts.id, NOT NULL           |
| job_title             | VARCHAR(255)   | NOT NULL                             |
| job_responsibility    | TEXT           | NOT NULL                             |
| required_skills       | TEXT[]         | NOT NULL                             |
| number_of_positions   | INT            | NOT NULL, CHECK > 0                  |
| additional_info       | TEXT           | NULL — optional context (why hiring, location, etc.) |
| status                | request_status | NOT NULL                             |
| returned_reason       | TEXT           | NULL — why HR returned the request   |
| created_at            | TIMESTAMPTZ    | default now()                        |
| updated_at            | TIMESTAMPTZ    | default now()                        |

**`request_status` enum:** `pending`, `approved`, `rejected`, `returned_for_clarification`

**Process rule:** Manager submits → HR Director reviews → approves / rejects / returns for clarification (with reason). When returned, manager can resubmit with updates.

---

### 3.3 `job_posts` — Step 3: Internal Recruiter drafts job posting from approved request

| Column                | Type           | Constraints                          |
|-----------------------|----------------|--------------------------------------|
| id                    | UUID           | PK                                   |
| manager_request_id    | UUID           | FK → manager_requests.id, UNIQUE     |
| recruiter_id          | UUID           | FK → accounts.id (internal_recruiter), NOT NULL |
| title                 | VARCHAR(255)   | NOT NULL                             |
| description           | TEXT           | NOT NULL                             |
| location              | VARCHAR(255)   | NOT NULL                             |
| qualifications        | TEXT           | NOT NULL — must-have requirements    |
| terms_of_employment   | TEXT           | NULL — salary, type, schedule        |
| search_methods        | JSONB          | NOT NULL — array of {type, provider, url, description} |
| search_methods_status | strategy_status | NOT NULL, default `draft`            |
| search_methods_approved_by | UUID      | FK → accounts.id (hr_director), NULL |
| search_methods_approved_at | TIMESTAMPTZ | NULL                               |
| version               | INT            | NOT NULL, Default 1                  |
| is_active             | BOOLEAN        | Default TRUE                         |
| created_at            | TIMESTAMPTZ    | default now()                        |
| updated_at            | TIMESTAMPTZ    | default now()                        |

**Process rule:** 
Every time the recruiter updates a job post (title, description, qualifications, etc.), `version` is incremented by 1. This tracks which version of the posting each applicant applied to.
Only created from an `approved` manager_request. Recruiter edits increment `version`. Search-method edits reset `search_methods_status` to `pending_approval` and clear the previous HR approval; HR approval records the director and timestamp. Only approved search methods are implemented.

**Identity and version rule:** A job post and its version are the context for the whole application process. Candidate identity is represented by `candidate_id`; an application, represented by `applications.id`, is the unique submission of that candidate to one specific job-post version. The application and every downstream record must remain tied to the same `job_post_id` and `job_post_version`. This prevents two applications by the same candidate on different versions of the post from being merged or assigned to the wrong interview.

---

### 3.4 Search methods — Step 4: Recruiter proposes methods on the job post

Search methods are stored in the `job_posts.search_methods` JSONB field as an array of `{type, provider, url, description}` objects. Their approval lifecycle is tracked by `job_posts.search_methods_status` (`draft`, `pending_approval`, `approved`, or `rejected`), with the approving HR Director and timestamp recorded on the job post.

**Process rule:** Recruiter submits methods → status becomes `pending_approval` → HR Director approves or rejects. Editing methods clears prior approval and returns them to `pending_approval`. Only approved methods are implemented.

---

### 3.5 `applications` — Step 5: Applications received and filed by job opening

| Column            | Type           | Constraints                          |
|-------------------|----------------|--------------------------------------|
| id                | UUID           | PK                                   |
| job_post_id       | UUID           | FK → job_posts.id, NOT NULL          |
| job_post_version  | INT            | NOT NULL — snapshot of job_posts.version at application time |
| candidate_id      | UUID           | FK → accounts.id, NOT NULL           |
| resume_url        | TEXT           | NOT NULL (S3/minio URL)              |
| documents         | JSONB          | Default `'[]'` — [{name, url, uploaded_at}] |
| submitted_at      | TIMESTAMPTZ    | default now()                        |
| created_at        | TIMESTAMPTZ    | default now()                        |
| updated_at        | TIMESTAMPTZ    | default now()                        |

**Process note:** Applications come from external sources already in the system. The recruiter receives and files them. The `job_post_version` column snapshots the `job_posts.version` at application time so we always know which version of the posting each candidate applied to.

**Versioning example:** A candidate applies to version 1 of a job post. The recruiter later updates the qualifications and bumps the version to 2. New applicants apply against version 2. The original candidate's application still references version 1.

**Uniqueness and reuse rule:** The application key is `(candidate_id, job_post_id, job_post_version)`. A candidate may have multiple applications for the same job post only when they are for different versions; records for different versions must never be combined. The system must not create a second application for the same candidate, job-post, and version unless an explicit reapplication process is added. In that case, reapplication must create a new application with a distinct `applications.id` and retain a reference to the prior application.

---

### 3.6 `application_reviews` — Step 6: Preliminary screening

| Column              | Type           | Constraints                          |
|---------------------|----------------|--------------------------------------|
| id                  | UUID           | PK                                   |
| application_id      | UUID           | FK → applications.id, UNIQUE, NOT NULL |
| reviewer_id         | UUID           | FK → accounts.id (internal_recruiter or hiring_manager), NOT NULL |
| status              | review_status  | NOT NULL                             |
| advancement_documents | JSONB        | NULL — links to application documents supporting advancement |
| created_at          | TIMESTAMPTZ    | default now()                        |
| updated_at          | TIMESTAMPTZ    | default now()                        |

**`review_status` enum:** `not_reviewed`, `pending_manager`, `advanced`, `rejected`

**Process rule:** An application without a review has state `not_reviewed`. The Internal Recruiter decides whether to advance or reject an application. The recruiter may instead refer it to the Hiring Manager, setting `pending_manager`; only the Hiring Manager responsible for the job request can then decide `advanced` or `rejected`. Only `advanced` applications proceed to Step 7. `advancement_documents` may be null; if provided, links must refer to the application's CV or supporting documents. Recruiters do not record scores or screening notes.

---

### 3.7 `evaluation_rounds` — Step 7: Internal Evaluator organizes evaluations

| Column              | Type           | Constraints                          |
|---------------------|----------------|--------------------------------------|
| id                  | UUID           | PK                                   |
| application_review_id| UUID          | FK → application_reviews.id, NOT NULL|
| job_post_id         | UUID           | FK → job_posts.id, NOT NULL          |
| job_post_version    | INT            | NOT NULL — snapshot from the application |
| coordinator_id      | UUID           | FK → accounts.id (internal_evaluator), NOT NULL |
| interview_type_id   | UUID           | FK → interview_types.id, NOT NULL    |
| status              | round_status   | NOT NULL                             |
| created_at          | TIMESTAMPTZ    | default now()                        |
| updated_at          | TIMESTAMPTZ    | default now()                        |

**`round_status` enum:** `planning`, `scheduled`, `in_progress`, `completed`

**Process rule:** An evaluation round is tied to an advanced application through `application_review_id`. It must inherit and retain the application review's `job_post_id` and `job_post_version`. The round must not be reused across applications, and especially not across two versions of the same job post.

---

### 3.8 `interviews` — Step 7: Scheduled interviews with candidates

| Column              | Type           | Constraints                          |
|---------------------|----------------|--------------------------------------|
| id                  | UUID           | PK                                   |
| round_id            | UUID           | FK → evaluation_rounds.id, NOT NULL  |
| application_id      | UUID           | FK → applications.id, NOT NULL       |
| candidate_id        | UUID           | FK → accounts.id, NOT NULL           |
| job_post_id         | UUID           | FK → job_posts.id, NOT NULL          |
| job_post_version    | INT            | NOT NULL — snapshot from the application |
| interview_type_id   | UUID           | FK → interview_types.id, NOT NULL    |
| scheduled_at        | TIMESTAMPTZ    | NOT NULL                             |
| status              | interview_status | NOT NULL                            |
| location            | VARCHAR(255)   | NULL — physical or virtual address   |
| type                | VARCHAR(100)   | NULL — e.g., 'technical', 'behavioral', 'HR' |
| created_at          | TIMESTAMPTZ    | default now()                        |
| updated_at          | TIMESTAMPTZ    | default now()                        |

**`interview_status` enum:** `scheduled`, `not_scheduled`

**Process rule:** When an interview is scheduled, status = `scheduled`. The internal evaluator / recruiter is responsible for rescheduling if needed — no separate tracking table.

**Interview identity rule:** `application_id` is the required workflow identity for an interview. `candidate_id` is derived from the referenced application and must match it. The interview must also match the referenced application's `job_post_id` and `job_post_version`; API and database operations must reject mismatches. The same candidate may appear in separate interviews for separate applications, but each interview belongs to exactly one application and one posting version.

---

### 3.9 `evaluations` — Step 7: Operational Assessor evaluates candidate

| Column              | Type           | Constraints                          |
|---------------------|----------------|--------------------------------------|
| id                  | UUID           | PK                                   |
| interview_id        | UUID           | FK → interviews.id, NOT NULL, UNIQUE |
| evaluator_id        | UUID           | FK → accounts.id (operational_assessor), NOT NULL |
| skill_assessed      | VARCHAR(255)   | NOT NULL — e.g., 'software_architecture', 'database_skills' |
| score               | INT            | NULL — rubric score                  |
| max_score           | INT            | Default 10                           |
| observations        | TEXT           | NOT NULL — assessor's detailed notes |
| reasoning           | TEXT           | NOT NULL — why this score/assessment |
| overall_assessment  | VARCHAR(50)    | NULL — 'excellent', 'good', 'average', 'poor' |
| created_at          | TIMESTAMPTZ    | default now()                        |
| updated_at          | TIMESTAMPTZ    | default now()                        |

**Process rule:** Each operational_assessor evaluates specific skills. They fill out a rubric with scores, observations, and reasoning. The reasoning field is mandatory — the assessor must explain the rationale behind their score.

**Identity rule:** An evaluation is reached through `interview_id`; it therefore belongs to exactly one application and posting version. Evaluation results must not be merged between separate applications even when both applications share the same `candidate_id`.

---

### 3.10 `evaluation_summaries` — Step 8: Recruiter compiles evaluations

| Column              | Type           | Constraints                          |
|---------------------|----------------|--------------------------------------|
| id                  | UUID           | PK                                   |
| application_review_id| UUID          | FK → application_reviews.id, NOT NULL|
| job_post_id         | UUID           | FK → job_posts.id, NOT NULL          |
| job_post_version    | INT            | NOT NULL — snapshot from the application |
| compiled_by         | UUID           | FK → accounts.id (internal_recruiter), NOT NULL |
| summary             | TEXT           | NOT NULL — recruiter's comparison notes |
| ranking             | INT            | NULL — candidate's rank (1 = best)   |
| recommendation      | VARCHAR(50)    | NULL — 'hire', 'no_hire', 'needs_more' |
| status              | summary_status | NOT NULL                             |
| created_at          | TIMESTAMPTZ    | default now()                        |
| updated_at          | TIMESTAMPTZ    | default now()                        |

**`summary_status` enum:** `draft`, `submitted_to_hr`

**Process rule:** Recruiter compiles all assessments, compares candidates against job criteria, forwards to HR Director.

**Identity rule:** The summary must belong to one application and retain that application's `job_post_id` and `job_post_version`. Evaluations from different applications or versions must not be merged into one summary.

---

### 3.11 `final_decisions` — Step 9: HR Director AND Manager must approve

| Column              | Type           | Constraints                          |
|---------------------|----------------|--------------------------------------|
| id                  | UUID           | PK                                   |
| evaluation_summary_id| UUID         | FK → evaluation_summaries.id, NOT NULL |
| job_post_id         | UUID           | FK → job_posts.id, NOT NULL          |
| job_post_version    | INT            | NOT NULL — snapshot from the application |
| candidate_id        | UUID           | FK → accounts.id, NOT NULL           |
| application_review_id| UUID          | FK → application_reviews.id, NOT NULL|
| manager_approved    | BOOLEAN        | Default FALSE                        |
| manager_approved_at | TIMESTAMPTZ    | NULL                                 |
| manager_decision_note| TEXT          | NULL                                 |
| hr_director_approved| BOOLEAN        | Default FALSE                        |
| hr_director_approved_at | TIMESTAMPTZ | NULL                               |
| hr_director_decision_note| TEXT     | NULL                                 |
| final_status        | VARCHAR(50)    | NOT NULL — 'pending', 'hired', 'rejected', 'additional_eval_required' |
| created_at          | TIMESTAMPTZ    | default now()                        |
| updated_at          | TIMESTAMPTZ    | default now()                        |

**`final_status` enum:** `pending`, `hired`, `rejected`, `additional_eval_required`

**Process rule:** BOTH HR Director AND Manager must approve. If either rejects → candidate rejected. If both approve → hired. If disagreement → HR Director may request additional interview or decide not to hire anyone.

**Identity rule:** Final decisions must match the application and posting version of their evaluation summary and application review. The same candidate can receive separate decisions for separate applications and versions; `candidate_id` alone must never identify or update a final decision.

---

### 3.12 `stage_requests` (Audit Trail) — Record all decisions, authors, and dates

| Column              | Type           | Constraints                          |
|---------------------|----------------|--------------------------------------|
| id                  | UUID           | PK                                   |
| entity_type         | VARCHAR(50)    | NOT NULL — e.g., 'manager_request', 'application', 'interview' |
| entity_id           | UUID           | NOT NULL                             |
| stage               | VARCHAR(100)   | NOT NULL — the stage transition       |
| changed_by          | UUID           | FK → accounts.id                     |
| changed_at          | TIMESTAMPTZ    | default now()                        |
| note                | TEXT           | NULL — context for the change         |

**Process rule:** Every status change across all entities is automatically logged here. HR Director must be able to reconstruct the full history of any hiring process.

---

### 3.13 `interview_types` — Types of interviews (technical, behavioral, etc.)

| Column              | Type           | Constraints                          |
|---------------------|----------------|--------------------------------------|
| id                  | UUID           | PK                                   |
| name                | VARCHAR(100)   | NOT NULL, UNIQUE                     |
| description         | TEXT           | NULL                                 |
| created_at          | TIMESTAMPTZ    | default now()                        |

---

### 3.14 `questions` — Questions for interview types

| Column              | Type           | Constraints                          |
|---------------------|----------------|--------------------------------------|
| id                  | UUID           | PK                                   |
| interview_type_id   | UUID           | FK → interview_types.id, NOT NULL    |
| statement           | TEXT           | NOT NULL                             |
| order_index         | INT            | Default 0                            |
| created_at          | TIMESTAMPTZ    | default now()                        |

---

### 3.15 `candidate_applications` — Candidate's view of their applications

| Column              | Type           | Constraints                          |
|---------------------|----------------|--------------------------------------|
| id                  | UUID           | PK                                   |
| candidate_id        | UUID           | FK → accounts.id, NOT NULL           |
| application_id      | UUID           | FK → applications.id, NOT NULL       |
| job_post_id         | UUID           | FK → job_posts.id, NOT NULL          |
| job_post_version    | INT            | NOT NULL — snapshot from the application |
| status              | candidate_app_status | NOT NULL                       |
| last_updated        | TIMESTAMPTZ    | default now()                        |

**`candidate_app_status` enum:** `submitted`, `under_review`, `shortlisted`, `interview_scheduled`, `interview_in_progress`, `evaluations_complete`, `final_decision_pending`, `hired`, `rejected`

**Uniqueness rule:** `candidate_applications` is one candidate-facing view record per `application_id`; it must not be keyed or grouped only by `(candidate_id, job_post_id)`. Candidate and recruiter APIs must return `application_id` and `job_post_version` so a candidate's submissions to different versions remain distinguishable.

---

## 4. PostgreSQL Enum Types

```sql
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
  'not_reviewed', 'pending_manager', 'advanced', 'rejected'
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
```

---

## 5. ER Diagram (Key Relationships)

```
accounts ─┬── (N) manager_requests (manager_id)
          ├── (N) job_posts (recruiter_id, search_methods_approved_by)
          ├── (N) applications (candidate_id)
          ├── (N) application_reviews (reviewer_id)
          ├── (N) evaluation_rounds (coordinator_id)
          ├── (N) interviews (candidate_id, interviewer)
          ├── (N) evaluations (evaluator_id)
          ├── (N) evaluation_summaries (compiled_by)
          ├── (N) final_decisions (manager_approved_by, hr_director_approved_by)
          └── (N) stage_requests (changed_by)

manager_requests (1) ─── (0..1) job_posts

job_posts (1) ─── (N) applications (via job_post_id + version snapshot)
job_posts (1) ─── (N) application_reviews
job_posts (1) ─── (N) evaluation_rounds
job_posts (1) ─── (N) final_decisions

applications (1) ─── (0..1) application_reviews
applications (1) ─── (N) interviews
applications (1) ─── (N) candidate_applications

application_reviews (1) ─── (N) evaluations
application_reviews (1) ─── (1) evaluation_summaries

evaluation_rounds (1) ─── (N) interviews

interview_types (1) ─── (N) questions
interview_types (1) ─── (N) interviews
interview_types (1) ─── (N) evaluation_rounds

final_decisions (1) ─── (1) evaluation_summaries (via eval_summary)
```

---

## 6. API Endpoints

### 6.1 Auth Module

| Method | Path | Description | Access |
|--------|------|-------------|--------|
| POST | `/api/v1/auth/login` | Authenticate, return JWT tokens | Public |
| POST | `/api/v1/auth/refresh` | Refresh access token | Public (with refresh token) |
| POST | `/api/v1/auth/logout` | Invalidate refresh token | Authenticated |

Accounts are provisioned through database migrations; public self-registration is not supported.

**POST `/api/v1/auth/login`**
```
Request:  { email, password }
Response: { id, name, role, access_token, refresh_token }
```

**POST `/api/v1/auth/refresh`**
```
Header: Authorization: Bearer <refresh_token>
Response: { access_token, refresh_token }
```

---

### 6.2 Manager Requests (Steps 1–2)

| Method | Path | Description | Roles |
|--------|------|-------------|-------|
| POST | `/api/v1/manager-requests` | Submit hiring request | hiring_manager |
| GET | `/api/v1/manager-requests` | List requests (filtered) | hiring_manager (own), hr_director (all) |
| GET | `/api/v1/manager-requests/:id` | Get request details | Creator, hr_director |
| PUT | `/api/v1/manager-requests/:id` | Update request (when pending/returned) | hiring_manager (creator), hr_director |
| POST | `/api/v1/manager-requests/:id/approve` | Approve → unlocks job_post creation | hr_director |
| POST | `/api/v1/manager-requests/:id/reject` | Reject request | hr_director |
| POST | `/api/v1/manager-requests/:id/return` | Return for clarification | hr_director |

**POST `/api/v1/manager-requests`**
```
Request:  {
  job_title: "Senior Backend Developer",
  job_responsibility: "Lead backend development for...",
  required_skills: ["Rust", "Axum", "PostgreSQL", "System Design"],
  number_of_positions: 3,
  additional_info: "New contracts in western region, need before next quarter"
}
Response: { id, manager_id, job_title, status: "pending", ... }
```

**POST `/api/v1/manager-requests/:id/approve`**
```
Request:  { note: "Approved, proceed with job posting." }
Response: { id, status: "approved", approved_at: "..." }
```
→ Allows an internal recruiter to create a `job_post` from the approved request.

**POST `/api/v1/manager-requests/:id/return`**
```
Request:  { reason: "Please clarify why this role is needed and distinguish essential vs. learnable skills." }
Response: { id, status: "returned_for_clarification", returned_reason: "..." }
```

---

### 6.3 Job Posts (Step 3)

| Method | Path | Description | Roles |
|--------|------|-------------|-------|
| POST | `/api/v1/job-posts` | Create from an approved manager request | internal_recruiter |
| GET | `/api/v1/job-posts` | List job posts (paginated) | All |
| GET | `/api/v1/job-posts/:id` | Get job post details | All |
| GET | `/api/v1/job-posts/:id/history` | Revision history | hr_director, internal_recruiter |
| PUT | `/api/v1/job-posts/:id` | Update job post details | internal_recruiter |
| PUT | `/api/v1/job-posts/:id/search-methods` | Replace search methods; resets approval to pending | internal_recruiter |
| PATCH | `/api/v1/job-posts/:id/toggle-active` | Activate/deactivate posting | hr_director |

**PUT `/api/v1/job-posts/:id`**
```
Request:  {
  title: "Senior Rust Backend Developer",
  description: "Build and maintain the recruitment platform backend...",
  location: "Oran, Algeria",
  qualifications: "3+ years experience, fluency in French and English, CRM knowledge preferred",
  terms_of_employment: "Full-time, competitive salary"
}
Response: { id, title, description, location, qualifications, terms_of_employment, version: 2, updated_at }
```
On update: `version` is incremented by 1.

**POST `/api/v1/job-posts`**
```
Request:  { manager_request_id: "uuid", location: "Oran, Algeria", terms_of_employment: "Full-time" }
Response: { id, manager_request_id, title, description, qualifications, search_methods: [], search_methods_status: "draft", version: 1, ... }
```
The title, description, and qualifications are initialized from the approved manager request. A request can produce only one job post.

---

### 6.4 Search Methods (Step 4)

| Method | Path | Description | Roles |
|--------|------|-------------|-------|
| PUT | `/api/v1/job-posts/:id/search-methods` | Submit or revise methods (status becomes pending_approval) | internal_recruiter |
| POST | `/api/v1/job-posts/:id/search-methods/approve` | Approve pending methods | hr_director |
| POST | `/api/v1/job-posts/:id/search-methods/reject` | Reject pending methods | hr_director |

**PUT `/api/v1/job-posts/:id/search-methods`**
```
Request:  {
  methods: [
    { "type": "internal", "description": "Internal company board posting" },
    { "type": "job_board", "provider": "LinkedIn", "url": "https://linkedin.com/jobs/..." },
    { "type": "specialized_firm", "provider": "TopRecruit Agency" }
  ]
}
Response: { id, search_methods_status: "pending_approval", search_methods: [...], ... }
```

---

### 6.5 Applications (Step 5)

| Method | Path | Description | Roles |
|--------|------|-------------|-------|
| POST | `/api/v1/applications` | Create application (record resume and document links) | internal_recruiter |
| GET | `/api/v1/applications` | List applications for a job post (query `job_post_id`) | internal_recruiter, hiring_manager |
| GET | `/api/v1/applications/advanced` | List applications advanced to evaluation (optionally filtered by `job_post_id`) | hr_director |
| GET | `/api/v1/applications/:id` | Get application with documents | internal_recruiter, hr_director |
| DELETE | `/api/v1/applications/:id` | Remove application | internal_recruiter, hr_director |

**POST `/api/v1/applications`**
```
Request: { job_post_id: "uuid", candidate_id: "uuid", resume_url: "https://...", documents: [{ name: "diploma.pdf", url: "https://..." }] }
Response: { id, job_post_id, job_post_version, candidate_id, resume_url, documents: [{ name: "diploma.pdf", url: "https://...", uploaded_at: "..." }], submitted_at }
```

The application creation response must always include `job_post_version`. Filtering or linking applications by candidate alone is insufficient when a candidate has submissions to multiple versions of the same job post.

---

### 6.6 Application Reviews / Screening (Step 6)

| Method | Path | Description | Roles |
|--------|------|-------------|-------|
| GET | `/api/v1/job-posts/:id/applications` | List all applications for a job post | internal_recruiter, hiring_manager |
| GET | `/api/v1/applications/:id/review` | Get screening review | internal_recruiter, hiring_manager |
| PUT | `/api/v1/applications/:id/review` | Decide `advanced`/`rejected` or refer for manager decision | internal_recruiter |
| PUT | `/api/v1/applications/:id/review/manager-decision` | Decide a referred application | hiring_manager (job owner only) |
| GET | `/api/v1/applications/advanced` | List applications advanced to evaluation | hr_director |

**PUT `/api/v1/applications/:id/review`**
```
Request:  { status: "pending_manager" }
OR         { status: "advanced", advancement_documents: ["https://..."] }
OR         { status: "rejected" }
```

The job owner submits `{ status: "advanced", advancement_documents?: [...] }` or `{ status: "rejected" }` to the manager-decision route. Recruiters cannot override an application while it is pending the manager's decision. Advanced applications are eligible for Step 7; the Internal Evaluator creates and coordinates the evaluation round. HR Directors see only advanced applications through the advanced-applications route.

---

### 6.7 Evaluation Rounds (Step 7 — Internal Evaluator)

| Method | Path | Description | Roles |
|--------|------|-------------|-------|
| POST | `/api/v1/evaluation-rounds` | Create evaluation round for advanced candidates | internal_evaluator |
| GET | `/api/v1/evaluation-rounds` | List rounds | internal_evaluator, internal_recruiter |
| GET | `/api/v1/evaluation-rounds/:id` | Get round details | internal_evaluator, internal_recruiter, hr_director |
| PUT | `/api/v1/evaluation-rounds/:id` | Update round | internal_evaluator |

**POST `/api/v1/evaluation-rounds`**
```
Request:  {
  application_review_ids: ["uuid1", "uuid2"],
  interview_type_id: "uuid",
  job_post_id: "uuid"
}
Response: { id, status: "planning", application_review_ids: [...] }
```

---

### 6.8 Interviews (Step 7)

| Method | Path | Description | Roles |
|--------|------|-------------|-------|
| POST | `/api/v1/interviews` | Schedule interview | internal_evaluator, internal_recruiter |
| GET | `/api/v1/interviews` | List interviews (filtered) | internal_evaluator (own), internal_recruiter (all), hr_director (all) |
| GET | `/api/v1/interviews/:id` | Get interview details | Participants, internal_recruiter |
| PUT | `/api/v1/interviews/:id` | Reschedule interview | internal_evaluator, internal_recruiter |
| POST | `/api/v1/interviews/:id/cancel` | Cancel interview | internal_evaluator, internal_recruiter |
| POST | `/api/v1/interviews/:id/start` | Mark as in_progress | internal_evaluator |
| POST | `/api/v1/interviews/:id/complete` | Mark as completed | operational_assessor |

**POST `/api/v1/interviews`**
```
Request:  {
  round_id: "uuid",
  application_id: "uuid",
  interview_type_id: "uuid",
  scheduled_at: "2026-01-15T10:00:00Z",
  location: "Office Oran, Room 3",
  type: "technical"
}
Response: { id, application_id, candidate_id, job_post_id, job_post_version, status: "scheduled", scheduled_at: "..." }
```

To reschedule: use `PUT /api/v1/interviews/:id` with a new `scheduled_at`. Status remains `scheduled` until completed or cancelled.

`candidate_id` and `job_post_id` are returned for display but are not accepted as a substitute for `application_id`. The server derives and validates them from the application. Interview lists must support separate filtering by `job_post_id` and `job_post_version`.

---

### 6.9 Evaluations (Step 7 — Operational Assessors)

| Method | Path | Description | Roles |
|--------|------|-------------|-------|
| POST | `/api/v1/interviews/:id/evaluate` | Submit evaluation | operational_assessor |
| GET | `/api/v1/evaluations/:id` | Get evaluation | operational_assessor, internal_recruiter, hr_director |
| PUT | `/api/v1/evaluations/:id` | Update evaluation | operational_assessor, hr_director |
| GET | `/api/v1/applications/:id/evaluations` | List all evaluations for a candidate | internal_recruiter, hr_director |

**POST `/api/v1/interviews/:id/evaluate`**
```
Request:  {
  skill_assessed: "software_architecture",
  score: 9,
  max_score: 10,
  observations: "Candidate demonstrated deep understanding of microservices and fault tolerance patterns. Handled edge cases well.",
  reasoning: "I value the candidate's systematic approach to problem-solving over getting the exact right answer. Their reasoning was clear even when they missed some details.",
  overall_assessment: "excellent"
}
Response: { id, interview_id, evaluator_id, skill_assessed, score, observations, created_at }
```

---

### 6.10 Evaluation Summaries (Step 8)

| Method | Path | Description | Roles |
|--------|------|-------------|-------|
| GET | `/api/v1/job-posts/:id/candidates` | List candidates with all evaluations, optionally filtered by `job_post_version` | internal_recruiter, hr_director, hiring_manager |
| GET | `/api/v1/candidates/:id/profile` | Full candidate profile, grouped by `application_id` and `job_post_version` | internal_recruiter, hr_director, hiring_manager |
| POST | `/api/v1/applications/:id/evaluation-summary` | Create evaluation summary | internal_recruiter |
| GET | `/api/v1/applications/:id/evaluation-summary` | Get evaluation summary | internal_recruiter, hr_director |
| PUT | `/api/v1/evaluation-summaries/:id` | Update summary | internal_recruiter |

**POST `/api/v1/applications/:id/evaluation-summary`**
```
Request:  {
  summary: "Candidate A (Sarah): Strong technical skills (9/10 architecture, 8/10 DB). Excellent reasoning. 2 evaluators recommended.\n\nCandidate B (Ahmed): Good experience but weaker communication. Mixed evaluator opinions.\n\nCandidate C (Lina): Best overall fit — 3 excellent evaluations, matches all job criteria.",
  ranking: 1,
  recommendation: "hire"
}
Response: { id, job_post_id, compiled_by, summary, ranking, recommendation, status: "submitted_to_hr" }
```

---

### 6.11 Final Decisions (Step 9)

| Method | Path | Description | Roles |
|--------|------|-------------|-------|
| GET | `/api/v1/job-posts/:id/decisions` | List final decisions for a job post | hr_director, hiring_manager |
| POST | `/api/v1/applications/:id/final-decision` | Record manager's decision | hiring_manager |
| POST | `/api/v1/applications/:id/hr-decision` | Record HR Director's decision | hr_director |
| GET | `/api/v1/applications/:id/decision` | Get final decision status | hr_director, hiring_manager, internal_recruiter |

**POST `/api/v1/applications/:id/final-decision`** (Manager)
```
Request:  { decision: "approved", note: "Sarah is the best fit for our team. Her system design skills are exactly what we need." }
Response: { manager_approved: true, manager_approved_at: "...", final_status: "pending_hr_approval" }
```

**POST `/api/v1/applications/:id/hr-decision`** (HR Director)
```
Request:  { decision: "approved", note: "Agree with manager. Sarah has the strongest technical profile and matches all essential criteria." }
Response: { hr_director_approved: true, hr_director_approved_at: "...", final_status: "hired" }
```

If manager and HR Director disagree → HR Director may:
- Request additional interview: `{ decision: "additional_eval", note: "Manager prefers Ahmed. I'd like a practical test for both before deciding." }`
- Overrule and not hire: `{ decision: "no_hire", note: "Neither candidate meets our standards. Let's reopen the search." }`

---

### 6.12 Candidate Portal (Candidate-facing)

| Method | Path | Description | Roles |
|--------|------|-------------|-------|
| GET | `/api/v1/candidate/applications` | List candidate's applications with status | candidate |
| GET | `/api/v1/candidate/applications/:id` | Get application details | candidate |
| GET | `/api/v1/candidate/interviews` | List candidate's interviews, grouped by `application_id` and `job_post_version` | candidate |
| GET | `/api/v1/candidate/interviews/:id` | Get interview details (time, location, type) | candidate |

**GET `/api/v1/candidate/applications`**
```
Response: [
  {
    application_id: "uuid",
    job_post_id: "uuid",
    job_post_version: 1,
    job_post_title: "Senior Rust Backend Developer",
    status: "interview_scheduled",
    last_updated: "2026-01-10T00:00:00Z",
    next_action: "Attend interview on 2026-01-15 at 10:00"
  },
  {
    application_id: "uuid",
    job_post_id: "uuid",
    job_post_version: 2,
    job_post_title: "Digital Marketing Specialist",
    status: "under_review",
    last_updated: "2026-01-05T00:00:00Z",
    next_action: "Awaiting recruiter review"
  }
]
```

---

### 6.13 Interview Types & Questions (Admin)

| Method | Path | Description | Roles |
|--------|------|-------------|-------|
| POST | `/api/v1/interview-types` | Create interview type | hr_director, internal_recruiter |
| GET | `/api/v1/interview-types` | List all types | All |
| GET | `/api/v1/interview-types/:id` | Get type with questions | All |
| PUT | `/api/v1/interview-types/:id` | Update type | hr_director, internal_recruiter |
| DELETE | `/api/v1/interview-types/:id` | Delete type | hr_director |
| POST | `/api/v1/interview-types/:id/questions` | Add question | hr_director, internal_recruiter |
| GET | `/api/v1/interview-types/:id/questions` | List questions for type | All |
| PUT | `/api/v1/questions/:id` | Update question | hr_director, internal_recruiter |
| DELETE | `/api/v1/questions/:id` | Delete question | hr_director |

---

### 6.14 Audit Trail

| Method | Path | Description | Roles |
|--------|------|-------------|-------|
| GET | `/api/v1/audit` | Get audit log (filterable) | hr_director, internal_recruiter |

**GET `/api/v1/audit?entity_type=manager_request&entity_id=uuid`**
```
Response: [
  {
    id: "uuid",
    entity_type: "manager_request",
    stage: "created",
    changed_by: { id: "uuid", name: "Nassim", role: "hiring_manager" },
    changed_at: "2026-01-01T09:00:00Z",
    note: null
  },
  {
    id: "uuid",
    entity_type: "manager_request",
    stage: "returned_for_clarification",
    changed_by: { id: "uuid", name: "Samira", role: "hr_director" },
    changed_at: "2026-01-02T14:00:00Z",
    note: "Please distinguish between essential and learnable skills."
  },
  {
    id: "uuid",
    entity_type: "manager_request",
    stage: "approved",
    changed_by: { id: "uuid", name: "Samira", role: "hr_director" },
    changed_at: "2026-01-03T10:00:00Z",
    note: "Clarified. Approved."
  }
]
```

---

## 7. Global Response Format

### Success
```json
{ "data": { ... }, "message": "Success" }
```

### Paginated
```json
{
  "data": [ ... ],
  "pagination": { "page": 1, "per_page": 20, "total": 150, "total_pages": 8 }
}
```

### Error
```json
{
  "error": {
    "code": "VALIDATION_ERROR",
    "message": "Invalid input",
    "details": [ { "field": "email", "message": "already registered" } ]
  }
}
```

### HTTP Status Codes
| Code | Meaning |
|------|---------|
| 200 | OK |
| 201 | Created |
| 400 | Bad Request / Validation |
| 401 | Unauthorized |
| 403 | Forbidden (wrong role) |
| 404 | Not Found |
| 409 | Conflict |
| 500 | Internal Server Error |

---

## 8. Summary: All Endpoints by Module

| Module | Endpoints | Count |
|--------|-----------|-------|
| Auth | register, login, refresh, logout | 4 |
| Manager Requests | create, list, get, update, approve, reject, return | 7 |
| Job Posts | create, list, get, history, update, update-search-methods, approve-search-methods, reject-search-methods, toggle-active | 9 |
| Applications | create, list, get, delete | 4 |
| Application Reviews | get, update, list-advanced | 3 |
| Evaluation Rounds | create, list, get, update | 4 |
| Interviews | create, list, get, update, cancel, start, complete | 7 |
| Evaluations | create, get, update, list-for-candidate | 4 |
| Evaluation Summaries | create, get, update, list-candidates, get-profile | 5 |
| Final Decisions | get, manager-decide, hr-decide, get-status | 4 |
| Candidate Portal | list-applications, get-application, list-interviews, get-interview | 4 |
| Interview Types | create, list, get, update, delete, add-question, list-questions, update-question, delete-question | 9 |
| Audit | get | 1 |
| **Total** | | **60** |

---

## 9. Implementation Order (Suggested)

1. **Auth** + Accounts CRUD (register, login, JWT)
2. **Manager Requests** — create, approve/reject/return
3. **Job Posts** — create from approved requests, edit, and approve/reject search methods
4. **Search method approval** — HR Director reviews recruiter-submitted methods
5. **Applications** — record resume and document links
6. **Application Reviews** — screening, status not_reviewed/pending_manager/advanced/rejected
7. **Evaluation Rounds** — internal evaluator creates rounds
8. **Interview Types & Questions** — admin setup
9. **Interviews** — schedule, reschedule (via PUT), cancel, start, complete
10. **Evaluations** — assessors submit scores + reasoning
11. **Evaluation Summaries** — recruiter compiles and ranks
12. **Final Decisions** — dual approval (HR Director + Manager)
13. **Audit Trail** — automatic logging on every state change
14. **Candidate Portal** — candidates view their status and interview details
