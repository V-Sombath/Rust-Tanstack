use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use serde::{Deserialize, Serialize};
use sqlx::{FromRow, PgPool};

#[derive(Serialize, FromRow)]
pub struct Student {
    id: i32,
    name: String,
    address: String,
}

#[derive(Deserialize)]
pub struct CreateStudent {
    name: String,
    address: String,
}

#[derive(Deserialize)]
pub struct UpdateStudent {
    name: Option<String>,
    address: Option<String>,
}

pub async fn list_students(
    State(pool): State<PgPool>,
) -> Result<Json<Vec<Student>>, (StatusCode, &'static str)> {
    let students =
        sqlx::query_as::<_, Student>("SELECT id, name, address FROM students ORDER BY id")
            .fetch_all(&pool)
            .await
            .map_err(|error| internal_server_error("Unexpected error: ", error))?;

    Ok(Json(students))
}

pub async fn create_student(
    State(pool): State<PgPool>,
    Json(student): Json<CreateStudent>,
) -> Result<(StatusCode, Json<Student>), (StatusCode, &'static str)> {
    let student = sqlx::query_as::<_, Student>(
        "INSERT INTO students (name, address) VALUES ($1, $2) RETURNING id, name, address",
    )
    .bind(student.name)
    .bind(student.address)
    .fetch_one(&pool)
    .await
    .map_err(|error| internal_server_error("Unexpected error: ", error))?;

    Ok((StatusCode::CREATED, Json(student)))
}

pub async fn select_student(
    State(pool): State<PgPool>,
    Path(id): Path<i32>,
) -> Result<Json<Student>, (StatusCode, &'static str)> {
    let student =
        sqlx::query_as::<_, Student>("SELECT id, name, address FROM students WHERE id = $1")
            .bind(id)
            .fetch_optional(&pool)
            .await
            .map_err(|error| internal_server_error("Unexpected error: ", error))?
            .ok_or((StatusCode::NOT_FOUND, "Student not found"))?;

    Ok(Json(student))
}

pub async fn update_student(
    State(pool): State<PgPool>,
    Path(id): Path<i32>,
    Json(student): Json<UpdateStudent>,
) -> Result<Json<Student>, (StatusCode, &'static str)> {
    let student = sqlx::query_as::<_, Student>(
        "UPDATE students
         SET name = COALESCE($1, name), address = COALESCE($2, address)
         WHERE id = $3
         RETURNING id, name, address",
    )
    .bind(student.name)
    .bind(student.address)
    .bind(id)
    .fetch_optional(&pool)
    .await
    .map_err(|error| internal_server_error("Unexpected error: ", error))?
    .ok_or((StatusCode::NOT_FOUND, "Student not found"))?;

    Ok(Json(student))
}

pub async fn delete_student(
    State(pool): State<PgPool>,
    Path(id): Path<i32>,
) -> Result<StatusCode, (StatusCode, &'static str)> {
    let result = sqlx::query("DELETE FROM students WHERE id = $1")
        .bind(id)
        .execute(&pool)
        .await
        .map_err(|error| internal_server_error("Unexpected error: ", error))?;

    if result.rows_affected() == 0 {
        return Err((StatusCode::NOT_FOUND, "Student not found"));
    }

    Ok(StatusCode::NO_CONTENT)
}

fn internal_server_error(operation: &str, error: sqlx::Error) -> (StatusCode, &'static str) {
    eprintln!("Failed to {operation}: {error}");
    (
        StatusCode::INTERNAL_SERVER_ERROR,
        "Internal Server Error",
    )
}
