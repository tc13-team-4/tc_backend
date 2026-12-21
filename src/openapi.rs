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
            },
            "/applications/{application_id}/finalist-marks": {
                "get": {
                    "operationId": "listFinalistMarks",
                    "summary": "List finalist criterion marks for an application",
                    "description": "Returns submitted marks and the caller's own private drafts. Missing marks and other reviewers' private drafts report `pending`.",
                    "security": [{"bearerAuth": []}],
                    "parameters": [
                        {
                            "name": "application_id",
                            "in": "path",
                            "required": true,
                            "schema": {"type": "string", "format": "uuid"}
                        }
                    ],
                    "responses": {
                        "200": {
                            "description": "Finalist marks retrieved",
                            "content": {
                                "application/json": {
                                    "schema": {
                                        "$ref": "#/components/schemas/ApplicationFinalistMarksResponse"
                                    }
                                }
                            }
                        },
                        "401": {"description": "Unauthorized", "content": {"application/json": {"schema": {"$ref": "#/components/schemas/ErrorResponse"}}}},
                        "403": {"description": "Forbidden", "content": {"application/json": {"schema": {"$ref": "#/components/schemas/ErrorResponse"}}}},
                        "404": {"description": "Application not found", "content": {"application/json": {"schema": {"$ref": "#/components/schemas/ErrorResponse"}}}}
                    }
                }
            },
            "/applications/{application_id}/finalist-marks/{criterion}/draft": {
                "put": {
                    "operationId": "saveFinalistMarkDraft",
                    "summary": "Save a private draft mark for a finalist and criterion",
                    "description": "Only hiring_manager (owner) and hr_director can save drafts. Drafts are visible only to their author.",
                    "security": [{"bearerAuth": []}],
                    "parameters": [
                        {"name": "application_id", "in": "path", "required": true, "schema": {"type": "string", "format": "uuid"}},
                        {"name": "criterion", "in": "path", "required": true, "schema": {"type": "string"}}
                    ],
                    "requestBody": {
                        "required": true,
                        "content": {
                            "application/json": {
                                "schema": {"$ref": "#/components/schemas/SaveDraftRequest"}
                            }
                        }
                    },
                    "responses": {
                        "200": {"description": "Draft saved", "content": {"application/json": {"schema": {"$ref": "#/components/schemas/FinalistCriterionMark"}}}},
                        "400": {"description": "Validation error", "content": {"application/json": {"schema": {"$ref": "#/components/schemas/ErrorResponse"}}}},
                        "401": {"description": "Unauthorized", "content": {"application/json": {"schema": {"$ref": "#/components/schemas/ErrorResponse"}}}},
                        "403": {"description": "Forbidden", "content": {"application/json": {"schema": {"$ref": "#/components/schemas/ErrorResponse"}}}},
                        "404": {"description": "Application not found", "content": {"application/json": {"schema": {"$ref": "#/components/schemas/ErrorResponse"}}}},
                        "409": {"description": "Already submitted", "content": {"application/json": {"schema": {"$ref": "#/components/schemas/ErrorResponse"}}}}
                    }
                }
            },
            "/applications/{application_id}/finalist-marks/{criterion}/submit": {
                "post": {
                    "operationId": "submitFinalistMark",
                    "summary": "Submit a finalist criterion mark",
                    "description": "Requires a whole-number percentage (0-100, where 0 is valid) and a non-blank note. Records an immutable revision and audit entry without modifying assessor scores.",
                    "security": [{"bearerAuth": []}],
                    "parameters": [
                        {"name": "application_id", "in": "path", "required": true, "schema": {"type": "string", "format": "uuid"}},
                        {"name": "criterion", "in": "path", "required": true, "schema": {"type": "string"}}
                    ],
                    "requestBody": {
                        "required": true,
                        "content": {
                            "application/json": {
                                "schema": {"$ref": "#/components/schemas/SubmitMarkRequest"}
                            }
                        }
                    },
                    "responses": {
                        "200": {"description": "Mark submitted", "content": {"application/json": {"schema": {"$ref": "#/components/schemas/FinalistCriterionMark"}}}},
                        "400": {"description": "Validation error", "content": {"application/json": {"schema": {"$ref": "#/components/schemas/ErrorResponse"}}}},
                        "401": {"description": "Unauthorized", "content": {"application/json": {"schema": {"$ref": "#/components/schemas/ErrorResponse"}}}},
                        "403": {"description": "Forbidden", "content": {"application/json": {"schema": {"$ref": "#/components/schemas/ErrorResponse"}}}},
                        "404": {"description": "Application not found", "content": {"application/json": {"schema": {"$ref": "#/components/schemas/ErrorResponse"}}}},
                        "409": {"description": "Evidence revision conflict", "content": {"application/json": {"schema": {"$ref": "#/components/schemas/ErrorResponse"}}}}
                    }
                }
            },
            "/applications/{application_id}/finalist-marks/{criterion}/revisions": {
                "get": {
                    "operationId": "listFinalistMarkRevisions",
                    "summary": "List attributed revision history for a finalist criterion",
                    "description": "Returns attributed revisions for submitted marks plus the caller's own draft revisions.",
                    "security": [{"bearerAuth": []}],
                    "parameters": [
                        {"name": "application_id", "in": "path", "required": true, "schema": {"type": "string", "format": "uuid"}},
                        {"name": "criterion", "in": "path", "required": true, "schema": {"type": "string"}}
                    ],
                    "responses": {
                        "200": {
                            "description": "Revisions retrieved",
                            "content": {
                                "application/json": {
                                    "schema": {
                                        "type": "array",
                                        "items": {"$ref": "#/components/schemas/FinalistCriterionMarkRevision"}
                                    }
                                }
                            }
                        },
                        "400": {"description": "Validation error", "content": {"application/json": {"schema": {"$ref": "#/components/schemas/ErrorResponse"}}}},
                        "401": {"description": "Unauthorized", "content": {"application/json": {"schema": {"$ref": "#/components/schemas/ErrorResponse"}}}},
                        "403": {"description": "Forbidden", "content": {"application/json": {"schema": {"$ref": "#/components/schemas/ErrorResponse"}}}},
                        "404": {"description": "Application not found", "content": {"application/json": {"schema": {"$ref": "#/components/schemas/ErrorResponse"}}}}
                    }
                }
            },
            "/finalist-marks/{mark_id}/draft": {
                "put": {
                    "operationId": "updateFinalistMarkDraftById",
                    "summary": "Update your own draft mark by ID",
                    "description": "Rejects cross-reviewer edits with 403 Forbidden.",
                    "security": [{"bearerAuth": []}],
                    "parameters": [
                        {"name": "mark_id", "in": "path", "required": true, "schema": {"type": "string", "format": "uuid"}}
                    ],
                    "requestBody": {
                        "required": true,
                        "content": {
                            "application/json": {
                                "schema": {"$ref": "#/components/schemas/SaveDraftRequest"}
                            }
                        }
                    },
                    "responses": {
                        "200": {"description": "Draft updated", "content": {"application/json": {"schema": {"$ref": "#/components/schemas/FinalistCriterionMark"}}}},
                        "400": {"description": "Validation error", "content": {"application/json": {"schema": {"$ref": "#/components/schemas/ErrorResponse"}}}},
                        "401": {"description": "Unauthorized", "content": {"application/json": {"schema": {"$ref": "#/components/schemas/ErrorResponse"}}}},
                        "403": {"description": "Cross-reviewer edit or role denied", "content": {"application/json": {"schema": {"$ref": "#/components/schemas/ErrorResponse"}}}},
                        "404": {"description": "Mark not found", "content": {"application/json": {"schema": {"$ref": "#/components/schemas/ErrorResponse"}}}},
                        "409": {"description": "Already submitted", "content": {"application/json": {"schema": {"$ref": "#/components/schemas/ErrorResponse"}}}}
                    }
                }
            },
            "/finalist-marks/{mark_id}/submit": {
                "post": {
                    "operationId": "submitFinalistMarkById",
                    "summary": "Submit or revise your own mark by ID",
                    "description": "Rejects cross-reviewer edits with 403 Forbidden.",
                    "security": [{"bearerAuth": []}],
                    "parameters": [
                        {"name": "mark_id", "in": "path", "required": true, "schema": {"type": "string", "format": "uuid"}}
                    ],
                    "requestBody": {
                        "required": true,
                        "content": {
                            "application/json": {
                                "schema": {"$ref": "#/components/schemas/SubmitMarkRequest"}
                            }
                        }
                    },
                    "responses": {
                        "200": {"description": "Mark submitted", "content": {"application/json": {"schema": {"$ref": "#/components/schemas/FinalistCriterionMark"}}}},
                        "400": {"description": "Validation error", "content": {"application/json": {"schema": {"$ref": "#/components/schemas/ErrorResponse"}}}},
                        "401": {"description": "Unauthorized", "content": {"application/json": {"schema": {"$ref": "#/components/schemas/ErrorResponse"}}}},
                        "403": {"description": "Cross-reviewer edit or role denied", "content": {"application/json": {"schema": {"$ref": "#/components/schemas/ErrorResponse"}}}},
                        "404": {"description": "Mark not found", "content": {"application/json": {"schema": {"$ref": "#/components/schemas/ErrorResponse"}}}},
                        "409": {"description": "Evidence revision conflict", "content": {"application/json": {"schema": {"$ref": "#/components/schemas/ErrorResponse"}}}}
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
                "SaveDraftRequest": {
                    "type": "object",
                    "properties": {
                        "percentage": {"type": "integer", "minimum": 0, "maximum": 100, "nullable": true},
                        "note": {"type": "string", "nullable": true}
                    }
                },
                "SubmitMarkRequest": {
                    "type": "object",
                    "required": ["percentage", "note"],
                    "properties": {
                        "percentage": {"type": "integer", "minimum": 0, "maximum": 100},
                        "note": {"type": "string"},
                        "expected_evidence_revision": {"type": "integer", "minimum": 1, "nullable": true}
                    }
                },
                "CriterionMarkStatus": {
                    "type": "string",
                    "enum": ["draft", "submitted"]
                },
                "ReviewerMarkState": {
                    "type": "string",
                    "enum": ["pending", "draft", "submitted"]
                },
                "FinalistCriterionMark": {
                    "type": "object",
                    "properties": {
                        "id": {"type": "string", "format": "uuid"},
                        "application_id": {"type": "string", "format": "uuid"},
                        "criterion": {"type": "string"},
                        "author_id": {"type": "string", "format": "uuid"},
                        "author_role": {"$ref": "#/components/schemas/AccountRole"},
                        "status": {"$ref": "#/components/schemas/CriterionMarkStatus"},
                        "percentage": {"type": "integer", "minimum": 0, "maximum": 100, "nullable": true},
                        "note": {"type": "string", "nullable": true},
                        "evidence_revision": {"type": "integer"},
                        "current_revision": {"type": "integer"},
                        "created_at": {"type": "string", "format": "date-time"},
                        "updated_at": {"type": "string", "format": "date-time"}
                    }
                },
                "FinalistCriterionMarkRevision": {
                    "type": "object",
                    "properties": {
                        "id": {"type": "string", "format": "uuid"},
                        "mark_id": {"type": "string", "format": "uuid"},
                        "revision_number": {"type": "integer"},
                        "application_id": {"type": "string", "format": "uuid"},
                        "criterion": {"type": "string"},
                        "author_id": {"type": "string", "format": "uuid"},
                        "author_role": {"$ref": "#/components/schemas/AccountRole"},
                        "status": {"$ref": "#/components/schemas/CriterionMarkStatus"},
                        "percentage": {"type": "integer", "minimum": 0, "maximum": 100, "nullable": true},
                        "note": {"type": "string", "nullable": true},
                        "evidence_revision": {"type": "integer"},
                        "created_at": {"type": "string", "format": "date-time"}
                    }
                },
                "CriterionStatusSummary": {
                    "type": "object",
                    "properties": {
                        "criterion": {"type": "string"},
                        "hiring_manager": {"$ref": "#/components/schemas/ReviewerMarkState"},
                        "hr_director": {"$ref": "#/components/schemas/ReviewerMarkState"}
                    }
                },
                "ApplicationFinalistMarksResponse": {
                    "type": "object",
                    "properties": {
                        "application_id": {"type": "string", "format": "uuid"},
                        "evidence_revision": {"type": "integer"},
                        "marks": {"type": "array", "items": {"$ref": "#/components/schemas/FinalistCriterionMark"}},
                        "criteria": {"type": "array", "items": {"$ref": "#/components/schemas/CriterionStatusSummary"}}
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
