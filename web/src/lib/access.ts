import type { Member } from './api';

// These only decide what to show. The API checks access again on every request.

export const canSeeApiKeys = (me: Member) => me.committee_id === 'RND';

export const canCreateApiKeys = (me: Member) =>
  canSeeApiKeys(me) && ['AVP', 'VP', 'EVP', 'PRES'].includes(me.position_id ?? '');
