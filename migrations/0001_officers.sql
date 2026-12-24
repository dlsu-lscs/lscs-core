-- Who the officers are, and which position each one holds in which officer year.

create extension if not exists btree_gist;

create table divisions (
    code text primary key,
    name text not null unique
);

create table committees (
    code text primary key,
    name text not null unique,
    division_code text not null references divisions,
    unique (code, division_code)
);

-- Specialties inside a committee. Only the Technology committees have them.
create table areas (
    code text primary key,
    name text not null unique,
    committee_code text not null references committees,
    unique (code, committee_code)
);

create table positions (
    code text primary key,
    name text not null unique,
    -- 1 is the highest.
    rank smallint not null unique,
    -- What the position belongs to. 'any' may have a committee, a division, or neither.
    belongs_to text not null check (belongs_to in ('society', 'division', 'committee', 'any')),
    -- The usual number of people holding it at once in the same place. The import warns above it.
    usual_holders smallint
);

create table officer_years (
    id uuid primary key default gen_random_uuid(),
    name text not null unique,
    starts_on date not null,
    ends_on date not null,
    check (starts_on < ends_on),
    constraint officer_years_overlap exclude using gist (daterange(starts_on, ends_on, '[]') with &&)
);

create table people (
    id uuid primary key default gen_random_uuid(),
    email text not null unique check (email = lower(email)),
    full_name text not null check (full_name <> ''),
    created_at timestamptz not null default now()
);

-- Someone is an active officer while they have an appointment that covers today.
create table appointments (
    id uuid primary key default gen_random_uuid(),
    person_id uuid not null references people,
    officer_year_id uuid not null references officer_years,
    position_code text not null references positions,
    division_code text references divisions,
    committee_code text,
    area_code text,
    starts_on date not null,
    -- The last day they hold it.
    ends_on date not null,
    created_at timestamptz not null default now(),
    check (starts_on <= ends_on),
    check (committee_code is null or division_code is not null),
    check (area_code is null or committee_code is not null),
    foreign key (committee_code, division_code) references committees (code, division_code),
    foreign key (area_code, committee_code) references areas (code, committee_code),
    constraint appointments_overlap exclude using gist (
        person_id with =,
        position_code with =,
        coalesce(division_code, '') with =,
        coalesce(committee_code, '') with =,
        coalesce(area_code, '') with =,
        daterange(starts_on, ends_on, '[]') with &&
    )
);

create index appointments_year on appointments (officer_year_id, ends_on);

-- The 41st constitution, Manila only. Codes that existing apps already know are kept.
insert into divisions (code, name) values
    ('INT', 'Internals'),
    ('EXT', 'Externals'),
    ('OPS', 'Operations'),
    ('TECH', 'Technology');

insert into committees (code, name, division_code) values
    ('ACADS', 'Academics', 'INT'),
    ('HRD', 'Human Resource Development', 'INT'),
    ('TND', 'Training and Development', 'INT'),
    ('CORPREL', 'Corporate Relations', 'EXT'),
    ('PROD', 'Productions', 'EXT'),
    ('PUBS', 'Publicity and Creatives', 'EXT'),
    ('SOCIOCIVIC', 'Socio-Civic', 'EXT'),
    ('UNIVREL', 'University Relations', 'EXT'),
    ('DOCULOGI', 'Documentations and Logistics', 'OPS'),
    ('FIN', 'Finance', 'OPS'),
    ('DI', 'Design and Interface', 'TECH'),
    ('SI', 'Systems and Infrastructure', 'TECH');

insert into areas (code, name, committee_code) values
    ('DESIGN', 'UI/UX and Product Design', 'DI'),
    ('FRONTEND', 'Frontend Engineering', 'DI'),
    ('BACKEND', 'Backend Engineering', 'SI'),
    ('DEVSECOPS', 'QA/DevSecOps', 'SI');

insert into positions (code, name, rank, belongs_to, usual_holders) values
    ('PRES', 'President', 1, 'society', 1),
    ('EVP', 'Executive Vice President', 2, 'division', 1),
    ('VP', 'Vice President', 3, 'committee', 1),
    ('DVP', 'Deputy Vice President', 4, 'committee', 2),
    ('AVP', 'Associate Vice President', 5, 'committee', null),
    ('CT', 'Committee Trainee', 6, 'committee', null),
    ('JO', 'Junior Officer', 7, 'any', null);
