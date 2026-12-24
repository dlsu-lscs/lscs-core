-- Signed-in browsers. Only a hash of the cookie is kept, so a leaked table can't be used to sign in.
create table sessions (
    token_hash bytea primary key,
    person_id uuid not null references people on delete cascade,
    expires_at timestamptz not null
);

-- Who changed what, and when. Rows are only ever added.
create table audit_log (
    id bigint generated always as identity primary key,
    at timestamptz not null default now(),
    actor_id uuid not null references people,
    action text not null check (action in ('deputy_added', 'deputy_removed')),
    person_id uuid not null references people,
    committee_code text not null references committees
);
