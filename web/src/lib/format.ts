const date = new Intl.DateTimeFormat('en-US', {
  year: 'numeric',
  month: 'short',
  day: 'numeric',
  timeZone: 'Asia/Manila',
});

const dateTime = new Intl.DateTimeFormat('en-US', {
  dateStyle: 'medium',
  timeStyle: 'short',
  timeZone: 'Asia/Manila',
});

export const formatDate = (at: string) => date.format(new Date(at));
const time = new Intl.DateTimeFormat('en-US', { timeStyle: 'short', timeZone: 'Asia/Manila' });
const day = new Intl.DateTimeFormat('en-US', { dateStyle: 'full', timeZone: 'Asia/Manila' });

export const formatTime = (at: string) => time.format(new Date(at));

/** Today, Yesterday, or the full date. */
export function formatDay(at: string) {
  const now = Date.now();
  const name = day.format(new Date(at));
  if (name === day.format(now)) return 'Today';
  return name === day.format(now - 86_400_000) ? 'Yesterday' : name;
}
export const formatDateTime = (at: string) => dateTime.format(new Date(at));

/** The first letters of someone's first and last names. */
export const initials = (name: string) =>
  name
    .split(' ')
    .flatMap((part) => part[0] ?? [])
    .filter((_, i, all) => i === 0 || i === all.length - 1)
    .join('')
    .toUpperCase();
