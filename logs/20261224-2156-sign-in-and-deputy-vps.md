# Sign-in and Deputy VPs

- Added a web server, run with `cargo run -- serve`.
- Added Google sign-in for this year's officers and members. Access is checked again on every request, so losing a position takes effect right away.
- The President, EVPs and VPs can now set Deputy VPs on the Deputies page. Every change records who made it.
- The officer import refuses Deputy VPs, and keeps the ones set in the web app.
- Connected the web app to the new API. Removed the profile photo and API key pages, which worked only with the Go version.

Sign-in is tested with a stand-in for Google. It hasn't been tried with a real Google client yet.
