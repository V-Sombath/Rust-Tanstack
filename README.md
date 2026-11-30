# Student CRUD API

A student-record application with a React/Vite client, a Rust/Axum API, and a PostgreSQL database.

## Features

- The API supports creating, listing, retrieving, updating, and deleting students.
- The client fetches and displays the student list with TanStack Query.
- The client can create students; Edit and Delete controls are present but not yet connected to the API.
- Student records contain an `id`, `name`, and `address`.

## Requirements

- Rust and Cargo
- Node.js and npm
- PostgreSQL

## Configure the server

From the `server` directory, copy the example env file and replace the database placeholders with your local PostgreSQL details:

```powershell
Copy-Item .env.example .env
```

Create the database named in `DATABASE_URL`, then apply the schema migration. From the `server` directory, run:

```powershell
psql "postgresql://USER:PASSWORD@localhost:5432/DATABASE_NAME" -f .\migrations\20261130145404_create_students_table.sql
```

The server does not run migrations automatically.

Configure the client in `client/.env`:

```env
VITE_API_URL=http://localhost:3000
```

Client environment variables must use the `VITE_` prefix. Do not put secrets in client env files; Vite exposes these values in the browser bundle.

## Run the application

Start the API in one terminal:

```powershell
cd D:\CRUD-API\server
cargo run
```

Start the client in another terminal:

```powershell
cd D:\CRUD-API\client
npm install
npm run dev
```

Open the Vite URL shown in the terminal (normally `http://localhost:5173`). The API listens at `http://localhost:3000`; the client reads its API base URL from `VITE_API_URL`. `CREDENTIAL_URL` must match the client's origin for CORS.

## Client-side caching

The client uses TanStack Query to cache the student list under the `["students"]` query key:

- The list stays fresh for 30 seconds (`staleTime: 30_000`).
- The **Refetch Data** button uses the same query options, so it reuses cached data while fresh and requests the API once the data is stale.
- Creating a student invalidates the student-list query so the list can update with the new record.
- The cache is in memory; refreshing the browser starts a new session and fetches the list again.

## API endpoints

| Method | Path | Purpose |
| --- | --- | --- |
| `GET` | `/students` | List students |
| `POST` | `/students` | Create a student |
| `GET` | `/students/{id}` | Get one student |
| `PATCH` | `/students/{id}` | Update a student's provided fields |
| `DELETE` | `/students/{id}` | Delete a student |

Create a student with a JSON body such as:

```json
{
  "name": "Sample Student",
  "address": "1 Example Street"
}
```

## Client checks

From `client`, run:

```powershell
npm run lint
npm run build
```