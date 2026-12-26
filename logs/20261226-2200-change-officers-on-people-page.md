# Directory admins can change officers on the People page

- They can give someone a position, replace who has it, or end it, starting today. Each change first shows who gains or loses access to a tool.
- One change can end several positions, so a promotion can also end the person's old one. In the API, `ends` replaces `replaces`.
- Nobody can change their own position, and deputies are still set on the Deputies page.
- `GET /catalog` lists the divisions, committees, areas and positions to choose from.
