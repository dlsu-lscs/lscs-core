# Rust rewrite, step 1: officers and the yearly import

- Replaced the Go API on `dev` with a Rust project. The Go version is still live on `main` and saved under the tag `go-final`.
- Added officer years, divisions, committees, areas, positions, people and appointments, in PostgreSQL.
- Added the commands `migrate`, `add-year` and `import`. The import shows its changes first and saves only with `--confirm`.
- Removed the workflows that build, deploy and release the Go API, so this branch can't deploy over it.
- Tests now also run on pull requests to `dev` and `staging`.

There's no web server yet, so no app can connect. That comes with the API for tools in step 2.
