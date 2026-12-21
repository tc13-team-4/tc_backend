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
            "/register": {
                "post": {
                    "operationId": "register",
                    "summary": "Register an account",
                    "description": "Creates an account and returns an access token.",
                    "requestBody": {
                        "required": true,
                        "content": {
                            "application/json": {
                                "schema": {
                                    "$ref": "#/components/schemas/RegisterRequest"
                                }
                            }
                        }
                    },
                    "responses": {
                        "201": {
                            "description": "Account created",
                            "content": {
                                "application/json": {
                                    "schema": {
                                        "$ref": "#/components/schemas/RegisterResponse"
                                    }
                                }
                            }
                        },
                        "409": {
                            "description": "Email already registered",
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
                "RegisterRequest": {
                    "type": "object",
                    "required": ["name", "email", "password", "role"],
                    "properties": {
                        "name": {"type": "string"},
                        "email": {"type": "string", "format": "email"},
                        "password": {"type": "string"},
                        "role": {"$ref": "#/components/schemas/AccountRole"}
                    }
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
                "RegisterResponse": {
                    "type": "object",
                    "required": ["id", "name", "email", "role", "access_token"],
                    "properties": {
                        "id": {"type": "string", "format": "uuid"},
                        "name": {"type": "string"},
                        "email": {"type": "string", "format": "email"},
                        "role": {"$ref": "#/components/schemas/AccountRole"},
                        "access_token": {"type": "string"}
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
