# Access rules and change records in one place

- **Who may do what** in LSCS Core is now decided only in `src/access.rs`. Nobody's access changed.
- `GET /auth/me` also returns `can`, with `manage_directory`, `see_people` and `set_deputies`. The web app uses it to decide what to show, instead of checking position codes itself. The API and web app have to be deployed together.
- **The change history** is written only by `history::record`. A new kind of change still needs a migration, and words in `describeChange.ts`.
- Rules about the positions themselves, such as a deputy having to be an AVP or trainee, stay with the officers and deputies code.
