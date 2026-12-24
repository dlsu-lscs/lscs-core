'use client';

import { useQuery } from '@tanstack/react-query';
import { useRouter } from 'next/navigation';
import { useEffect } from 'react';
import { FcGoogle } from 'react-icons/fc';
import { Button } from '@/components/ui/button';
import { API_BASE } from '@/lib/api';
import { meOptions } from '@/lib/queries';

export function SignIn() {
  const router = useRouter();
  const { isSuccess: isSignedIn } = useQuery(meOptions);
  useEffect(() => {
    if (isSignedIn) router.replace('/dashboard');
  }, [isSignedIn, router]);

  return (
    <Button variant="outline" size="lg" className="w-full" asChild>
      <a href={`${API_BASE}/auth/google/login`}>
        <FcGoogle aria-hidden className="size-5" />
        Continue with Google
      </a>
    </Button>
  );
}
