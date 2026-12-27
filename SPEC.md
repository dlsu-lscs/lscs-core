# LSCS Core v3

LSCS Core is the one place that knows who is in LSCS, what position they hold this year, and what role that gives them in each LSCS tool.

**Status:** in progress. Steps 1 to 4 of the build order are done, except for a page to change committees and positions.

The Go version stays live on `main` until the apps that use it have moved. It's also saved under the tag `go-final`.

## Why

lscs-tech-dashboard and lscs-docs both copy members from Core, then each decides who is a head or an admin in its own way. Every new tool would repeat that, and every yearly turnover would have to be done once per tool.

## How LSCS is organized

From the 41st constitution (AY 2026-2027), Manila only. The Go version follows the previous constitution, so its committees and positions don't carry over. In LSCS, "Core" also means the President and EVPs, so this spec calls that group the **Core group**, and the people who manage this app **directory admins**.

| Division | Led by | Committees |
|---|---|---|
| Internals | EVP | Academics, Human Resource Development, Training and Development |
| Externals | EVP | Corporate Relations, Productions, Publicity and Creatives, Socio-Civic, University Relations |
| Operations | EVP | Documentations and Logistics, Finance |
| Technology | EVP | Design and Interface, Systems and Infrastructure |

**Positions:** President, EVP, VP, Deputy VP (DVP), Associate VP (AVP), Committee Trainee (CT), Junior Officer (JO), member and honorary member.

**What this means for the design**

- **The President and EVPs have no committee.** The President leads everyone, and an EVP leads a division. Junior Officers may have no committee either.
- **Positions can change during the year.** A VP can pick a different DVP each term, and officers resign or are covered by an officer-in-charge. So each appointment has its own start and end dates.
- **A DVP usually holds two positions,** because they're chosen from the committee's AVPs or trainees.
- **A DVP isn't a head by default.** The constitution gives them no authority over members unless the VP allows it for a specific task.
- **Committees are data, not code,** because the Executive Board can create more.
- **Technology AVPs have an area.** Design and Interface has UI/UX and Product Design, and Frontend Engineering. Systems and Infrastructure has Backend Engineering, and QA/DevSecOps. Other committees leave the area empty.
- **Project roles stay in the tech dashboard.** Product Manager, Tech Lead, and the engineers and designers on a project are chosen per project, and one person can have different roles on different projects.
- **Senior DevSecOps works across projects,** so it's a role given to a person.
- **Officer grades never go in LSCS Core.** They're private to each officer.

## How roles work

Core decides **which role** someone has. Each tool decides **what that role can do**.

| Core owns | Each tool owns |
|---|---|
| People and whether they're active | Its own data |
| Officer years, committees and positions | What each role may do |
| Roles per tool, such as `admin` in the tech dashboard | Rules about single records, such as "leads this project" |

Core never answers questions like "can Ana edit deliverable 12?". It would need every tool's data, and every click in every tool would depend on it.

**A role comes from one of two places:**

1. **A position.** For example, "VP of any Technology committee is `head` in the tech dashboard", or "EVP of Technology is `division_head`". A rule names a position and can be limited to a division or committee. This covers most people and updates itself at turnover.
2. **A person.** For exceptions, such as an extra admin.

**Rules**

- Positions, and roles given to a person, end with the officer year at the latest. Both end earlier if the person leaves.
- Rules about positions stay until someone removes them, so they cover each new year's officers too.
- Giving a role to a person needs a reason, and can have an earlier end date.
- Someone can hold more than one position in a year.
- Only directory admins can change positions and roles, and nobody can change their own. Deputy VPs are the exception: see below.
- A rule can cover the admin who makes it, because it's about a position and not a person. It's recorded like every other change.
- Every change records who made it and when.
- Directory admins can correct anyone's email but their own. The person's `id` stays the same, and they're signed out everywhere.
- An app only sees its own roles.

### Directory admins

Everyone currently in one of these positions is a directory admin:

- President
- EVPs for Internals, Externals, Operations, and Technology
- VPs for Design and Interface, and Systems and Infrastructure
- DVPs for Design and Interface, and Systems and Infrastructure

### Deputy VPs

The President, EVPs and VPs set these in the web app, so they aren't in the officer list.

- The President sets them for any committee, an EVP for their division's committees, and a VP for their own.
- A deputy is a current AVP or trainee of the committee, and each committee has two at most.
- Being a deputy ends when their AVP or trainee position does.

### Turnover

The access comes with the position, so when a DVP is replaced, the old one loses it and the new one gets it. Nobody is an admin at first, so the first one is added from the server. They import everyone else in the app. An import for the current year can't change the importer's own position.

## Data

| Table | Holds |
|---|---|
| `people` | Name and DLSU email |
| `memberships` | Person + officer year. Holding a position also makes someone a member |
| `officer_years` | Name, start and end dates |
| `divisions`, `committees`, `areas`, `positions` | Codes and names. Each committee belongs to a division, and each area to a committee |
| `appointments` | Person + position + officer year, with start and end dates, and a division, committee or area if the position has one |
| `apps`, `app_keys` | Each connected tool and its keys, stored as hashes |
| `app_roles` | The roles each tool has |
| `role_rules` | A role that comes with a position, anywhere or in one division or committee |
| `role_grants` | A role given to one person, with a reason and dates |
| `audit_log` | Who changed what, and when. Deputy VPs, single officers, corrected emails, imports made in the app, and everything about apps and roles |
| `request_log` | What tools asked for, and what was refused or failed. Kept for 30 days, without names, emails or keys |
| `sessions` | Signed-in browsers, stored as hashes. They last 7 days |

Student IDs and contact numbers aren't stored. An ID number shouldn't identify people across tools. Add a field only when a tool needs it.

## API for tools

Each tool sends its own key from its backend. Keys are random, checked in the database on every request, and can be revoked at any time.

| Request | Returns |
|---|---|
| `GET /members`, filtered by `division`, `committee` or `position` | Current officers and anyone else with a role in the calling tool, with their positions and those roles |
| `POST /member` with an email | The same for one person, or "not found" if they aren't a member this year. Regular members have the position `MEM`, and are found only if the tool is allowed to check them or gave them a role. The email is in the body to keep it out of access logs |
| `GET /committees` | Committees and their codes |

`GET /members` and `GET /committees` keep the fields both tools already read: `full_name`, `email`, `position_id`, `committee_id`, `committee_name`. `positions` and `roles` are added. `id` becomes a random ID instead of the student ID. For someone with several positions, `position_id` and `committee_id` hold the highest one.

**Both tools need a small change.** Their example settings read only the `RND` committee and count only VPs as heads. The constitution has no `RND` committee, and the EVP for Technology is returned under `CORE`, so they'd be left out. The tools should ask for the Technology division and use the roles Core returns.

**Keeping tools up to date:** each tool keeps its own copy and refreshes it at sign-in and every hour, so removing someone takes effect within an hour. If Core is down, tools keep working from their last copy.

## Web app

Uses the design already on `dev`.

- **Everyone:** their own record and their roles.
- **President, EVPs and VPs:** the officer and member lists, to look at, and the Deputy VPs they can set.
- **Directory admins:** changing one officer, yearly import, committees and positions, apps and keys, roles, the change history, and the logs.

The officer list comes from the EVP for Internals. Officers and members are imported each year from the two tabs of the CSO organization database, exported as CSV. Each import shows what would change and saves only after an admin confirms it. During the year, admins can also change one officer at a time. Changes to rules and officers can be previewed, to see who would gain or lose a role. The columns are in the [README](README.md).

## Existing apps

These call the Go version today:

| App | What it uses |
|---|---|
| lscs-cms | `POST /member`, and sets a role from `committee_id` |
| dlsu-lscs-website | `GET /members` filtered by `position` and `committee`, with photos, Discord and Telegram |
| lscs-links | `POST /member` at sign-in |
| scoreboard-node-api | `POST /member`, and stores the student ID from `id`. Not known whether it's still in use |

- **The new version gets its own address and database.** Each app moves by changing its address and key, and the Go version is shut down once nothing calls it.
- **Requests and field names stay the same,** including the `position` filter.
- **Existing codes are kept.** `PUBS` is Publicity and Creatives. The new Technology committees are `DI` and `SI`, which lscs-cms already accepts.
- **The President and EVPs are returned with the committee `CORE`,** because the website and lscs-cms expect it.
- **Photos, Discord and Telegram aren't in LSCS Core.** They're website content, so they belong in lscs-cms. The website matches them to officers by email, and needs this before it moves.

## Stack

- **API:** Rust, with Axum, SQLx and PostgreSQL. A different language from the other tools is a deliberate choice by the Tech Lead.
- **Web app:** Next.js, in `web/`. It talks to the new API. The profile photo and API key pages worked only with the Go version, so they were removed.

## Build order

1. People, officer years, divisions, committees, positions, and the yearly officer and member imports *(done, in the app or from the command line)*
2. Apps, keys, and the API for tools *(done)*
3. Roles and the change history *(done)*
4. Google sign-in, setting Deputy VPs, and the admin pages *(done, except for changing committees and positions)*
5. Connect other tools, once the API is settled

Each step comes with tests against a real database, including tests that the wrong person and the wrong app are refused.

## Not in this version

The Laguna campus, events, finance, publicity, and one shared sign-in for every tool.

## Decided

- LSCS Core is the source of truth for who has which role in each tool. Each tool decides what its roles can do.
- LSCS Core holds officers and members. Apps can check whether someone is a member without getting the whole member list.
- The officer list comes from the EVP for Internals.
- Directory admins are the positions listed above.
- An officer year runs from September 1 to August 31.
- Setting a Deputy VP takes effect right away, with no approval step for the Core group.
- LSCS Core stores no photos or files, so it needs no object storage.

## To decide

| Question | Who | Suggested answer |
|---|---|---|
| Are Committee Trainees and Junior Officers included as officers? | EVP for Internals | Yes, if they work on projects, because they need to sign in to the tools |
| Do incoming officers get access before their year starts? | Core group | Not automatically. Give a role to the person if the turnover needs it |
| Are last year's members still members until the new list is imported? | EVP for Internals | Not decided. For now, membership ends with the officer year, so there's a gap until recruitment |
| Is removing someone within an hour fast enough? | EVP for Technology | Yes |
