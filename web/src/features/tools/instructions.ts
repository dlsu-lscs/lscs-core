import { apiUrl, type Tool } from '@/lib/api';

/**
 * How to connect a tool. The page and "Copy these steps" both use this text.
 * Words between backticks are shown as code.
 */

/** What a tool needs from Core. */
export type Need = 'person' | 'list';

export interface Division {
  code: string;
  name: string;
}

export interface Instructions {
  code: string;
  answer: string;
  notes: string[];
}

export const settings = (key = 'paste-the-key-here') =>
  `CORE_API_URL=${apiUrl()}\nCORE_API_KEY=${key}`;

export const settingsNote =
  'If the tool already has its own names for these settings, keep its names and copy only the values.';

const personCode = `// Run this on the server, so the key never reaches a browser.
export async function findMember(email) {
  const response = await fetch(\`\${process.env.CORE_API_URL}/member\`, {
    method: 'POST',
    headers: {
      Authorization: \`Bearer \${process.env.CORE_API_KEY}\`,
      'Content-Type': 'application/json',
    },
    body: JSON.stringify({ email }),
    signal: AbortSignal.timeout(5000),
  });
  const answer = await response.json();
  if (answer.state === 'absent') return null; // They aren't in LSCS.
  if (!response.ok) throw new Error(\`LSCS Core answered \${response.status}\`);
  return answer;
}`;

const listCode = (
  division?: Division,
) => `// Run this on the server, so the key never reaches a browser.
export async function listOfficers() {
  const response = await fetch(\`\${process.env.CORE_API_URL}/members${division ? `?division=${division.code}` : ''}\`, {
    headers: { Authorization: \`Bearer \${process.env.CORE_API_KEY}\` },
    signal: AbortSignal.timeout(5000),
  });
  if (!response.ok) throw new Error(\`LSCS Core answered \${response.status}\`);
  return response.json();
}`;

const example = {
  id: '3f0c8a52-6d1e-4b7a-9c35-1e2d4f6a8b90',
  email: 'ana_lee@dlsu.edu.ph',
  full_name: 'Ana Lee',
};

const vicePresident = {
  ...example,
  position_id: 'VP',
  position_name: 'Vice President',
  committee_id: 'SI',
  committee_name: 'Systems and Infrastructure',
  division_id: 'TECH',
  division_name: 'Technology',
  roles: [],
};

const executive = ({ code, name }: Division) => ({
  ...example,
  position_id: 'EVP',
  position_name: 'Executive Vice President',
  committee_id: 'CORE',
  committee_name: 'Core',
  division_id: code,
  division_name: name,
  roles: [],
});

const decide =
  'Decide what someone can do from `position_id`, `committee_id` and `division_id`, not from names or emails. Then a new officer year needs no change. The President and EVPs have the committee `CORE`.';
const manyPositions =
  'Someone can hold more than one position. `position_id` is the highest, and `positions`, which the example leaves out, has all of them.';
const saveId =
  'To store people, save `id`. It stays the same if their email or position changes. The dev and live versions of Core have different IDs.';

export function instructionsFor(tool: Tool, need: Need, division?: Division): Instructions {
  if (need === 'list') {
    return {
      code: listCode(division),
      answer: JSON.stringify(
        [executive(division ?? { code: 'TECH', name: 'Technology' })],
        null,
        2,
      ),
      notes: [
        decide,
        manyPositions + (division ? ' The highest one could be in another division.' : ''),
        'Copy the list every hour or so. Anyone who isn’t in it anymore has left, so end their access. If Core doesn’t answer or the list is empty, keep your last copy.',
        saveId,
      ],
    };
  }
  return {
    code: personCode,
    answer: JSON.stringify(vicePresident, null, 2),
    notes: [
      decide,
      manyPositions,
      'Ask when someone signs in, and again every few minutes while they’re signed in.',
      'If they aren’t in LSCS, the code returns `null`. Don’t let them in, or sign them out. If Core doesn’t answer, keep their last answer for a while.',
      tool.can_check_members
        ? 'Regular members have the position `MEM`. Check for it if only officers should get in.'
        : 'Regular members count as not in LSCS here, because this tool may look up only officers. To include them, choose Change at the top of its page in LSCS Core.',
      saveId,
    ],
  };
}

/** The steps for a developer or a coding assistant. It never has the key. */
export const asText = (
  tool: Tool,
  { code, answer, notes }: Instructions,
) => `# Connect ${tool.name} to LSCS Core

LSCS Core knows who is in LSCS and what position they hold.

## 1. Add the settings

Add these to the server's \`.env\`, then restart it. Ask a directory admin for the key. Keep it out of GitHub, chats and the browser.

\`\`\`
${settings()}
\`\`\`

${settingsNote}

## 2. Ask Core

\`\`\`js
${code}
\`\`\`

An example answer, with a made-up person:

\`\`\`json
${answer}
\`\`\`

## 3. Use the answer

${notes.map((note) => `- ${note}`).join('\n')}
`;
