-- Lets directory admins correct someone's email. The detail has the old and new one.
alter table audit_log
    drop constraint audit_log_action_check,
    add constraint audit_log_action_check check (
        case
            when action in ('deputy_added', 'deputy_removed')
                then person_id is not null and committee_code is not null
            when action in ('officers_imported', 'members_imported')
                then officer_year_id is not null
            when action in ('officer_added', 'officer_removed', 'email_corrected')
                then person_id is not null and detail is not null
            when action in ('role_given', 'role_taken')
                then app_name is not null and detail is not null and person_id is not null
            when action in ('app_added', 'app_changed', 'app_removed', 'key_added', 'key_revoked',
                            'role_added', 'role_removed', 'rule_added', 'rule_removed')
                then app_name is not null and detail is not null
            else false
        end
    );
