'use client';

import { useState } from 'react';
import { PageTitle } from '@/components/Section';
import { Tabs } from '@/components/Tabs';
import { Changes } from './Changes';
import { Requests } from './Requests';

export function Activity() {
  const [list, setList] = useState<'changes' | 'requests'>('changes');
  return (
    <>
      <div className="grid gap-1">
        <PageTitle>Activity</PageTitle>
        <p className="max-w-prose text-muted-foreground">
          {list === 'changes'
            ? 'Who changed what in LSCS Core.'
            : 'What tools asked Core in the last 30 days, and anything that was refused or failed. It never has names or emails.'}
        </p>
      </div>
      <Tabs
        label="List"
        value={list}
        onChange={setList}
        tabs={[
          ['changes', 'Changes'],
          ['requests', 'Requests'],
        ]}
      />
      {list === 'changes' ? <Changes /> : <Requests />}
    </>
  );
}
