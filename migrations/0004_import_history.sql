-- Imports are recorded too. They're about a whole officer year, not one person.
alter table audit_log
    alter column person_id drop not null,
    alter column committee_code drop not null,
    add column officer_year_id uuid references officer_years,
    drop constraint audit_log_action_check,
    add constraint audit_log_action_check check (
        case
            when action in ('deputy_added', 'deputy_removed')
                then person_id is not null and committee_code is not null
            when action in ('officers_imported', 'members_imported')
                then officer_year_id is not null
            else false
        end
    );
