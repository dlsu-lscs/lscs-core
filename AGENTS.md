# AGENTS.md - LSCS Core (Monorepo)

Guidelines for AI agents working in this Go/Echo + Next.js monorepo.

## Project Overview

This is a **monorepo** with two main components:

### Backend (Go/Echo)
- **Language**: Go 1.24
- **Framework**: Echo v4
- **Database**: MySQL with sqlc for type-safe SQL
- **Module**: `github.com/dlsu-lscs/lscs-core-api`

### Frontend (Next.js)
- **Framework**: Next.js 14+ (App Router)
- **Language**: TypeScript
- **Styling**: Tailwind CSS
- **UI Components**: shadcn/ui, with the same theme and layout as lscs-tech-dashboard and lscs-docs
- **State**: TanStack Query, and React state for everything else

**See `PLAN.md`** for project roadmap, phases, and current status.

## Monorepo Structure

```
lscs-core-api/
├── cmd/api/main.go           # Go API entry point
├── internal/                 # Go backend code
│   auth/                     # Authentication handlers
│   committee/                # Committee handlers
│   database/                 # Database connection
│   helpers/                  # Shared utilities
│   member/                   # Member handlers, DTOs
│   middlewares/              # Echo middlewares
│   repository/               # sqlc-generated code
│   server/                   # Server setup
│   shared/                   # Shared types
├── query.sql                 # SQL queries for sqlc
├── schema.sql                # Database schema
├── migrations/               # Goose migrations
├── logs/                     # Change logs
└── web/                      # Next.js frontend
    ├── src/
    │   ├── app/              # Next.js App Router pages
    │   ├── components/       # React components
    │   ├── features/         # Code that belongs to one feature
    │   ├── lib/              # API client, queries, helpers
    │   └── hooks/            # React hooks
    ├── public/               # Static assets
    └── ...config files
```

## Build/Run/Test Commands

### Backend (Go)

```bash
cd /home/eisen/work/dlsu-y3/lscs/lscs-core-api

# Build and run
make build              # Build to ./main
make run                # Run directly
make watch              # Live reload with Air
make test               # Run all tests

# Single test
go test -v ./internal/member

# Code generation
sqlc generate           # Regenerate repository code

# Database migrations
make migrate-up
make migrate-down
make migrate-status
make migrate-create
```

### Frontend (Next.js)

```bash
cd /home/eisen/work/dlsu-y3/lscs/lscs-core-api/web

# Install dependencies (pnpm is required)
pnpm install

# Development
pnpm dev

# Build for production
pnpm build

# Start production server
pnpm start

# Lint
pnpm lint
```

## Backend Code Style Guidelines

### Import Organization

Group imports: standard library, external packages, internal packages (blank lines between):

```go
import (
    "database/sql"
    "net/http"

    "github.com/labstack/echo/v4"

    "github.com/dlsu-lscs/lscs-core-api/internal/database"
)
```

### Naming Conventions

- **Packages**: lowercase single words (`member`, `auth`, `helpers`)
- **Exported types**: PascalCase (`Handler`, `EmailRequest`, `Service`)
- **Unexported types**: camelCase (`service`, `mockDBService`)
- **Handler methods**: `VerbNounHandler` or `VerbNoun` (`GetMemberInfo`, `CheckEmailHandler`)
- **JSON fields**: snake_case in struct tags (`json:"full_name"`)
- **Interfaces**: Name by behavior, often ending in `-er` or describe capability

### Handler Pattern

```go
type Handler struct {
    dbService database.Service
}

func NewHandler(dbService database.Service) *Handler {
    return &Handler{dbService: dbService}
}

func (h *Handler) GetMemberInfo(c echo.Context) error {
    ctx := c.Request().Context()
    q := repository.New(h.dbService.GetConnection())
    // ... handler logic
}
```

## Frontend Code Style Guidelines

- **Package manager**: pnpm (required)
- **Look**: matches lscs-tech-dashboard and lscs-docs. `src/app/globals.css` and most of `src/components/ui/` are copied from the dashboard, so make shared changes there too. Dark by default. Blue is for actions, gold for what's selected or needs attention, red for errors.
- **Icons**: `react-icons/fi`
- **Class names**: `cn` from the `cn` package
- **Pages**: `src/app/(app)/` holds the signed-in pages. `Shell` loads the member and sends signed-out people to `/login`. Keep `page.tsx` a server component that renders a component from `src/features/`.
- **Loading data**: put query options in `src/lib/queries.ts` and render them with `<Load>`, which handles the loading and error states. Each page handles its own empty state.
- **Changing data**: use `<Form>` or `useAction`, and show a message when it fails.
- **Access checks** in `src/lib/access.ts` only decide what to show. The API must enforce them.

```tsx
export function ApiKeyCount() {
  return (
    <Load query={useQuery(apiKeysOptions)} what="your API keys">
      {(keys) => <p>{keys.length}</p>}
    </Load>
  );
}
```

## Important Notes

### Backend
1. **DO NOT edit files in `internal/repository/`** - auto-generated by sqlc
2. **Run `sqlc generate`** after modifying `query.sql` or `schema.sql`
3. **Environment variables** are loaded via `godotenv`
4. **Required env vars**: `DB_*`, `JWT_SECRET`, `GOOGLE_CLIENT_ID`, etc.

### Frontend
1. **Use pnpm** for all package management
2. **shadcn/ui components** go in `src/components/ui/`
3. **Custom components** go in `src/components/`
4. **API routes** are on the Go backend, not Next.js API routes
5. **Environment variables** prefixed with `NEXT_PUBLIC_` are exposed to client

## Database Migrations

See backend section for migration commands.

## Change Logs

Major changes are logged in `logs/` directory:

```
logs/<timestamp>-phase<X>-<descriptive-title>.md
```

Examples:
- `logs/20260127-2200-phase1-fix-security-add-validation.md`
- `logs/20260202-0123-phase6-image-upload.md`

## Docker Commands

### Build Docker Images

```bash
# Build API image
docker build -t ghcr.io/<org>/lscs-core-api-api:latest -f Dockerfile.api .

# Build Web image
docker build -t ghcr.io/<org>/lscs-core-api-web:latest -f web/Dockerfile ./web
```

### Run Docker Containers

```bash
# Run API container
docker run -p 8080:8080 ghcr.io/<org>/lscs-core-api-api:latest

# Run Web container
docker run -p 3000:3000 ghcr.io/<org>/lscs-core-api-web:latest
```

## CI/CD Workflows

This project uses GitHub Actions for CI/CD with separate workflows for API and Web:

| Workflow | Trigger | Output |
|----------|---------|--------|
| `001-test.yml` | Push to Go or Web files | Test results |
| `002-build-push-api.yml` | Changes to Go files | API Docker image |
| `003-build-push-web.yml` | Changes to Web files | Web Docker image |
| `004-deploy-api.yml` | After API build completes | Triggers Dokploy deployment |
| `005-deploy-web.yml` | After Web build completes | Triggers Dokploy deployment |

### Path-Based Triggers

- **API changes** (`**/*.go`, `go.mod`, `go.sum`, `Dockerfile.api`) → Only rebuilds API
- **Web changes** (`web/**`, `web/Dockerfile`) → Only rebuilds Web
- **Both changed** → Both services rebuild independently
