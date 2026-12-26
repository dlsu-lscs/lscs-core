import type { DirectoryOfficer } from '@/lib/api';

export const placeOf = (officer: DirectoryOfficer) =>
  officer.committee_name ?? officer.division_name ?? 'All of LSCS';
