import { Confirm } from '@/components/Confirm';
import type { Officer } from '@/lib/api';

export function RemoveDeputy({
  committee,
  committeeName,
  deputy,
}: {
  committee: string;
  committeeName: string;
  deputy: Officer;
}) {
  return (
    <Confirm
      button="Remove"
      about={deputy.full_name}
      title={`Remove ${deputy.full_name} as deputy?`}
      confirm="Remove deputy"
      path={`/deputies/${committee}/${deputy.person_id}`}
    >
      They lose any access that comes with being a deputy of {committeeName}, and keep their other
      position. You can add them again later.
    </Confirm>
  );
}
