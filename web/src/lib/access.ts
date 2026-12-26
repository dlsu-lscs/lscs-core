import type { Me } from './api';

// These only decide what to show. The API checks access again on every request.

export const canSetDeputies = (me: Me) =>
  me.positions.some(({ position }) => ['PRES', 'EVP', 'VP'].includes(position));

/** The President, EVPs, and the Technology VPs and their deputies. */
export const isDirectoryAdmin = (me: Me) =>
  me.positions.some(
    ({ position, division }) =>
      ['PRES', 'EVP'].includes(position) ||
      (['VP', 'DVP'].includes(position) && division === 'TECH'),
  );

/** The President, EVPs and VPs, and the directory admins. */
export const canSeePeople = (me: Me) => canSetDeputies(me) || isDirectoryAdmin(me);
