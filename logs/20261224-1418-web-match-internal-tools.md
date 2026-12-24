# Match the web app to the other internal tools

**Date**: 2026-12-24

## Summary

The web app now uses the same theme, font, sidebar, sign-in page and components as
lscs-tech-dashboard and lscs-docs. Page addresses and API calls are unchanged.

## Changes

- Sidebar layout with a light and dark mode, dark by default. Phones now have a menu.
- The login page explains why sign-in failed, using the `error` code the API already sent.
- Profile fields can be edited directly, without pressing Edit first.
- Every page shows a message with a way to retry when the API can't be reached.
- Member details are no longer saved in the browser's `localStorage`, and old copies are removed.
- Pages send `X-Frame-Options`, `X-Content-Type-Options` and `Referrer-Policy` headers.
- Removed: `zustand`, `lucide-react`, `clsx`, `tailwind-merge`, `tailwindcss-animate`, the separate
  `@radix-ui/*` packages and the React Query devtools.
- Added: `radix-ui`, `react-icons`, `cn`, `next-themes`, `tw-animate-css`.
