import type { Me } from './api';

// These only decide what to show. The API checks access again on every request.

export const canSetDeputies = (me: Me) =>
  me.positions.some(({ position }) => ['PRES', 'EVP', 'VP'].includes(position));
