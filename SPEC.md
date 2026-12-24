# LSCS Core v3

Core is the one place that knows who is in LSCS, what position they hold this year, and what role that gives them in each LSCS tool.

**Status:** draft, not approved. The Go version is saved under the tag `go-final`.

## Why

lscs-tech-dashboard and lscs-docs both copy members from Core, then each decides who is a head or an admin in its own way. Every new tool would repeat that, and every yearly turnover would have to be done once per tool.

## How roles work

Core decides **which role** someone has. Each tool decides **what that role can do**.

| Core owns | Each tool owns |
|---|---|
| People and whether they're active | Its own data |
| Officer years, committees and positions | What each role may do |
| Roles per tool, such as `admin` in the tech dashboard | Rules about single records, such as "leads this project" |

Core never answers questions like "can Ana edit deliverable 12?". It would need every tool's data, and every click in every tool would depend on it.

**A role comes from one of two places:**

1. **A position.** For example, "VP of a tech committee is `head` in the tech dashboard". This covers most people and updates itself at turnover.
2. **A person.** For exceptions, such as an extra admin.

**Rules**

- Every position and role belongs to one officer year and ends with it.
- Someone can hold more than one position in a year.
- Only Core admins can change positions and roles, and nobody can change their own. There should always be at least two admins.
- Every change records who made it and when.
- An app only sees its own roles.

## Data

| Table | Holds |
|---|---|
| `people` | Name, DLSU email, active or not |
| `officer_years` | Name, start and end dates |
| `committees`, `positions` | Codes and names, such as `RND` and `VP` |
| `appointments` | Person + position + committee + officer year |
| `apps`, `app_keys` | Each connected tool and its keys, stored as hashes |
| `app_roles` | The roles each tool has |
| `role_grants` | A role given to a position or a person for one officer year |
| `audit_log` | Who changed what, and when |

Student IDs, contact numbers and social links aren't stored. No connected tool keeps them, and an ID number shouldn't identify people across tools. Add a field only when a tool needs it.

## API for tools

Each tool sends its own key from its backend. Keys are random, checked in the database on every request, and can be revoked at any time.

| Request | Returns |
|---|---|
| `GET /members?committee=RND,...` | Active members, their positions, and their roles in the calling tool |
| `POST /member` with an email | The same for one person. The email is in the body to keep it out of access logs |
| `GET /committees` | Committees and their codes |

`GET /members` and `GET /committees` keep the fields both tools already read: `full_name`, `email`, `position_id`, `committee_id`, `committee_name`. `positions` and `roles` are added. `id` becomes a random ID instead of the student ID.

**Keeping tools up to date:** each tool keeps its own copy and refreshes it at sign-in and every hour, so removing someone takes effect within an hour. If Core is down, tools keep working from their last copy.

## Web app

Uses the design already on `dev`.

- **Everyone:** their own record and their roles.
- **Core admins:** people, yearly import, committees and positions, apps and keys, roles, and the change history.

The yearly import takes a CSV, shows what would change, and saves only after an admin confirms it.

## Stack

The same as lscs-tech-dashboard: TypeScript, Express 5, PostgreSQL, Drizzle, Better Auth and Next.js, in one repo with `apps/api`, `apps/web` and `packages/shared`.

## Build order

1. People, officer years, committees, positions, and the yearly import
2. Apps, keys, and the API for tools
3. Roles and the change history
4. Google sign-in and the admin pages
5. Connect lscs-tech-dashboard, then lscs-docs

Each step comes with tests against a real database, including tests that the wrong person and the wrong app are refused.

## Not in this version

Profile photos, events, finance, publicity, and one shared sign-in for every tool.

## To decide

| Question | Who |
|---|---|
| Are roles per tool kept in Core, as described here? | Tech Lead |
| Which positions and committees exist this year, and which count as "head"? | Division head |
| Where does the official member list come from, and who keeps it current? | Division head |
| Who are the first two Core admins? | Division head |
| Is removing someone within an hour fast enough? | Tech Lead |
