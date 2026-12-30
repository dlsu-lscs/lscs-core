# AGENTS.md - LSCS Core

An API in Rust and a web app in Next.js. **Read [SPEC.md](SPEC.md) first.** It has the design, the build order, and what's done.

The old Go version is live on `main` and saved under the tag `go-final`, with its plans and logs. Don't follow it for new work.

## Rules

- **Never merge `dev` into `main`** until the new version has its own deployment. `main` is the live Go version.
- **This repo is public.** Never commit officer or member lists, names, emails or credentials. Use made-up people in tests.
- **Leave out the Laguna campus.**
- Branch from `dev` and open pull requests to `dev`.
- Turn on the commit hook with `git config core.hooksPath .githooks`, and don't skip it.
- Log major changes in `logs/<date>-<time>-<title>.md`.

## API

```
migrations/      Database structure, and the divisions, committees and positions
src/main.rs      Command line
src/app.rs       The web server's settings, routes and error answers
src/access.rs    Who may do what in LSCS Core
src/auth.rs      Google sign-in, sessions, and `Actor`, the signed-in person
src/tools.rs     What connected tools can ask, with their own keys
src/apps.rs      Managing those tools: keys, roles, and who gets each role
src/roles.rs     Who gains or loses a role when something changes
src/directory.rs The officer and member lists, to look at
src/people.rs    Finding people, correcting an email, and changing one officer during the year
src/history.rs   Recording and showing the change history
src/logs.rs      The log of requests. Never put a name, email or key in it
src/deputies.rs  Setting Deputy VPs
src/imports.rs   Importing lists from the web app
src/officers.rs  The officer import
src/members.rs   The member import
src/sheet.rs     Reads CSV files for both imports
src/years.rs     Officer years
src/catalog.rs   Looks up divisions, committees, areas and positions
tests/           Tests against a real database
openapi.json     Describes the API, made from the code
.githooks/       Quick checks before each commit
```

```bash
docker compose up -d --wait db
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

- Change the database only through a new file in `migrations/`. Never edit one that has been merged.
- Put rules in the database where possible, such as unique, foreign key and exclusion constraints.
- Always pass values to SQL with `bind`.
- Describe each route with `#[utoipa::path]`, add it to `routes()` in `src/app.rs`, then run `cargo run -- openapi > openapi.json`.
- Every route that needs a sign-in takes an `Actor`, then checks what that person may do. Put rules about who may do something in `src/access.rs`. Routes for tools take a `Caller` instead.
- Work out "today" with `years::today()`, which uses Manila time.
- Don't use `unwrap()`. Return the error, or use `expect` where failing is impossible.
- Test with `#[sqlx::test(migrator = "MIGRATIONS")]`, including the cases that must be refused.
- Error messages are read by officers, so say what to fix in plain words.

## Deployment

- `.github/workflows/002-deploy-dev.yml` deploys `dev`. The live workflows are only on `main`.
- Pin actions from outside GitHub to a full commit, like `docker/login-action@8aa5831... # v4.8.0`.
- `.dockerignore` lists what goes into the API image. Everything else stays out.

## Web app

Uses pnpm. Run `pnpm install`, `pnpm dev`, `pnpm format`, `pnpm lint` and `pnpm type-check` in `web/`.

- **Package manager**: pnpm (required)
- **Look**: matches lscs-tech-dashboard and lscs-docs. `src/app/globals.css` and most of `src/components/ui/` are copied from the dashboard, so make shared changes there too. Dark by default. Blue is for actions, gold for what's selected or needs attention, red for errors.
- **Icons**: `react-icons/fi`
- **Class names**: `cn` from the `cn` package
- **Pages**: `src/app/(app)/` holds the signed-in pages. `Shell` loads the member and sends signed-out people to `/login`. Keep `page.tsx` a server component that renders a component from `src/features/`.
- **Loading data**: put query options in `src/lib/queries.ts` and render them with `<Load>`, which handles the loading and error states. Each page handles its own empty state.
- **Changing data**: use `<Form>` or `useAction`, and show a message when it fails. Use `<Panel>` for a form that opens from a button, `<Confirm>` before removing anything, and `<CheckFirst>` when a change can affect who has access.
- **Access checks** use `me.can` from the API, and only decide what to show. Don't check position codes for access. The API must enforce them.

```tsx
export function CommitteeCount() {
  return (
    <Load query={useQuery(deputiesOptions)} what="deputies">
      {(committees) => <p>{committees.length}</p>}
    </Load>
  );
}
```
