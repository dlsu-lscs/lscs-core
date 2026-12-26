import type { Metadata, Viewport } from 'next';
import { Inter } from 'next/font/google';
import { connection } from 'next/server';
import type { ReactNode } from 'react';
import { apiUrl } from '@/lib/api';
import { Providers } from './providers';
import './globals.css';

// The same font as the other LSCS internal tools.
const inter = Inter({ subsets: ['latin'], variable: '--font-inter' });

export const metadata: Metadata = {
  title: { default: 'LSCS Core', template: '%s · LSCS Core' },
  description: 'La Salle Computer Society Member Management System',
  robots: { index: false, follow: false },
};
export const viewport: Viewport = { width: 'device-width', initialScale: 1 };

export default async function RootLayout({ children }: { children: ReactNode }) {
  // Makes the page when it's asked for, so it uses the current settings and not the build's.
  await connection();
  return (
    // The theme is applied before React starts, so the class differs from the server's.
    <html lang="en" className={inter.variable} data-api-url={apiUrl()} suppressHydrationWarning>
      <body className="min-h-dvh font-sans antialiased">
        <Providers>{children}</Providers>
      </body>
    </html>
  );
}
