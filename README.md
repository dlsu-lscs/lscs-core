# LSCS Core

LSCS Core knows who the members and officers of La Salle Computer Society are, what position each officer holds, and what role that gives them in each LSCS tool.

**This branch is a rewrite in Rust and isn't deployed.** The live version is the Go code on `main`. Don't merge `dev` into `main` until the new version has its own deployment.

[SPEC.md](SPEC.md) explains the design and what's built so far.

## Set up

You need [Rust](https://rustup.rs) and Docker. The right Rust version installs itself.

```bash
cp .env.example .env
git config core.hooksPath .githooks   # quick checks before each commit
docker compose up -d --wait db
cargo run -- migrate
```

## Import the lists

Everything belongs to an officer year and ends with it, so each new year starts with a new import.

Directory admins do this on the web app's **Import** page. It shows what would change before saving, and adds the officer year if it isn't there yet.

A new database has no admins, so add the first one from the server. Then they can sign in and import everyone else:

```bash
lscs-core add-year "AY 2026-2027" 2026-09-01 2027-08-31
printf 'Name,Email,Position,Division\nAna Lee,ana_lee@dlsu.edu.ph,EVP,Technology\n' > /tmp/first.csv
lscs-core import-officers /tmp/first.csv --confirm
```

Both lists can also be imported from the command line:

```bash
cargo run -- add-year "AY 2026-2027" 2026-09-01 2027-08-31   # once a year, September 1 to August 31
cargo run -- import-officers officers.csv                    # shows what would change
cargo run -- import-officers officers.csv --confirm          # saves it
cargo run -- import-members members.csv --confirm            # the same, for members
```

| List | Importing it again in the same year |
|---|---|
| Officers | **The file is the whole list.** Anyone who isn't in it loses their position that day |
| Members | Only adds people, so you can import late sign-ups on their own |

Officers count as members, so they don't have to be in both lists.

A directory admin can also change one officer at a time, on the **People** page. **Update your officer list too,** or the next import will undo the change.

**The Officers and Members tabs of the CSO organization database work as they are.** Export each tab as a CSV. You don't need the main page.

For any other file, use these columns:

| Column | What to write |
|---|---|
| Full name | Or First name and Surname |
| Email | Their `@dlsu.edu.ph` address |
| Position | *Officers only.* President, EVP, VP, AVP, CT or JO, or the full name. Deputy VPs are chosen in the web app instead |
| Committee | *Officers only.* Blank for the President and EVPs |
| Division | *Optional.* Only EVPs need it: Internals, Externals, Operations or Technology |
| Area | *Optional.* For Technology AVPs |
| Start date | *Optional.* Like `2026-08-24`. Without it, the first list of the year starts with the year, and anyone added later starts that day |

- Someone with two positions gets two rows.
- In Excel, save the file as "CSV UTF-8" so names with ñ are read correctly.
- Other columns, such as ID numbers, are ignored and never stored.
- This repo is public, so never commit a list. Git ignores CSV and Excel files in the main folder.

## Run the web app

Add the Google client ID and secret to `.env`, then run the API and the web app in two terminals:

```bash
cargo run -- serve
cd web && pnpm install && pnpm dev
```

Open http://localhost:3000. Only this year's officers and members can sign in, so import the lists first.

## See who's in LSCS

The **Dashboard** shows who leads each division and committee this year, and which seats are empty. Choose a committee to see its officers. Anyone who can't see the **People** page gets the same chart without names.

The **People** page lists each year's officers and members, and the positions nobody holds. It's for the President, EVPs and VPs, and the Technology deputies. Directory admins can also give someone a position, replace who has it, or end it. They see who gains or loses access before saving. Next year's officers stay hidden until their year starts.

They can also correct someone's email, with the pencil beside it. The person keeps their positions and access, but has to sign in again with the new email. **Correct it in your list too,** or the next import will add the old email as a new person.

## Deputy VPs

The President, EVPs and VPs choose deputies on the **Deputies** page, not in the officer list.

- The President sets them for any committee, an EVP for their division, and a VP for their own committee.
- A committee can have two at most, chosen from its AVPs and trainees. They keep their own position too.
- Importing the officer list again keeps them, unless they're no longer an AVP or trainee of that committee.

## Ask from another tool

On the **Connected tools** page, a directory admin adds the tool and makes its key, which is shown only once. That's all a tool needs. Send the key only from the tool's server, never from a browser:

```bash
curl https://<API address>/member -H "Authorization: Bearer $CORE_API_KEY" \
  -H 'Content-Type: application/json' -d '{"email": "ana_lee@dlsu.edu.ph"}'
```

The answer has the person's positions. There are two ways to use it:

- **The tool decides.** It works out what someone can do from their position, such as `position_id` and `division_id`.
- **Core decides who gets a role.** Under **Roles (optional)** on the tool's page, add roles such as `admin`, and choose which positions or people get each one. They come back as `roles`, and the page lists who has them and why. The tool still decides what each role can do.

**In the tool:**

- Don't keep a list of names or emails. Use the position or `roles`, so a new officer year needs no change.
- Ask at sign-in, and again every few minutes while they're signed in.
- If the answer is a 404 with `"state": "absent"`, they aren't in LSCS, so end their access. If Core doesn't answer, keep the last answer for a while.
- To store people, save Core's `id`. It stays the same if their name or position changes. Each deployment of Core has its own IDs.

## See what happened

Directory admins can see this on the **Activity** page:

- **Changes:** who changed what.
- **Requests:** what each tool asked for in the last 30 days, and which keys and sign-ins were refused.

The server's own log has a line for every request. The requests and the server's log never have names, emails or keys.

## Check your changes

```bash
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

The tests need the local database. Each one creates its own and leaves your data alone.

For the web app, run `pnpm format:check`, `pnpm lint`, `pnpm type-check` and `pnpm build` in `web/`.

| When | What's checked |
|---|---|
| Each commit | Formatting, and that no member list, PDF or `.env` file is included |
| Each pull request | All of the commands above, on GitHub. The web app's are skipped if it didn't change. Packages are also checked for serious security problems |

[openapi.json](openapi.json) describes the API for the tools that use it. If you change a route, update it, or the tests fail:

```bash
cargo run -- openapi > openapi.json
```

## Deploy

Every push to `dev` is tested, built into two images (`lscs-core-api:dev` and `lscs-core-web:dev` on GHCR) and deployed by Dokploy. It never touches the live apps on `main`. Until it's set up, GitHub skips all of this.

**Set up once**

1. In Dokploy, add a PostgreSQL database, an API app and a web app, each separate from the live ones.
2. Give the API app the settings in [.env.example](.env.example), with its real addresses. It updates its own database structure when it starts. The web app needs only `API_URL`, which it reads when it starts.
3. In the Google client, add `<API address>/auth/google/callback` as a redirect address.
4. In GitHub, under **Settings → Secrets and variables → Actions**, add these. Add the variable last, because it turns deployments on.

| Kind | Name | Value |
|---|---|---|
| Secret | `DEV_DOKPLOY_API_APPLICATION_ID` | The new API app's ID |
| Secret | `DEV_DOKPLOY_WEB_APPLICATION_ID` | The new web app's ID |
| Variable | `DEV_API_URL` | The new API's address |

`DOKPLOY_URL` and `DOKPLOY_API_KEY` are already there.

**Release a version:** push a tag like `v3.0.0`. GitHub then writes a release that lists what changed.
