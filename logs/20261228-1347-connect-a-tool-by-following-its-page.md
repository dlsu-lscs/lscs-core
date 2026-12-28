# Connect a tool by following its page

- **A new tool's page has the steps:** make a key, add it to the tool's settings, and ask Core. The settings can be copied with the real address and key, and the code comes with an example answer and what to do with it.
- It says "Connected" by itself after the tool's first request. Until then, it lists what to check. Later visits show the keys first, with the steps folded under "How to connect".
- **Copy these steps** gives them to a developer or a coding assistant, without the key.
- The Connected tools list says "Finish connecting" on tools that have never asked Core anything.
- The steps are in `web/src/features/tools/instructions.ts`, for both the page and the copied text. If `/member` or `/members` changes, update them there.
