import type { Change } from '@/lib/api';

/** Puts a change into words that follow the name of whoever made it. */
export function describeChange(change: Change): string {
  const { action, person_name: person, app_name: tool } = change;
  const what: Record<string, string> = {
    deputy_added: `made ${person} a deputy of ${change.committee_name}`,
    deputy_removed: `ended ${person}’s time as a deputy of ${change.committee_name}`,
    officers_imported: `imported the officers of ${change.officer_year}`,
    members_imported: `imported the members of ${change.officer_year}`,
    officer_added: `gave ${person} a position`,
    email_corrected: `corrected ${person}’s email`,
    officer_removed: `ended ${person}’s position`,
    role_given: `gave ${person} a role in ${tool}`,
    role_taken: `took back ${person}’s role in ${tool}`,
    app_added: `added ${tool} as a connected tool`,
    app_changed: `changed ${tool}`,
    app_removed: `removed ${tool} from the connected tools`,
    key_added: `made a key for ${tool}`,
    key_revoked: `revoked a key of ${tool}`,
    role_added: `added a role to ${tool}`,
    role_removed: `removed a role from ${tool}`,
    rule_added: `gave a position a role in ${tool}`,
    rule_removed: `took a role in ${tool} away from a position`,
  };
  return what[action] ?? action;
}
