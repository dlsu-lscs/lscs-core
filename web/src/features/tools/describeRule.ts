import type { Catalog, Rule } from '@/lib/api';

/** Who a rule covers, such as "Vice President, Finance". */
export function describeRule({ position, division, committee }: Rule, catalog: Catalog) {
  const nameIn = (list: { code: string; name: string }[], code: string) =>
    list.find((entry) => entry.code === code)?.name ?? code;
  const held = catalog.positions.find(({ code }) => code === position);
  const who = position ? (held?.name ?? position) : 'Every officer';
  if (committee) return `${who}, ${nameIn(catalog.committees, committee)}`;
  if (division) return `${who}, ${nameIn(catalog.divisions, division)} division`;
  // The President leads all of LSCS, so there's no place to add.
  return !position || held?.belongs_to === 'society' ? who : `${who}, everywhere`;
}
