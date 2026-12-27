# Correcting emails, and optional roles

- **Correct an email:** directory admins can fix anyone's but their own, with the pencil beside it on the People page or `PUT /people/{person}/email`. The person keeps their `id`, positions and roles, and is signed out everywhere, because the old email could be someone else's. The history keeps the old and new email.
- The list needs the same correction. If it still has the old email, the next import adds it as a new person.
- **Connected tools:** a tool only needs a key. Roles are optional, in a section that stays closed until the tool has one.
