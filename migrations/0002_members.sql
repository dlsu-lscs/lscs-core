-- LSCS members. Membership is renewed every officer year, so it lasts for one.
-- Officers don't need a row here: holding a position also makes someone a member.

create table memberships (
    person_id uuid not null references people,
    officer_year_id uuid not null references officer_years,
    created_at timestamptz not null default now(),
    primary key (person_id, officer_year_id)
);

create index memberships_year on memberships (officer_year_id);
