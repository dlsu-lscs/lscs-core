-- The tools that use LSCS Core, and who has which role in each one.

create table apps (
    id uuid primary key default gen_random_uuid(),
    name text not null constraint apps_name_unique unique
        constraint apps_name_length check (length(name) between 1 and 60),
    -- Whether it may look up regular members, not only officers.
    can_check_members boolean not null default false,
    created_at timestamptz not null default now()
);

-- Only a hash is kept, so a leaked table can't be used to call the API.
create table app_keys (
    id uuid primary key default gen_random_uuid(),
    app_id uuid not null references apps on delete cascade,
    name text not null constraint app_keys_name_length check (length(name) between 1 and 60),
    key_hash bytea not null unique,
    -- The last characters, to tell keys apart.
    ending text not null,
    created_at timestamptz not null default now(),
    -- Updated at most once an hour.
    last_used_at timestamptz,
    revoked_at timestamptz
);

create index app_keys_app on app_keys (app_id);

create table app_roles (
    app_id uuid not null references apps on delete cascade,
    code text not null constraint app_roles_code_format check (code ~ '^[a-z][a-z0-9_]{0,39}$'),
    description text not null default '',
    constraint app_roles_unique primary key (app_id, code)
);

-- A role that comes with a position. Rules stay until they're removed, so they cover each new
-- year's officers too.
create table role_rules (
    id uuid primary key default gen_random_uuid(),
    app_id uuid not null references apps on delete cascade,
    role_code text not null,
    -- Empty means any position.
    position_code text constraint role_rules_position references positions,
    -- Empty means anywhere.
    division_code text constraint role_rules_division references divisions,
    committee_code text constraint role_rules_committee references committees,
    constraint role_rules_one_place check (division_code is null or committee_code is null),
    constraint role_rules_role foreign key (app_id, role_code) references app_roles,
    constraint role_rules_unique
        unique nulls not distinct (app_id, role_code, position_code, division_code, committee_code)
);

-- A role given to one person, for exceptions. It ends with the officer year at the latest.
create table role_grants (
    id uuid primary key default gen_random_uuid(),
    app_id uuid not null references apps on delete cascade,
    role_code text not null,
    person_id uuid not null references people,
    reason text not null constraint role_grants_reason check (length(reason) between 1 and 300),
    starts_on date not null,
    -- The last day they have it.
    ends_on date not null,
    constraint role_grants_order check (starts_on <= ends_on),
    constraint role_grants_role foreign key (app_id, role_code) references app_roles,
    constraint role_grants_overlap exclude using gist (
        app_id with =,
        role_code with =,
        person_id with =,
        daterange(starts_on, ends_on, '[]') with &&
    )
);

-- Everyone who is a member or officer on a day.
create function people_on(day date) returns table (person_id uuid)
language sql stable as $$
    select a.person_id from appointments a where day between a.starts_on and a.ends_on
    union
    select m.person_id from memberships m join officer_years y on y.id = m.officer_year_id
    where day between y.starts_on and y.ends_on
$$;

-- Every role that someone has on a day, and the appointment or grant it comes from.
create function roles_on(day date)
returns table (app_id uuid, role_code text, person_id uuid, appointment_id uuid, grant_id uuid)
language sql stable as $$
    select r.app_id, r.role_code, a.person_id, a.id, null::uuid
    from role_rules r
    join appointments a on (r.position_code is null or r.position_code = a.position_code)
        and (r.division_code is null or r.division_code = a.division_code)
        and (r.committee_code is null or r.committee_code = a.committee_code)
    where day between a.starts_on and a.ends_on
    union all
    select g.app_id, g.role_code, g.person_id, null::uuid, g.id
    from role_grants g
    where day between g.starts_on and g.ends_on
        and g.person_id in (select p.person_id from people_on(day) p)
$$;

-- App changes keep the app's name instead of a link to it, so they outlast the app.
alter table audit_log
    add column app_name text,
    add column detail text,
    drop constraint audit_log_action_check,
    add constraint audit_log_action_check check (
        case
            when action in ('deputy_added', 'deputy_removed')
                then person_id is not null and committee_code is not null
            when action in ('officers_imported', 'members_imported')
                then officer_year_id is not null
            when action in ('officer_added', 'officer_removed')
                then person_id is not null and detail is not null
            when action in ('role_given', 'role_taken')
                then app_name is not null and detail is not null and person_id is not null
            when action in ('app_added', 'app_changed', 'app_removed', 'key_added', 'key_revoked',
                            'role_added', 'role_removed', 'rule_added', 'rule_removed')
                then app_name is not null and detail is not null
            else false
        end
    );
