# Fix member profile updates

**Date**: 2026-12-24

## Summary

Members could change their own position and committee through `PUT /auth/members/:id`, and
profile updates erased any field left out of the request.

## Changes

- `PUT /auth/members/:id` returns 403 if the request includes a field the actor may not edit on
  that member. Without the ADMIN role, members can only edit their own contact details and image.
- Without the ADMIN role, nobody can assign a position at or above their own, and only EVP/PRES
  can move members to another committee.
- `PUT /auth/me` and `PUT /auth/members/:id` leave omitted (or `null`) fields unchanged. Send `""`
  to clear a text field.
- `helpers.BindAndValidate` returns an error after sending a 400, so handlers stop. Previously they
  carried on with the rejected input. This applies to every endpoint that uses it.
