import { redirect } from 'next/navigation';

/** The API sends people here after sign-in. The dashboard sends them to /login if it didn't work. */
export default function HomePage() {
  redirect('/dashboard');
}
