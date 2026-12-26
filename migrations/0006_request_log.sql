-- What connected tools asked for, and what was refused or failed. Kept for 30 days.
-- Names, emails and keys never go in here.
--
-- Requests that are the same within a minute share a row, so nobody can fill the database with them.
create table request_log (
    id bigint generated always as identity primary key,
    minute timestamptz not null default date_trunc('minute', now()),
    -- The tool's name, or what was being tried.
    source text not null,
    -- Such as GET /members. Never the full address, which could have a name in it.
    request text not null,
    status smallint not null,
    -- Why it was refused.
    reason text,
    times integer not null default 1,
    slowest_ms integer not null,
    constraint request_log_minute
        unique nulls not distinct (minute, source, request, status, reason)
);
