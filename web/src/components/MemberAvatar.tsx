import { cn } from 'cn';
import { Avatar, AvatarFallback, AvatarImage } from '@/components/ui/avatar';
import type { Member } from '@/lib/api';
import { initials } from '@/lib/format';

/** Someone's photo, or their initials if they don't have one or it can't load. */
export function MemberAvatar({ member, className }: { member: Member; className?: string }) {
  return (
    <Avatar className={cn('rounded-lg', className)}>
      {member.image_url && (
        <AvatarImage src={member.image_url} alt="" className="rounded-lg object-cover" />
      )}
      <AvatarFallback className="rounded-lg bg-primary text-xs font-medium text-primary-foreground">
        {initials(member.full_name)}
      </AvatarFallback>
    </Avatar>
  );
}
