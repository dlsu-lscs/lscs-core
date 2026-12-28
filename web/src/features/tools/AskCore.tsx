import { useQuery } from '@tanstack/react-query';
import { useId, useState } from 'react';
import { CopyBlock, CopyButton } from '@/components/CopyBlock';
import { Tabs } from '@/components/Tabs';
import { Label } from '@/components/ui/label';
import { Select } from '@/components/ui/select';
import type { Tool } from '@/lib/api';
import { catalogOptions } from '@/lib/queries';
import { asText, instructionsFor, type Need } from './instructions';

const needs = [
  ['person', 'One person'],
  ['list', 'A list of officers'],
] as const;

/** The code that a tool needs, and what to do with the answer. */
export function AskCore({ tool }: { tool: Tool }) {
  const id = useId();
  const divisions = useQuery(catalogOptions).data?.divisions ?? [];
  const [need, setNeed] = useState<Need>('person');
  const [chosen, setChosen] = useState('');
  const division = divisions.find(({ code }) => code === chosen);
  const instructions = instructionsFor(tool, need, division);
  return (
    <div className="grid gap-4">
      <Tabs label="What the tool needs" tabs={needs} value={need} onChange={setNeed} />
      {need === 'person' ? (
        <p className="text-muted-foreground">
          For sign-in. It finds out if someone is in LSCS, and their position.
        </p>
      ) : (
        <>
          <p className="text-muted-foreground">
            For tools that show or assign people, even before they sign in.
          </p>
          <div className="grid max-w-sm gap-1.5">
            <Label htmlFor={id}>Whose officers</Label>
            <Select id={id} value={chosen} onChange={(event) => setChosen(event.target.value)}>
              <option value="">Every division</option>
              {divisions.map(({ code, name }) => (
                <option key={code} value={code}>
                  {name} division
                </option>
              ))}
            </Select>
            {division && (
              <p className="text-sm text-muted-foreground">
                This includes its EVP, but not the President.
              </p>
            )}
          </div>
        </>
      )}
      <CopyBlock label="Code in JavaScript" text={instructions.code} button="Copy code" />
      <div className="grid gap-2">
        <h4 className="font-medium">An example answer</h4>
        <pre
          role="region"
          aria-label="An example answer"
          tabIndex={0}
          className="overflow-x-auto rounded-md border p-3 text-sm outline-none focus-visible:border-ring focus-visible:ring-[3px] focus-visible:ring-ring/50"
        >
          <code>{instructions.answer}</code>
        </pre>
      </div>
      <div className="grid gap-2">
        <h4 className="font-medium">What to do with it</h4>
        <ul className="grid list-disc gap-2 pl-5">
          {instructions.notes.map((note) => (
            <li key={note}>
              <WithCode>{note}</WithCode>
            </li>
          ))}
        </ul>
      </div>
      <div className="grid gap-2 rounded-lg border bg-card p-4">
        <p>
          Is someone else writing the code? Send them these steps, or give them to a coding
          assistant. The key isn’t included.
        </p>
        <CopyButton text={asText(tool, instructions)}>Copy these steps</CopyButton>
      </div>
    </div>
  );
}

/** Shows the words between backticks as code. */
function WithCode({ children }: { children: string }) {
  return children.split('`').map((part, i) =>
    i % 2 === 1 ? (
      <code key={i} className="text-sm">
        {part}
      </code>
    ) : (
      part
    ),
  );
}
