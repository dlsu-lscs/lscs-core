import type { Tool } from '@/lib/api';

export const workingKeys = ({ keys }: Tool) => keys.filter((key) => !key.revoked_at);

const latestUse = (keys: Tool['keys']) =>
  keys
    .flatMap((key) => key.last_used_at ?? [])
    .sort()
    .at(-1);

/** When it last asked Core something with a key that still works. Empty if it isn't connected. */
export const lastAsked = (tool: Tool) => latestUse(workingKeys(tool));

/** Whether it ever asked, even with a key that was revoked since. */
export const hasAsked = ({ keys }: Tool) => latestUse(keys) !== undefined;

/** Whether one of its keys hasn't been used yet. */
export const isWaiting = (tool: Tool) => workingKeys(tool).some((key) => !key.last_used_at);
