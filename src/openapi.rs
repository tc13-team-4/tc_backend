use axum::response::{IntoResponse, Json};
use serde_json::json;

pub async fn serve_openapi() -> impl IntoResponse {
    Json(json!({
        "openapi": "3.0.3",
        "info": {
            "title": "TC Project API",
            "version": "0.1.0",
            "description": "API documentation for TC Project"
        },
        "paths": {
            "/": {
                "get": {
                    "summary": "Root endpoint",
                    "description": "Serves the Swagger UI frontend",
                    "responses": {
                        "200": {
                            "description": "OK"
                        }
                    }
                }
            },
            "/health": {
                "get": {
                    "summary": "Health check",
                    "description": "Returns the service health status",
                    "responses": {
                        "200": {
                            "description": "OK"
                        }
                    }
                }
            },
            "/users": {
                "get": {
                    "operationId": "listUsers",
                    "summary": "List users",
                    "description": "Returns all users.",
                    "security": [{"bearerAuth": []}],
                    "responses": {
                        "200": {
                            "description": "Users retrieved",
                            "content": {
                                "application/json": {
                                    "schema": {
                                        "type": "array",
                                        "items": {
                                            "$ref": "#/components/schemas/UserResponse"
                                        }
                                    }
                                }
                            }
                        },
                        "500": {
                            "description": "Internal server error",
                            "content": {
                                "application/json": {
                                    "schema": {
                                        "$ref": "#/components/schemas/ErrorResponse"
                                    }
                                }
                            }
                        }
                    }
                }
            },
            "/users/{id}": {
                "delete": {
                    "operationId": "deleteUser",
                    "summary": "Delete a user",
                    "description": "Authenticated users may delete their own account; HR Directors may delete any account.",
                    "security": [{"bearerAuth": []}],
                    "parameters": [{
                        "name": "id",
                        "in": "path",
                        "required": true,
                        "schema": {"type": "string", "format": "uuid"}
                    }],
                    "responses": {
                        "204": {"description": "User deleted"},
                        "401": {"description": "Authentication required"},
                        "403": {"description": "Insufficient permission"},
                        "404": {"description": "User not found"},
                        "409": {"description": "User has related records and cannot be deleted"},
                        "500": {"description": "Internal server error"}
                    }
                }
            },
            "/manager-requests": {
                "get": {
                    "operationId": "listManagerRequests",
                    "summary": "List manager requests",
                    "description": "Hiring managers see their own requests; HR Directors see all requests.",
                    "security": [{"bearerAuth": []}],
                    "parameters": [{
                        "name": "status",
                        "in": "query",
                        "required": false,
                        "schema": {
                            "type": "string",
                            "enum": ["pending", "approved", "rejected", "returned_for_clarification"]
                        }
                    }],
                    "responses": {
                        "200": {
                            "description": "Manager requests",
                            "content": {
                                "application/json": {
                                    "schema": {
                                        "type": "array",
                                        "items": {"$ref": "#/components/schemas/ManagerRequest"}
                                    }
                                }
                            }
                        },
                        "401": {"description": "Authentication required"},
                        "403": {"description": "Hiring manager or HR Director role required"},
                        "500": {"description": "Internal server error"}
                    }
                },
                "post": {
                    "operationId": "createManagerRequest",
                    "summary": "Create a manager request",
                    "description": "Creates a pending request for the authenticated hiring manager.",
                    "security": [{"bearerAuth": []}],
                    "requestBody": {
                        "required": true,
                        "content": {
                            "application/json": {
                                "schema": {
                                    "$ref": "#/components/schemas/ManagerRequestInput"
                                }
                            }
                        }
                    },
                    "responses": {
                        "201": {
                            "description": "Manager request created",
                            "content": {
                                "application/json": {
                                    "schema": {
                                        "$ref": "#/components/schemas/ManagerRequest"
                                    }
                                }
                            }
                        },
                        "400": {"description": "Invalid request data"},
                        "401": {"description": "Authentication required"},
                        "403": {"description": "Hiring manager role required"},
                        "500": {"description": "Internal server error"}
                    }
                }
            },
            "/manager-requests/{id}": {
                "get": {
                    "operationId": "getManagerRequest",
                    "summary": "Get a manager request",
                    "description": "Hiring managers can view their own requests; HR Directors can view all requests.",
                    "security": [{"bearerAuth": []}],
                    "parameters": [{
                        "name": "id",
                        "in": "path",
                        "required": true,
                        "schema": {"type": "string", "format": "uuid"}
                    }],
                    "responses": {
                        "200": {
                            "description": "Manager request",
                            "content": {
                                "application/json": {
                                    "schema": {"$ref": "#/components/schemas/ManagerRequest"}
                                }
                            }
                        },
                        "401": {"description": "Authentication required"},
                        "403": {"description": "The requester cannot view this manager request"},
                        "404": {"description": "Manager request not found"},
                        "500": {"description": "Internal server error"}
                    }
                },
                "put": {
                    "operationId": "updateManagerRequest",
                    "summary": "Update a manager request",
                    "description": "Updates an owned pending or returned request. Returned requests are resubmitted as pending.",
                    "security": [{"bearerAuth": []}],
                    "parameters": [{
                        "name": "id",
                        "in": "path",
                        "required": true,
                        "schema": {"type": "string", "format": "uuid"}
                    }],
                    "requestBody": {
                        "required": true,
                        "content": {
                            "application/json": {
                                "schema": {
                                    "$ref": "#/components/schemas/ManagerRequestInput"
                                }
                            }
                        }
                    },
                    "responses": {
                        "200": {
                            "description": "Manager request updated",
                            "content": {
                                "application/json": {
                                    "schema": {
                                        "$ref": "#/components/schemas/ManagerRequest"
                                    }
                                }
                            }
                        },
                        "400": {"description": "Invalid request data"},
                        "401": {"description": "Authentication required"},
                        "403": {"description": "Hiring manager role required"},
                        "404": {"description": "Manager request not found"},
                        "409": {"description": "Manager request cannot be changed in its current state"},
                        "500": {"description": "Internal server error"}
                    }
                },
                "delete": {
                    "operationId": "deleteManagerRequest",
                    "summary": "Delete a manager request",
                    "description": "Deletes an owned pending or returned request.",
                    "security": [{"bearerAuth": []}],
                    "parameters": [{
                        "name": "id",
                        "in": "path",
                        "required": true,
                        "schema": {"type": "string", "format": "uuid"}
                    }],
                    "responses": {
                        "204": {"description": "Manager request deleted"},
                        "401": {"description": "Authentication required"},
                        "403": {"description": "Hiring manager role required"},
                        "404": {"description": "Manager request not found"},
                        "409": {"description": "Manager request cannot be deleted in its current state"},
                        "500": {"description": "Internal server error"}
                    }
                }
            },
            "/manager-requests/{id}/approve": {
                "post": {
                    "operationId": "approveManagerRequest",
                    "summary": "Approve a manager request",
                    "description": "Approves a pending request. HR Director only.",
                    "security": [{"bearerAuth": []}],
                    "parameters": [{
                        "name": "id",
                        "in": "path",
                        "required": true,
                        "schema": {"type": "string", "format": "uuid"}
                    }],
                    "requestBody": {
                        "required": true,
                        "content": {
                            "application/json": {
                                "schema": {"$ref": "#/components/schemas/DecisionNote"}
                            }
                        }
                    },
                    "responses": {
                        "200": {
                            "description": "Request approved",
                            "content": {
                                "application/json": {
                                    "schema": {"$ref": "#/components/schemas/ManagerRequest"}
                                }
                            }
                        },
                        "401": {"description": "Authentication required"},
                        "403": {"description": "HR Director role required"},
                        "404": {"description": "Manager request not found"},
                        "409": {"description": "Request is not pending"},
                        "500": {"description": "Internal server error"}
                    }
                }
            },
            "/manager-requests/{id}/reject": {
                "post": {
                    "operationId": "rejectManagerRequest",
                    "summary": "Reject a manager request",
                    "description": "Rejects a pending request. HR Director only.",
                    "security": [{"bearerAuth": []}],
                    "parameters": [{
                        "name": "id",
                        "in": "path",
                        "required": true,
                        "schema": {"type": "string", "format": "uuid"}
                    }],
                    "requestBody": {
                        "required": true,
                        "content": {
                            "application/json": {
                                "schema": {"$ref": "#/components/schemas/DecisionNote"}
                            }
                        }
                    },
                    "responses": {
                        "200": {
                            "description": "Request rejected",
                            "content": {
                                "application/json": {
                                    "schema": {"$ref": "#/components/schemas/ManagerRequest"}
                                }
                            }
                        },
                        "401": {"description": "Authentication required"},
                        "403": {"description": "HR Director role required"},
                        "404": {"description": "Manager request not found"},
                        "409": {"description": "Request is not pending"},
                        "500": {"description": "Internal server error"}
                    }
                }
            },
            "/manager-requests/{id}/return": {
                "post": {
                    "operationId": "returnManagerRequest",
                    "summary": "Return a manager request",
                    "description": "Returns a pending request for clarification. HR Director only.",
                    "security": [{"bearerAuth": []}],
                    "parameters": [{
                        "name": "id",
                        "in": "path",
                        "required": true,
                        "schema": {"type": "string", "format": "uuid"}
                    }],
                    "requestBody": {
                        "required": true,
                        "content": {
                            "application/json": {
                                "schema": {"$ref": "#/components/schemas/ReturnRequest"}
                            }
                        }
                    },
                    "responses": {
                        "200": {
                            "description": "Request returned for clarification",
                            "content": {
                                "application/json": {
                                    "schema": {"$ref": "#/components/schemas/ManagerRequest"}
                                }
                            }
                        },
                        "400": {"description": "A reason is required"},
                        "401": {"description": "Authentication required"},
                        "403": {"description": "HR Director role required"},
                        "404": {"description": "Manager request not found"},
                        "409": {"description": "Request is not pending"},
                        "500": {"description": "Internal server error"}
                    }
                }
            },
            "/job-posts": {
                "post": {
                    "operationId": "createJobPost",
                    "summary": "Create a job post",
                    "description": "Creates a job post from an approved manager request. Internal Recruiter only.",
                    "security": [{"bearerAuth": []}],
                    "requestBody": {
                        "required": true,
                        "content": {
                            "application/json": {
                                "schema": {"$ref": "#/components/schemas/CreateJobPostInput"}
                            }
                        }
                    },
                    "responses": {
                        "201": {
                            "description": "Job post created",
                            "content": {
                                "application/json": {
                                    "schema": {"$ref": "#/components/schemas/JobPost"}
                                }
                            }
                        },
                        "400": {"description": "Invalid input data"},
                        "401": {"description": "Authentication required"},
                        "403": {"description": "Internal Recruiter role required"},
                        "404": {"description": "Manager request not found"},
                        "409": {"description": "Manager request is not approved or already has a job post"},
                        "500": {"description": "Internal server error"}
                    }
                }
            },
            "/job-posts/{id}": {
                "put": {
                    "operationId": "updateJobPost",
                    "summary": "Update a job post",
                    "description": "Updates the job post's content and increments its version. Internal Recruiter only.",
                    "security": [{"bearerAuth": []}],
                    "parameters": [{
                        "name": "id",
                        "in": "path",
                        "required": true,
                        "schema": {"type": "string", "format": "uuid"}
                    }],
                    "requestBody": {
                        "required": true,
                        "content": {
                            "application/json": {
                                "schema": {"$ref": "#/components/schemas/UpdateJobPostInput"}
                            }
                        }
                    },
                    "responses": {
                        "200": {
                            "description": "Job post updated",
                            "content": {
                                "application/json": {
                                    "schema": {"$ref": "#/components/schemas/JobPost"}
                                }
                            }
                        },
                        "400": {"description": "Invalid input data"},
                        "401": {"description": "Authentication required"},
                        "403": {"description": "Internal Recruiter role required"},
                        "404": {"description": "Job post not found"},
                        "500": {"description": "Internal server error"}
                    }
                }
            },
            "/job-posts/{id}/search-methods": {
                "put": {
                    "operationId": "updateJobPostSearchMethods",
                    "summary": "Update job-post search methods",
                    "description": "Replaces the job post's search methods, resets HR approval, and increments its version. Internal Recruiter only.",
                    "security": [{"bearerAuth": []}],
                    "parameters": [{
                        "name": "id",
                        "in": "path",
                        "required": true,
                        "schema": {"type": "string", "format": "uuid"}
                    }],
                    "requestBody": {
                        "required": true,
                        "content": {
                            "application/json": {
                                "schema": {"$ref": "#/components/schemas/UpdateSearchMethodsInput"}
                            }
                        }
                    },
                    "responses": {
                        "200": {
                            "description": "Search methods updated",
                            "content": {
                                "application/json": {
                                    "schema": {"$ref": "#/components/schemas/JobPost"}
                                }
                            }
                        },
                        "400": {"description": "At least one search method with a non-empty type is required"},
                        "401": {"description": "Authentication required"},
                        "403": {"description": "Internal Recruiter role required"},
                        "404": {"description": "Job post not found"},
                        "500": {"description": "Internal server error"}
                    }
                }
            },
            "/job-posts/{id}/search-methods/approve": {
                "post": {
                    "operationId": "approveJobPostSearchMethods",
                    "summary": "Approve pending search methods",
                    "description": "HR Director only. Records the approving director and timestamp.",
                    "security": [{"bearerAuth": []}],
                    "parameters": [{
                        "name": "id",
                        "in": "path",
                        "required": true,
                        "schema": {"type": "string", "format": "uuid"}
                    }],
                    "requestBody": {
                        "required": true,
                        "content": {
                            "application/json": {
                                "schema": {"$ref": "#/components/schemas/DecisionNote"}
                            }
                        }
                    },
                    "responses": {
                        "200": {
                            "description": "Search methods approved",
                            "content": {
                                "application/json": {
                                    "schema": {"$ref": "#/components/schemas/JobPost"}
                                }
                            }
                        },
                        "401": {"description": "Authentication required"},
                        "403": {"description": "HR Director role required"},
                        "404": {"description": "Job post not found"},
                        "409": {"description": "Search methods are not pending approval"},
                        "500": {"description": "Internal server error"}
                    }
                }
            },
            "/job-posts/{id}/search-methods/reject": {
                "post": {
                    "operationId": "rejectJobPostSearchMethods",
                    "summary": "Reject pending search methods",
                    "description": "HR Director only. Rejected methods can be revised by a recruiter.",
                    "security": [{"bearerAuth": []}],
                    "parameters": [{
                        "name": "id",
                        "in": "path",
                        "required": true,
                        "schema": {"type": "string", "format": "uuid"}
                    }],
                    "requestBody": {
                        "required": true,
                        "content": {
                            "application/json": {
                                "schema": {"$ref": "#/components/schemas/DecisionNote"}
                            }
                        }
                    },
                    "responses": {
                        "200": {
                            "description": "Search methods rejected",
                            "content": {
                                "application/json": {
                                    "schema": {"$ref": "#/components/schemas/JobPost"}
                                }
                            }
                        },
                        "401": {"description": "Authentication required"},
                        "403": {"description": "HR Director role required"},
                        "404": {"description": "Job post not found"},
                        "409": {"description": "Search methods are not pending approval"},
                        "500": {"description": "Internal server error"}
                    }
                }
            },
            "/applications": {
                "get": {
                    "operationId": "listApplications",
                    "summary": "List applications for a job post",
                    "description": "Returns all applications for the specified job post, including each screening status. Internal recruiters can view all posts; hiring managers can view only posts they own.",
                    "security": [{"bearerAuth": []}],
                    "parameters": [{
                        "name": "job_post_id",
                        "in": "query",
                        "required": true,
                        "schema": {"type": "string", "format": "uuid"}
                    }],
                    "responses": {
                        "200": {
                            "description": "Applications for the job post",
                            "content": {
                                "application/json": {
                                    "schema": {
                                        "type": "array",
                                        "items": {"$ref": "#/components/schemas/Application"}
                                    }
                                }
                            }
                        },
                        "400": {"description": "Invalid job_post_id"},
                        "401": {"description": "Authentication required"},
                        "403": {"description": "Internal Recruiter role required, or a hiring manager must own the job post"},
                        "404": {"description": "Job post not found"},
                        "500": {"description": "Internal server error"}
                    }
                },
                "post": {
                    "operationId": "createApplication",
                    "summary": "Record an application",
                    "description": "Internal Recruiter only. Records a candidate application against the current job-post version, with a CV link and optional supporting documents.",
                    "security": [{"bearerAuth": []}],
                    "requestBody": {
                        "required": true,
                        "content": {
                            "application/json": {
                                "schema": {"$ref": "#/components/schemas/CreateApplicationInput"}
                            }
                        }
                    },
                    "responses": {
                        "201": {
                            "description": "Application recorded",
                            "content": {
                                "application/json": {
                                    "schema": {"$ref": "#/components/schemas/Application"}
                                }
                            }
                        },
                        "400": {"description": "Invalid application data or candidate role"},
                        "401": {"description": "Authentication required"},
                        "403": {"description": "Internal Recruiter role required"},
                        "404": {"description": "Candidate or job post not found"},
                        "409": {"description": "Application already exists for this candidate and job-post version"},
                        "500": {"description": "Internal server error"}
                    }
                }
            },
            "/applications/{id}/review": {
                "put": {
                    "operationId": "updateApplicationReview",
                    "summary": "Decide or refer an application",
                    "description": "Internal Recruiter only. Set status to pending_manager to request the job's hiring manager to decide, or decide advanced/rejected directly. Optional advancement_documents must reference links already attached to the application.",
                    "security": [{"bearerAuth": []}],
                    "parameters": [{
                        "name": "id",
                        "in": "path",
                        "required": true,
                        "schema": {"type": "string", "format": "uuid"}
                    }],
                    "requestBody": {
                        "required": true,
                        "content": {
                            "application/json": {
                                "schema": {"$ref": "#/components/schemas/ApplicationReviewInput"}
                            }
                        }
                    },
                    "responses": {
                        "200": {
                            "description": "Application review saved",
                            "content": {
                                "application/json": {
                                    "schema": {"$ref": "#/components/schemas/Application"}
                                }
                            }
                        },
                        "400": {"description": "Invalid review data"},
                        "401": {"description": "Authentication required"},
                        "403": {"description": "Internal Recruiter role required"},
                        "409": {"description": "The manager must decide an application pending manager input"},
                        "404": {"description": "Application not found"},
                        "500": {"description": "Internal server error"}
                    }
                }
            },
            "/applications/{id}/review/manager-decision": {
                "put": {
                    "operationId": "decideApplicationReviewAsManager",
                    "summary": "Decide an application referred by the recruiter",
                    "description": "Only the hiring manager associated with the job post may decide an application whose status is pending_manager. The manager may advance or reject it.",
                    "security": [{"bearerAuth": []}],
                    "parameters": [{
                        "name": "id",
                        "in": "path",
                        "required": true,
                        "schema": {"type": "string", "format": "uuid"}
                    }],
                    "requestBody": {
                        "required": true,
                        "content": {
                            "application/json": {
                                "schema": {"$ref": "#/components/schemas/ApplicationReviewInput"}
                            }
                        }
                    },
                    "responses": {
                        "200": {
                            "description": "Manager decision saved",
                            "content": {
                                "application/json": {
                                    "schema": {"$ref": "#/components/schemas/Application"}
                                }
                            }
                        },
                        "400": {"description": "Invalid review data"},
                        "401": {"description": "Authentication required"},
                        "403": {"description": "Only the hiring manager for this job post may decide"},
                        "404": {"description": "Application not found"},
                        "409": {"description": "Application is not waiting for a manager decision"},
                        "500": {"description": "Internal server error"}
                    }
                }
            },
            "/applications/advanced": {
                "get": {
                    "operationId": "listAdvancedApplications",
                    "summary": "List applications advanced to evaluation",
                    "description": "HR Director only. Returns only applications with status advanced; optionally filter by job post.",
                    "security": [{"bearerAuth": []}],
                    "parameters": [{
                        "name": "job_post_id",
                        "in": "query",
                        "required": false,
                        "schema": {"type": "string", "format": "uuid"}
                    }],
                    "responses": {
                        "200": {
                            "description": "Advanced applications with their supporting document links",
                            "content": {
                                "application/json": {
                                    "schema": {
                                        "type": "array",
                                        "items": {"$ref": "#/components/schemas/Application"}
                                    }
                                }
                            }
                        },
                        "401": {"description": "Authentication required"},
                        "403": {"description": "HR Director role required"},
                        "500": {"description": "Internal server error"}
                    }
                }
            },
            "/interviews": {
                "post": {
                    "operationId": "createInterview",
                    "summary": "Schedule an interview",
                    "description": "Internal Recruiter only. Schedules an interview for an advanced application and assigns an operational assessor.",
                    "security": [{"bearerAuth": []}],
                    "requestBody": {
                        "required": true,
                        "content": {
                            "application/json": {
                                "schema": {"$ref": "#/components/schemas/CreateInterviewInput"}
                            }
                        }
                    },
                    "responses": {
                        "201": {
                            "description": "Interview scheduled",
                            "content": {
                                "application/json": {
                                    "schema": {"$ref": "#/components/schemas/Interview"}
                                }
                            }
                        },
                        "400": {"description": "Invalid round or interview details"},
                        "401": {"description": "Authentication required"},
                        "403": {"description": "Internal Recruiter role required"},
                        "404": {"description": "Application, round, evaluator, or interview type not found"},
                        "409": {"description": "Application review is not advanced"},
                        "500": {"description": "Internal server error"}
                    }
                }
            },
            "/interviews/{id}": {
                "patch": {
                    "operationId": "updateInterviewSchedule",
                    "summary": "Change interview schedule or assessor",
                    "description": "Internal Recruiter only. Update the scheduled time, assigned operational assessor, or both. A changed schedule or assessor resets the candidate response to pending.",
                    "security": [{"bearerAuth": []}],
                    "parameters": [{
                        "name": "id",
                        "in": "path",
                        "required": true,
                        "schema": {"type": "string", "format": "uuid"}
                    }],
                    "requestBody": {
                        "required": true,
                        "content": {
                            "application/json": {
                                "schema": {"$ref": "#/components/schemas/UpdateInterviewScheduleInput"}
                            }
                        }
                    },
                    "responses": {
                        "200": {
                            "description": "Interview updated",
                            "content": {
                                "application/json": {
                                    "schema": {"$ref": "#/components/schemas/Interview"}
                                }
                            }
                        },
                        "400": {"description": "Invalid evaluator or empty update"},
                        "401": {"description": "Authentication required"},
                        "403": {"description": "Internal Recruiter role required"},
                        "404": {"description": "Interview or evaluator not found"},
                        "500": {"description": "Internal server error"}
                    }
                }
            },
            "/interviews/{id}/response": {
                "put": {
                    "operationId": "respondToInterview",
                    "summary": "Accept or refuse an interview time",
                    "description": "Candidate only. The candidate associated with the interview may respond once while the response is pending.",
                    "security": [{"bearerAuth": []}],
                    "parameters": [{
                        "name": "id",
                        "in": "path",
                        "required": true,
                        "schema": {"type": "string", "format": "uuid"}
                    }],
                    "requestBody": {
                        "required": true,
                        "content": {
                            "application/json": {
                                "schema": {"$ref": "#/components/schemas/RespondToInterviewInput"}
                            }
                        }
                    },
                    "responses": {
                        "200": {
                            "description": "Interview response recorded",
                            "content": {
                                "application/json": {
                                    "schema": {"$ref": "#/components/schemas/Interview"}
                                }
                            }
                        },
                        "401": {"description": "Authentication required"},
                        "403": {"description": "Candidate role required"},
                        "404": {"description": "Interview not found"},
                        "409": {"description": "A response has already been recorded for this schedule"},
                        "500": {"description": "Internal server error"}
                    }
                }
            },
            "/interviews/{id}/evaluate": {
                "post": {
                    "operationId": "createEvaluationFromInterview",
                    "summary": "Submit an interview evaluation",
                    "description": "Operational assessor assigned to this interview only. The candidate must have accepted the interview schedule before an evaluation can be submitted. Each interview may have one evaluation.",
                    "security": [{"bearerAuth": []}],
                    "parameters": [{
                        "name": "id",
                        "in": "path",
                        "required": true,
                        "schema": {"type": "string", "format": "uuid"}
                    }],
                    "requestBody": {
                        "required": true,
                        "content": {
                            "application/json": {
                                "schema": {"$ref": "#/components/schemas/CreateEvaluationInput"}
                            }
                        }
                    },
                    "responses": {
                        "201": {
                            "description": "Evaluation submitted",
                            "content": {
                                "application/json": {
                                    "schema": {"$ref": "#/components/schemas/Evaluation"}
                                }
                            }
                        },
                        "400": {"description": "Invalid evaluation form"},
                        "401": {"description": "Authentication required"},
                        "403": {"description": "Only the assigned operational assessor may submit this evaluation"},
                        "404": {"description": "Interview not found"},
                        "409": {"description": "Candidate has not accepted the interview time, or the interview already has an evaluation"},
                        "500": {"description": "Internal server error"}
                    }
                }
            },
            "/login": {
                "post": {
                    "operationId": "login",
                    "summary": "Log in",
                    "description": "Authenticates an account and returns an access token.",
                    "requestBody": {
                        "required": true,
                        "content": {
                            "application/json": {
                                "schema": {
                                    "$ref": "#/components/schemas/LoginRequest"
                                }
                            }
                        }
                    },
                    "responses": {
                        "200": {
                            "description": "Login successful",
                            "content": {
                                "application/json": {
                                    "schema": {
                                        "$ref": "#/components/schemas/LoginResponse"
                                    }
                                }
                            }
                        },
                        "401": {
                            "description": "Invalid email or password",
                            "content": {
                                "application/json": {
                                    "schema": {
                                        "$ref": "#/components/schemas/ErrorResponse"
                                    }
                                }
                            }
                        },
                        "500": {
                            "description": "Internal server error",
                            "content": {
                                "application/json": {
                                    "schema": {
                                        "$ref": "#/components/schemas/ErrorResponse"
                                    }
                                }
                            }
                        }
                    }
                }
            }
        },
        "components": {
            "securitySchemes": {
                "bearerAuth": {
                    "type": "http",
                    "scheme": "bearer",
                    "bearerFormat": "JWT"
                }
            },
            "schemas": {
                "AccountRole": {
                    "type": "string",
                    "enum": [
                        "hiring_manager",
                        "hr_director",
                        "internal_recruiter",
                        "internal_evaluator",
                        "operational_assessor",
                        "candidate"
                    ]
                },
                "LoginRequest": {
                    "type": "object",
                    "required": ["email", "password", "role"],
                    "properties": {
                        "email": {"type": "string", "format": "email"},
                        "password": {"type": "string"},
                        "role": {"$ref": "#/components/schemas/AccountRole"}
                    }
                },
                "LoginResponse": {
                    "type": "object",
                    "required": ["id", "name", "role", "access_token"],
                    "properties": {
                        "id": {"type": "string", "format": "uuid"},
                        "name": {"type": "string"},
                        "role": {"$ref": "#/components/schemas/AccountRole"},
                        "access_token": {"type": "string"}
                    }
                },
                "UserResponse": {
                    "type": "object",
                    "required": ["id", "name", "email", "role", "created_at", "updated_at"],
                    "properties": {
                        "id": {"type": "string", "format": "uuid"},
                        "name": {"type": "string"},
                        "email": {"type": "string", "format": "email"},
                        "role": {"$ref": "#/components/schemas/AccountRole"},
                        "created_at": {"type": "string", "format": "date-time"},
                        "updated_at": {"type": "string", "format": "date-time"}
                    }
                },
                "ManagerRequestInput": {
                    "type": "object",
                    "required": ["job_title", "job_responsibility", "required_skills", "number_of_positions"],
                    "properties": {
                        "job_title": {"type": "string"},
                        "job_responsibility": {"type": "string"},
                        "required_skills": {"type": "array", "items": {"type": "string"}},
                        "number_of_positions": {"type": "integer", "minimum": 1},
                        "additional_info": {"type": "string", "nullable": true}
                    }
                },
                "DecisionNote": {
                    "type": "object",
                    "properties": {
                        "note": {"type": "string", "nullable": true}
                    }
                },
                "ReturnRequest": {
                    "type": "object",
                    "required": ["reason"],
                    "properties": {
                        "reason": {"type": "string"}
                    }
                },
                "ManagerRequest": {
                    "type": "object",
                    "required": ["id", "manager_id", "job_title", "job_responsibility", "required_skills", "number_of_positions", "status", "created_at", "updated_at"],
                    "properties": {
                        "id": {"type": "string", "format": "uuid"},
                        "manager_id": {"type": "string", "format": "uuid"},
                        "job_title": {"type": "string"},
                        "job_responsibility": {"type": "string"},
                        "required_skills": {"type": "array", "items": {"type": "string"}},
                        "number_of_positions": {"type": "integer"},
                        "additional_info": {"type": "string", "nullable": true},
                        "status": {"type": "string", "enum": ["pending", "approved", "rejected", "returned_for_clarification"]},
                        "returned_reason": {"type": "string", "nullable": true},
                        "created_at": {"type": "string", "format": "date-time"},
                        "updated_at": {"type": "string", "format": "date-time"}
                    }
                },
                "CreateJobPostInput": {
                    "type": "object",
                    "required": ["manager_request_id", "location"],
                    "properties": {
                        "manager_request_id": {"type": "string", "format": "uuid"},
                        "location": {"type": "string"},
                        "terms_of_employment": {"type": "string", "nullable": true}
                    }
                },
                "UpdateJobPostInput": {
                    "type": "object",
                    "required": ["title", "description", "location", "qualifications"],
                    "properties": {
                        "title": {"type": "string"},
                        "description": {"type": "string"},
                        "location": {"type": "string"},
                        "qualifications": {"type": "string"},
                        "terms_of_employment": {"type": "string", "nullable": true}
                    }
                },
                "UpdateSearchMethodsInput": {
                    "type": "object",
                    "required": ["methods"],
                    "properties": {
                        "methods": {
                            "type": "array",
                            "minItems": 1,
                            "items": {"$ref": "#/components/schemas/SearchMethod"}
                        }
                    }
                },
                "SearchMethod": {
                    "type": "object",
                    "required": ["type"],
                    "properties": {
                        "type": {"type": "string"},
                        "provider": {"type": "string", "nullable": true},
                        "url": {"type": "string", "nullable": true},
                        "description": {"type": "string", "nullable": true}
                    }
                },
                "JobPost": {
                    "type": "object",
                    "required": ["id", "manager_request_id", "recruiter_id", "title", "description", "location", "qualifications", "search_methods", "search_methods_status", "version", "is_active", "created_at", "updated_at"],
                    "properties": {
                        "id": {"type": "string", "format": "uuid"},
                        "manager_request_id": {"type": "string", "format": "uuid"},
                        "recruiter_id": {"type": "string", "format": "uuid"},
                        "title": {"type": "string"},
                        "description": {"type": "string"},
                        "location": {"type": "string"},
                        "qualifications": {"type": "string"},
                        "terms_of_employment": {"type": "string", "nullable": true},
                        "search_methods": {
                            "type": "array",
                            "items": {"$ref": "#/components/schemas/SearchMethod"}
                        },
                        "search_methods_status": {"type": "string", "enum": ["draft", "pending_approval", "approved", "rejected"]},
                        "search_methods_approved_by": {"type": "string", "format": "uuid", "nullable": true},
                        "search_methods_approved_at": {"type": "string", "format": "date-time", "nullable": true},
                        "version": {"type": "integer"},
                        "is_active": {"type": "boolean"},
                        "created_at": {"type": "string", "format": "date-time"},
                        "updated_at": {"type": "string", "format": "date-time"}
                    }
                },
                "ApplicationDocumentInput": {
                    "type": "object",
                    "required": ["name", "url"],
                    "properties": {
                        "name": {"type": "string"},
                        "url": {"type": "string", "format": "uri"}
                    }
                },
                "CreateApplicationInput": {
                    "type": "object",
                    "required": ["job_post_id", "candidate_id", "resume_url"],
                    "properties": {
                        "job_post_id": {"type": "string", "format": "uuid"},
                        "candidate_id": {"type": "string", "format": "uuid"},
                        "resume_url": {"type": "string", "format": "uri", "description": "Link to the candidate CV"},
                        "documents": {
                            "type": "array",
                            "default": [],
                            "items": {"$ref": "#/components/schemas/ApplicationDocumentInput"}
                        }
                    }
                },
                "ApplicationDocument": {
                    "type": "object",
                    "required": ["name", "url", "uploaded_at"],
                    "properties": {
                        "name": {"type": "string"},
                        "url": {"type": "string", "format": "uri"},
                        "uploaded_at": {"type": "string", "format": "date-time"}
                    }
                },
                "Application": {
                    "type": "object",
                    "required": ["id", "job_post_id", "job_post_version", "candidate_id", "resume_url", "documents", "submitted_at", "created_at", "updated_at", "review_status", "advancement_documents", "review_id", "reviewer_id", "review_created_at", "review_updated_at"],
                    "properties": {
                        "id": {"type": "string", "format": "uuid"},
                        "job_post_id": {"type": "string", "format": "uuid"},
                        "job_post_version": {"type": "integer"},
                        "candidate_id": {"type": "string", "format": "uuid"},
                        "resume_url": {"type": "string", "format": "uri"},
                        "documents": {
                            "type": "array",
                            "items": {"$ref": "#/components/schemas/ApplicationDocument"}
                        },
                        "submitted_at": {"type": "string", "format": "date-time"},
                        "created_at": {"type": "string", "format": "date-time"},
                        "updated_at": {"type": "string", "format": "date-time"},
                        "review_status": {
                            "$ref": "#/components/schemas/ReviewStatus"
                        },
                        "advancement_documents": {
                            "type": "array",
                            "nullable": true,
                            "items": {"type": "string", "format": "uri"}
                        },
                        "review_id": {"type": "string", "format": "uuid", "nullable": true},
                        "reviewer_id": {"type": "string", "format": "uuid", "nullable": true},
                        "review_created_at": {"type": "string", "format": "date-time", "nullable": true},
                        "review_updated_at": {"type": "string", "format": "date-time", "nullable": true}
                    }
                },
                "ReviewStatus": {
                    "type": "string",
                    "enum": ["not_reviewed", "reviewed", "pending_manager", "advanced", "rejected"]
                },
                "ApplicationReviewInput": {
                    "type": "object",
                    "required": ["status"],
                    "properties": {
                        "status": {
                            "$ref": "#/components/schemas/ReviewStatus",
                            "description": "Use pending_manager, advanced, or rejected for recruiter decisions; use advanced or rejected for manager decisions."
                        },
                        "advancement_documents": {
                            "type": "array",
                            "nullable": true,
                            "items": {"type": "string", "format": "uri"}
                        }
                    }
                },
                "CreateInterviewInput": {
                    "type": "object",
                    "required": ["round_id", "application_id", "interview_type_id", "evaluator_id", "scheduled_at"],
                    "properties": {
                        "round_id": {"type": "string", "format": "uuid"},
                        "application_id": {"type": "string", "format": "uuid"},
                        "interview_type_id": {"type": "string", "format": "uuid"},
                        "evaluator_id": {"type": "string", "format": "uuid", "description": "Operational assessor account"},
                        "scheduled_at": {"type": "string", "format": "date-time"},
                        "location": {"type": "string", "nullable": true, "maxLength": 255},
                        "type": {"type": "string", "nullable": true, "maxLength": 100}
                    }
                },
                "Interview": {
                    "type": "object",
                    "required": ["id", "round_id", "application_id", "candidate_id", "job_post_id", "job_post_version", "interview_type_id", "evaluator_id", "scheduled_at", "status", "candidate_response", "created_at", "updated_at"],
                    "properties": {
                        "id": {"type": "string", "format": "uuid"},
                        "round_id": {"type": "string", "format": "uuid"},
                        "application_id": {"type": "string", "format": "uuid"},
                        "candidate_id": {"type": "string", "format": "uuid"},
                        "job_post_id": {"type": "string", "format": "uuid"},
                        "job_post_version": {"type": "integer"},
                        "interview_type_id": {"type": "string", "format": "uuid"},
                        "evaluator_id": {"type": "string", "format": "uuid"},
                        "scheduled_at": {"type": "string", "format": "date-time"},
                        "status": {"type": "string", "enum": ["scheduled", "not_scheduled"]},
                        "candidate_response": {"$ref": "#/components/schemas/InterviewResponseStatus"},
                        "location": {"type": "string", "nullable": true},
                        "type": {"type": "string", "nullable": true},
                        "created_at": {"type": "string", "format": "date-time"},
                        "updated_at": {"type": "string", "format": "date-time"}
                    }
                },
                "InterviewResponseStatus": {
                    "type": "string",
                    "enum": ["pending", "accepted", "refused"]
                },
                "UpdateInterviewScheduleInput": {
                    "type": "object",
                    "minProperties": 1,
                    "properties": {
                        "evaluator_id": {"type": "string", "format": "uuid", "description": "Operational assessor account"},
                        "scheduled_at": {"type": "string", "format": "date-time"}
                    }
                },
                "RespondToInterviewInput": {
                    "type": "object",
                    "required": ["candidate_response"],
                    "properties": {
                        "candidate_response": {"type": "string", "enum": ["accepted", "refused"]}
                    }
                },
                "CreateEvaluationInput": {
                    "type": "object",
                    "required": ["skill_assessed", "observations", "reasoning"],
                    "properties": {
                        "skill_assessed": {"type": "string", "maxLength": 255},
                        "score": {"type": "integer", "minimum": 0, "nullable": true},
                        "max_score": {"type": "integer", "minimum": 1, "default": 10},
                        "observations": {"type": "string"},
                        "reasoning": {"type": "string"},
                        "overall_assessment": {"type": "string", "enum": ["excellent", "good", "average", "poor"], "nullable": true}
                    }
                },
                "Evaluation": {
                    "type": "object",
                    "required": ["id", "interview_id", "evaluator_id", "skill_assessed", "max_score", "observations", "reasoning", "created_at", "updated_at"],
                    "properties": {
                        "id": {"type": "string", "format": "uuid"},
                        "interview_id": {"type": "string", "format": "uuid"},
                        "evaluator_id": {"type": "string", "format": "uuid"},
                        "skill_assessed": {"type": "string"},
                        "score": {"type": "integer", "nullable": true},
                        "max_score": {"type": "integer"},
                        "observations": {"type": "string"},
                        "reasoning": {"type": "string"},
                        "overall_assessment": {"type": "string", "enum": ["excellent", "good", "average", "poor"], "nullable": true},
                        "created_at": {"type": "string", "format": "date-time"},
                        "updated_at": {"type": "string", "format": "date-time"}
                    }
                },
                "ErrorResponse": {
                    "type": "object",
                    "required": ["error"],
                    "properties": {
                        "error": {
                            "type": "object",
                            "required": ["code", "message"],
                            "properties": {
                                "code": {"type": "string"},
                                "message": {"type": "string"}
                            }
                        }
                    }
                }
            }
        }
    }))
}
