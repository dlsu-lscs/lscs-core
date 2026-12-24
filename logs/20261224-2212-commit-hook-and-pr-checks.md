# Commit hook, pull request checks and OpenAPI

- Added a commit hook that checks formatting and refuses member lists, PDFs and `.env` files.
- Pull requests now also check the web app's formatting and build. Rust builds are reused between runs.
- Fixed the Rust version, so lint gives the same result everywhere.
- Added `openapi.json`, made from the code. A test fails if it's out of date.
