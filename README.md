# LSCS Core

LSCS Core knows who the officers of La Salle Computer Society are, what position each one holds, and what role that gives them in each LSCS tool.

**This branch is a rewrite in Rust and isn't deployed.** The live version is the Go code on `main`. Don't merge `dev` into `main` until the new version has its own deployment.

[SPEC.md](SPEC.md) explains the design and what's built so far.

## Set up

You need [Rust](https://rustup.rs) 1.89 or newer and Docker.

```bash
cp .env.example .env
docker compose up -d --wait db
cargo run -- migrate
```

## Import the officer list

```bash
cargo run -- add-year "AY 2026-2027" 2026-08-01 2027-07-31   # once a year, with the real dates
cargo run -- import officers.csv                             # shows what would change
cargo run -- import officers.csv --confirm                   # saves it
```

**The file is the whole list.** Anyone who isn't in it loses their position that day, so always import the full list, not only the changes.

| Column | What to write |
|---|---|
| Full name | |
| Email | Their `@dlsu.edu.ph` address |
| Position | President, EVP, VP, DVP, AVP, CT or JO, or the full name |
| Division | Internals, Externals, Operations or Technology. Blank for the President |
| Committee | Blank for the President and EVPs |
| Area | Technology AVPs only |
| Start date | Like `2026-08-24` |

- Someone with two positions gets two rows.
- In Excel, save the file as "CSV UTF-8" so names with ñ are read correctly.
- Other columns are ignored and never stored.
- This repo is public, so never commit the list. Git ignores CSV and Excel files in the main folder.

## Check your changes

```bash
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

The tests need the local database. Each one creates its own and leaves your data alone.
