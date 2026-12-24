const date = new Intl.DateTimeFormat('en-US', {
  year: 'numeric',
  month: 'short',
  day: 'numeric',
  timeZone: 'Asia/Manila',
});

export const formatDate = (at: string) => date.format(new Date(at));

/** The first letters of someone's first and last names. */
export const initials = (name: string) =>
  name
    .split(' ')
    .flatMap((part) => part[0] ?? [])
    .filter((_, i, all) => i === 0 || i === all.length - 1)
    .join('')
    .toUpperCase();
