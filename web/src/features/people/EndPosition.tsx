import { Confirm } from '@/components/Confirm';
import type { DirectoryOfficer } from '@/lib/api';
import { placeOf } from './place';

export function EndPosition({ officer }: { officer: DirectoryOfficer }) {
  return (
    <Confirm
      button="End"
      about={`${officer.full_name}’s position`}
      title={`End ${officer.full_name}’s position today?`}
      confirm="End position"
      path={`/positions/${officer.appointment_id}`}
      preview
    >
      {officer.position_name}, {placeOf(officer)}. Remove them from the officer CSV too, or the next
      import will bring them back.
    </Confirm>
  );
}
