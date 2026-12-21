use axum::body::Body;
use axum::http::{header, Method, Request, StatusCode};
use chrono::Utc;
use http_body_util::BodyExt;
use serde_json::{json, Value};
use sqlx::PgPool;
use tc_project::app::app;
use tc_project::db::pool::create_pool;
use tc_project::models::accounts::AccountRole;
use tc_project::modules::auth::jwt::create_access_token;
use tc_project::state::AppState;
use tower::ServiceExt;
use uuid::Uuid;

const TEST_JWT_SECRET: &str = "test-jwt-secret-for-b11-integration-tests";

struct TestFixture {
    pool: PgPool,
    hm_owner_id: Uuid,
    hm_other_id: Uuid,
    hr_director_id: Uuid,
    recruiter_id: Uuid,
    evaluator_id: Uuid,
    assessor_id: Uuid,
    candidate_id: Uuid,
    manager_request_1_id: Uuid,
    manager_request_2_id: Uuid,
    job_post_1_id: Uuid,
    job_post_2_id: Uuid,
    app_finalist_1_id: Uuid,
    app_finalist_2_id: Uuid,
    app_non_finalist_id: Uuid,
    assessor_evaluation_id: Uuid,
    assessor_score_before: i32,
    assessor_observations_before: String,
    assessor_reasoning_before: String,
}

impl TestFixture {
    async fn setup() -> Self {
        let _ = dotenvy::dotenv();
        let db_url = std::env::var("TEST_DATABASE_URL")
            .or_else(|_| std::env::var("DATABASE_URL"))
            .expect("TEST_DATABASE_URL or DATABASE_URL must be set to run integration tests");

        let pool = create_pool(&db_url)
            .await
            .expect("failed to connect to test database");

        let mut migrator = sqlx::migrate!("./migrations");
        migrator.set_ignore_missing(true);
        migrator
            .run(&pool)
            .await
            .expect("failed to run migrations");

        let hm_owner_id = insert_account(&pool, "HM Owner", AccountRole::HiringManager).await;
        let hm_other_id = insert_account(&pool, "HM Other", AccountRole::HiringManager).await;
        let hr_director_id = insert_account(&pool, "HR Director", AccountRole::HrDirector).await;
        let recruiter_id =
            insert_account(&pool, "Recruiter", AccountRole::InternalRecruiter).await;
        let evaluator_id =
            insert_account(&pool, "Evaluator", AccountRole::InternalEvaluator).await;
        let assessor_id =
            insert_account(&pool, "Assessor", AccountRole::OperationalAssessor).await;
        let candidate_id = insert_account(&pool, "Candidate", AccountRole::Candidate).await;

        let manager_request_1_id = insert_manager_request(&pool, hm_owner_id, "Backend Lead").await;
        let manager_request_2_id =
            insert_manager_request(&pool, hm_other_id, "Frontend Lead").await;

        let job_post_1_id =
            insert_job_post(&pool, manager_request_1_id, recruiter_id, "Backend Lead").await;
        let job_post_2_id =
            insert_job_post(&pool, manager_request_2_id, recruiter_id, "Frontend Lead").await;

        let app_finalist_1_id = insert_application(&pool, job_post_1_id, candidate_id, 2).await;
        let app_finalist_2_id = insert_application(&pool, job_post_2_id, candidate_id, 1).await;
        let app_non_finalist_id = insert_application(&pool, job_post_1_id, candidate_id, 1).await;

        let review_1_id =
            insert_review(&pool, app_finalist_1_id, recruiter_id, "advanced").await;
        let _review_2_id =
            insert_review(&pool, app_finalist_2_id, recruiter_id, "advanced").await;
        let _review_non_finalist_id =
            insert_review(&pool, app_non_finalist_id, recruiter_id, "reviewed").await;

        let interview_type_id: Uuid =
            sqlx::query_scalar("SELECT id FROM interview_types ORDER BY name LIMIT 1")
                .fetch_one(&pool)
                .await
                .expect("seeded interview_types row must exist");

        let round_id: Uuid = sqlx::query_scalar(
            r#"
            INSERT INTO evaluation_rounds (application_review_id, job_post_id, coordinator_id, interview_type_id, status)
            VALUES ($1, $2, $3, $4, 'completed')
            RETURNING id
            "#,
        )
        .bind(review_1_id)
        .bind(job_post_1_id)
        .bind(evaluator_id)
        .bind(interview_type_id)
        .fetch_one(&pool)
        .await
        .expect("failed to insert evaluation_round");

        let interview_id: Uuid = sqlx::query_scalar(
            r#"
            INSERT INTO interviews (round_id, candidate_id, job_post_id, interview_type_id, scheduled_at, status)
            VALUES ($1, $2, $3, $4, $5, 'scheduled')
            RETURNING id
            "#,
        )
        .bind(round_id)
        .bind(candidate_id)
        .bind(job_post_1_id)
        .bind(interview_type_id)
        .bind(Utc::now())
        .fetch_one(&pool)
        .await
        .expect("failed to insert interview");

        let assessor_score_before = 8;
        let assessor_observations_before = "Solid API design skills".to_string();
        let assessor_reasoning_before = "Clear trade-off discussion".to_string();

        let assessor_evaluation_id: Uuid = sqlx::query_scalar(
            r#"
            INSERT INTO evaluations (interview_id, evaluator_id, skill_assessed, score, max_score, observations, reasoning)
            VALUES ($1, $2, 'architecture', $3, 10, $4, $5)
            RETURNING id
            "#,
        )
        .bind(interview_id)
        .bind(assessor_id)
        .bind(assessor_score_before)
        .bind(&assessor_observations_before)
        .bind(&assessor_reasoning_before)
        .fetch_one(&pool)
        .await
        .expect("failed to insert assessor evaluation");

        Self {
            pool,
            hm_owner_id,
            hm_other_id,
            hr_director_id,
            recruiter_id,
            evaluator_id,
            assessor_id,
            candidate_id,
            manager_request_1_id,
            manager_request_2_id,
            job_post_1_id,
            job_post_2_id,
            app_finalist_1_id,
            app_finalist_2_id,
            app_non_finalist_id,
            assessor_evaluation_id,
            assessor_score_before,
            assessor_observations_before,
            assessor_reasoning_before,
        }
    }

    fn token(&self, account_id: Uuid, role: AccountRole) -> String {
        create_access_token(account_id, role, TEST_JWT_SECRET).expect("token creation failed")
    }

    fn app(&self) -> axum::Router {
        app(AppState::new(self.pool.clone(), TEST_JWT_SECRET.to_string()))
    }

    async fn cleanup(&self) {
        let app_ids = [
            self.app_finalist_1_id,
            self.app_finalist_2_id,
            self.app_non_finalist_id,
        ];
        let account_ids = [
            self.hm_owner_id,
            self.hm_other_id,
            self.hr_director_id,
            self.recruiter_id,
            self.evaluator_id,
            self.assessor_id,
            self.candidate_id,
        ];

        // Remove audit logs created for this fixture's marks.
        let _ = sqlx::query(
            r#"
            DELETE FROM stage_requests
            WHERE entity_type = 'finalist_criterion_mark'
              AND entity_id IN (
                  SELECT id FROM finalist_criterion_marks WHERE application_id = ANY($1)
              )
            "#,
        )
        .bind(&app_ids[..])
        .execute(&self.pool)
        .await;

        let _ = sqlx::query("DELETE FROM applications WHERE id = ANY($1)")
            .bind(&app_ids[..])
            .execute(&self.pool)
            .await;

        let job_post_ids = [self.job_post_1_id, self.job_post_2_id];
        let _ = sqlx::query("DELETE FROM job_posts WHERE id = ANY($1)")
            .bind(&job_post_ids[..])
            .execute(&self.pool)
            .await;

        let mr_ids = [self.manager_request_1_id, self.manager_request_2_id];
        let _ = sqlx::query("DELETE FROM manager_requests WHERE id = ANY($1)")
            .bind(&mr_ids[..])
            .execute(&self.pool)
            .await;

        let _ = sqlx::query("DELETE FROM accounts WHERE id = ANY($1)")
            .bind(&account_ids[..])
            .execute(&self.pool)
            .await;
    }
}

async fn insert_account(pool: &PgPool, name: &str, role: AccountRole) -> Uuid {
    let email = format!("b11-test-{}@example.com", Uuid::new_v4());
    sqlx::query_scalar(
        r#"
        INSERT INTO accounts (name, email, password, role)
        VALUES ($1, $2, 'not-a-real-hash-used-for-jwt-tests', $3)
        RETURNING id
        "#,
    )
    .bind(name)
    .bind(email)
    .bind(role)
    .fetch_one(pool)
    .await
    .expect("failed to insert test account")
}

async fn insert_manager_request(pool: &PgPool, manager_id: Uuid, title: &str) -> Uuid {
    sqlx::query_scalar(
        r#"
        INSERT INTO manager_requests (manager_id, job_title, job_responsibility, required_skills, number_of_positions, status)
        VALUES ($1, $2, 'Build reliable backend', ARRAY['Rust', 'Postgres'], 1, 'approved')
        RETURNING id
        "#,
    )
    .bind(manager_id)
    .bind(title)
    .fetch_one(pool)
    .await
    .expect("failed to insert manager_request")
}

async fn insert_job_post(
    pool: &PgPool,
    manager_request_id: Uuid,
    recruiter_id: Uuid,
    title: &str,
) -> Uuid {
    sqlx::query_scalar(
        r#"
        INSERT INTO job_posts (manager_request_id, recruiter_id, title, description, location, qualifications)
        VALUES ($1, $2, $3, 'Desc', 'Remote', '3+ years')
        RETURNING id
        "#,
    )
    .bind(manager_request_id)
    .bind(recruiter_id)
    .bind(title)
    .fetch_one(pool)
    .await
    .expect("failed to insert job_post")
}

async fn insert_application(
    pool: &PgPool,
    job_post_id: Uuid,
    candidate_id: Uuid,
    evidence_revision: i32,
) -> Uuid {
    sqlx::query_scalar(
        r#"
        INSERT INTO applications (job_post_id, job_post_version, candidate_id, resume_url, evidence_revision)
        VALUES ($1, 1, $2, 'https://example.com/cv.pdf', $3)
        RETURNING id
        "#,
    )
    .bind(job_post_id)
    .bind(candidate_id)
    .bind(evidence_revision)
    .fetch_one(pool)
    .await
    .expect("failed to insert application")
}

async fn insert_review(
    pool: &PgPool,
    application_id: Uuid,
    reviewer_id: Uuid,
    status: &str,
) -> Uuid {
    sqlx::query_scalar(
        r#"
        INSERT INTO application_reviews (application_id, reviewer_id, status)
        VALUES ($1, $2, $3::review_status)
        RETURNING id
        "#,
    )
    .bind(application_id)
    .bind(reviewer_id)
    .bind(status)
    .fetch_one(pool)
    .await
    .expect("failed to insert application_review")
}

async fn send_json(
    app: &axum::Router,
    method: Method,
    uri: &str,
    token: Option<&str>,
    body: Option<Value>,
) -> (StatusCode, Value) {
    let mut builder = Request::builder().method(method).uri(uri);
    if let Some(tok) = token {
        builder = builder.header(header::AUTHORIZATION, format!("Bearer {tok}"));
    }
    let req_body = match body {
        Some(v) => {
            builder = builder.header(header::CONTENT_TYPE, "application/json");
            Body::from(v.to_string())
        }
        None => Body::empty(),
    };
    let request = builder.body(req_body).expect("failed to build request");
    let response = app
        .clone()
        .oneshot(request)
        .await
        .expect("router oneshot failed");
    let status = response.status();
    let bytes = response
        .into_body()
        .collect()
        .await
        .expect("failed to read response body")
        .to_bytes();
    let json_val: Value = if bytes.is_empty() {
        Value::Null
    } else {
        serde_json::from_slice(&bytes).unwrap_or(Value::String(String::from_utf8_lossy(&bytes).into()))
    };
    (status, json_val)
}

#[tokio::test]
async fn finalist_marks_full_b11_workflow() {
    let fx = TestFixture::setup().await;
    let app = fx.app();

    let hm_token = fx.token(fx.hm_owner_id, AccountRole::HiringManager);
    let other_hm_token = fx.token(fx.hm_other_id, AccountRole::HiringManager);
    let hr_token = fx.token(fx.hr_director_id, AccountRole::HrDirector);
    let recruiter_token = fx.token(fx.recruiter_id, AccountRole::InternalRecruiter);
    let evaluator_token = fx.token(fx.evaluator_id, AccountRole::InternalEvaluator);
    let assessor_token = fx.token(fx.assessor_id, AccountRole::OperationalAssessor);
    let candidate_token = fx.token(fx.candidate_id, AccountRole::Candidate);

    let app1_draft_url = format!(
        "/applications/{}/finalist-marks/Technical/draft",
        fx.app_finalist_1_id
    );
    let app1_submit_url = format!(
        "/applications/{}/finalist-marks/Technical/submit",
        fx.app_finalist_1_id
    );
    let app1_list_url = format!("/applications/{}/finalist-marks", fx.app_finalist_1_id);
    let app1_rev_url = format!(
        "/applications/{}/finalist-marks/technical/revisions",
        fx.app_finalist_1_id
    );
    let app2_list_url = format!("/applications/{}/finalist-marks", fx.app_finalist_2_id);
    let non_finalist_submit_url = format!(
        "/applications/{}/finalist-marks/technical/submit",
        fx.app_non_finalist_id
    );

    // 1. Unauthenticated request rejected with 401.
    let (status, _) = send_json(&app, Method::GET, &app1_list_url, None, None).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);

    // 2. Disallowed roles cannot save drafts or submit marks (403).
    for token in [&recruiter_token, &evaluator_token, &assessor_token, &candidate_token] {
        let (s1, _) = send_json(
            &app,
            Method::PUT,
            &app1_draft_url,
            Some(token),
            Some(json!({ "percentage": 70, "note": "Not allowed" })),
        )
        .await;
        assert_eq!(s1, StatusCode::FORBIDDEN);

        let (s2, _) = send_json(
            &app,
            Method::POST,
            &app1_submit_url,
            Some(token),
            Some(json!({ "percentage": 70, "note": "Not allowed" })),
        )
        .await;
        assert_eq!(s2, StatusCode::FORBIDDEN);
    }

    // 3. Another hiring manager cannot score an application they don't own (403).
    let (status, _) = send_json(
        &app,
        Method::POST,
        &app1_submit_url,
        Some(&other_hm_token),
        Some(json!({ "percentage": 50, "note": "Wrong manager" })),
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN);

    // 4. Non-finalist application cannot be scored (400).
    let (status, _) = send_json(
        &app,
        Method::POST,
        &non_finalist_submit_url,
        Some(&hm_token),
        Some(json!({ "percentage": 60, "note": "Too early" })),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);

    // 5. HM saves an incomplete private draft (allowed).
    let (status, draft_body) = send_json(
        &app,
        Method::PUT,
        &app1_draft_url,
        Some(&hm_token),
        Some(json!({ "percentage": null, "note": "   " })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let hm_mark_id = draft_body["id"].as_str().unwrap().to_string();
    assert_eq!(draft_body["status"], "draft");
    assert_eq!(draft_body["criterion"], "technical");
    assert_eq!(draft_body["evidence_revision"], 2);
    assert_eq!(draft_body["current_revision"], 1);

    // 6. Author sees their own private draft; HR Director does NOT see it.
    let (status, hm_view) =
        send_json(&app, Method::GET, &app1_list_url, Some(&hm_token), None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(hm_view["marks"].as_array().unwrap().len(), 1);
    assert_eq!(hm_view["criteria"][0]["hiring_manager"], "draft");
    assert_eq!(hm_view["criteria"][0]["hr_director"], "pending");

    let (status, hr_view) =
        send_json(&app, Method::GET, &app1_list_url, Some(&hr_token), None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(hr_view["marks"].as_array().unwrap().len(), 0);
    assert_eq!(hr_view["criteria"].as_array().unwrap().len(), 0);

    let (status, hr_revs) =
        send_json(&app, Method::GET, &app1_rev_url, Some(&hr_token), None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(hr_revs.as_array().unwrap().len(), 0);

    // 7. Cross-reviewer edits by mark ID are rejected (403).
    let (s1, _) = send_json(
        &app,
        Method::PUT,
        &format!("/finalist-marks/{hm_mark_id}/draft"),
        Some(&hr_token),
        Some(json!({ "percentage": 10, "note": "Hijack" })),
    )
    .await;
    assert_eq!(s1, StatusCode::FORBIDDEN);

    let (s2, _) = send_json(
        &app,
        Method::POST,
        &format!("/finalist-marks/{hm_mark_id}/submit"),
        Some(&hr_token),
        Some(json!({ "percentage": 10, "note": "Hijack" })),
    )
    .await;
    assert_eq!(s2, StatusCode::FORBIDDEN);

    // 8. Validation rejections on submit: whitespace note, out-of-range, missing percentage.
    for bad_payload in [
        json!({ "percentage": 80, "note": "   \t\n  " }),
        json!({ "percentage": 80, "note": "" }),
        json!({ "percentage": -1, "note": "Valid note" }),
        json!({ "percentage": 101, "note": "Valid note" }),
        json!({ "percentage": null, "note": "Valid note" }),
    ] {
        let (status, _) = send_json(
            &app,
            Method::POST,
            &app1_submit_url,
            Some(&hm_token),
            Some(bad_payload),
        )
        .await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
    }

    // 9. Stale evidence revision check rejects submission (409).
    let (status, _) = send_json(
        &app,
        Method::POST,
        &app1_submit_url,
        Some(&hm_token),
        Some(json!({ "percentage": 0, "note": "Stale", "expected_evidence_revision": 1 })),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT);

    // 10. Zero (0) IS a valid submitted percentage!
    let (status, submitted_hm) = send_json(
        &app,
        Method::POST,
        &app1_submit_url,
        Some(&hm_token),
        Some(json!({ "percentage": 0, "note": "Did not meet baseline" })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(submitted_hm["status"], "submitted");
    assert_eq!(submitted_hm["percentage"], 0);
    assert_eq!(submitted_hm["current_revision"], 2);
    assert_eq!(submitted_hm["evidence_revision"], 2);

    // 11. Cannot revert a submitted mark back to draft (409).
    let (status, _) = send_json(
        &app,
        Method::PUT,
        &app1_draft_url,
        Some(&hm_token),
        Some(json!({ "percentage": 50, "note": "Undo" })),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT);

    // 12. HR Director sees HM submitted=0 and themselves as pending, then submits 100.
    let (status, hr_view_after_hm) =
        send_json(&app, Method::GET, &app1_list_url, Some(&hr_token), None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(hr_view_after_hm["criteria"][0]["hiring_manager"], "submitted");
    assert_eq!(hr_view_after_hm["criteria"][0]["hr_director"], "pending");

    let (status, submitted_hr) = send_json(
        &app,
        Method::POST,
        &app1_submit_url,
        Some(&hr_token),
        Some(json!({ "percentage": 100, "note": "Strong leadership fit" })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(submitted_hr["percentage"], 100);
    assert_eq!(submitted_hr["author_role"], "hr_director");

    // 13. Application isolation: App 2 has zero marks.
    let (status, app2_view) =
        send_json(&app, Method::GET, &app2_list_url, Some(&hr_token), None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(app2_view["marks"].as_array().unwrap().len(), 0);

    // 14. Revisions preserve attribution, and HR cannot see HM's private draft revision.
    let (status, hr_revs) =
        send_json(&app, Method::GET, &app1_rev_url, Some(&hr_token), None).await;
    assert_eq!(status, StatusCode::OK);
    let hr_revs = hr_revs.as_array().unwrap();
    assert_eq!(hr_revs.len(), 2);
    assert!(hr_revs.iter().all(|r| r["status"] == "submitted"));

    let (status, hm_revs) =
        send_json(&app, Method::GET, &app1_rev_url, Some(&hm_token), None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(hm_revs.as_array().unwrap().len(), 3); // HM draft + HM submit + HR submit

    // 15. Assessor score in `evaluations` is completely unchanged.
    let (score, observations, reasoning): (i32, String, String) = sqlx::query_as(
        "SELECT score, observations, reasoning FROM evaluations WHERE id = $1",
    )
    .bind(fx.assessor_evaluation_id)
    .fetch_one(&fx.pool)
    .await
    .unwrap();
    assert_eq!(score, fx.assessor_score_before);
    assert_eq!(observations, fx.assessor_observations_before);
    assert_eq!(reasoning, fx.assessor_reasoning_before);

    // 16. Audit trail (`stage_requests`) recorded both submitted events.
    let audit_count: i64 = sqlx::query_scalar(
        r#"
        SELECT COUNT(*) FROM stage_requests
        WHERE entity_type = 'finalist_criterion_mark'
          AND stage = 'finalist_mark_submitted'
          AND entity_id IN (
              SELECT id FROM finalist_criterion_marks WHERE application_id = $1
          )
        "#,
    )
    .bind(fx.app_finalist_1_id)
    .fetch_one(&fx.pool)
    .await
    .unwrap();
    assert_eq!(audit_count, 2);

    fx.cleanup().await;
}
