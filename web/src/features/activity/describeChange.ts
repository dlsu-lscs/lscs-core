import type { Change } from '@/lib/api';

/** Puts a change into words. */
export function describeChange(change: Change): { what: string; detail: string | null } {
  const { action, person_name: person, app_name: tool, detail } = change;
  const what: Record<string, string> = {
    deputy_added: `Made ${person} a deputy of ${change.committee_name}`,
    deputy_removed: `Ended ${person}’s time as a deputy of ${change.committee_name}`,
    officers_imported: `Imported the officers of ${change.officer_year}`,
    members_imported: `Imported the members of ${change.officer_year}`,
    officer_added: `Gave ${person} a position`,
    officer_removed: `Ended ${person}’s position`,
    role_given: `Gave ${person} a role in ${tool}`,
    role_taken: `Took back ${person}’s role in ${tool}`,
    app_added: `Added ${tool} as a connected tool`,
    app_changed: `Changed ${tool}`,
    app_removed: `Removed ${tool} from the connected tools`,
    key_added: `Made a key for ${tool}`,
    key_revoked: `Revoked a key of ${tool}`,
    role_added: `Added a role to ${tool}`,
    role_removed: `Removed a role from ${tool}`,
    rule_added: `Gave a position a role in ${tool}`,
    rule_removed: `Took a role in ${tool} away from a position`,
  };
  return { what: what[action] ?? action, detail };
}
