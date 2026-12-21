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
