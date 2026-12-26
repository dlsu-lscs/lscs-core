/**
 * Where the API is. It comes from the server's settings when the app starts, not when it's built.
 * The root layout puts it on the page, because the browser can't read the server's settings.
 */
export function apiUrl(): string {
  const url =
    typeof document === 'undefined' ? process.env.API_URL : document.documentElement.dataset.apiUrl;
  return (url || 'http://localhost:8080').replace(/\/+$/, '');
}

/** A position someone holds today. */
export interface Held {
  position: string;
  position_name: string;
  division: string | null;
  division_name: string | null;
  committee: string | null;
  committee_name: string | null;
  area_name: string | null;
  starts_on: string;
}

export interface Me {
  id: string;
  email: string;
  full_name: string;
  /** Highest first. Empty for regular members. */
  positions: Held[];
}

export interface Officer {
  person_id: string;
  full_name: string;
  position_name: string;
  starts_on: string;
}

export interface CommitteeDeputies {
  committee: string;
  committee_name: string;
  deputies: Officer[];
  candidates: Officer[];
}

export interface YearChoice {
  first_year: number;
  name: string;
  officers: number;
  members: number;
}

export interface ImportResult {
  saved: boolean;
  /** Mistakes to fix in the file. If there are any, nothing is saved. */
  problems: string[];
  warnings: string[];
  changes: { what: string; detail: string }[];
  new_members: number;
  already_members: number;
}

interface DirectoryYear {
  id: string;
  name: string;
}

export interface DirectoryMember {
  person_id: string;
  full_name: string;
  email: string;
}

/** One position. Someone with two is listed twice. */
export interface DirectoryOfficer extends DirectoryMember {
  appointment_id: string;
  position: string;
  position_name: string;
  division: string | null;
  division_name: string | null;
  committee: string | null;
  committee_name: string | null;
  area: string | null;
  area_name: string | null;
  starts_on: string;
}

export interface Directory {
  year: DirectoryYear;
  /** Newest first. */
  years: DirectoryYear[];
  officers: DirectoryOfficer[];
  members: DirectoryMember[];
  vacancies: string[];
}

interface CatalogEntry {
  code: string;
  name: string;
  /** The division of a committee, or the committee of an area. */
  parent: string | null;
}

export interface Catalog {
  divisions: CatalogEntry[];
  committees: CatalogEntry[];
  areas: CatalogEntry[];
  /** Highest first. */
  positions: { code: string; name: string; belongs_to: string }[];
}

interface HasRole {
  person_id: string;
  full_name: string;
  app: string;
  role: string;
}

/** What a change does to people's roles in the tools. */
export interface Effect {
  saved: boolean;
  gained: HasRole[];
  lost: HasRole[];
  warnings: string[];
}

interface Problem {
  error: string;
}

export class ApiError extends Error {
  readonly status: number;
  constructor(status: number, problem: Problem) {
    super(problem.error);
    this.status = status;
  }
}

const isProblem = (body: unknown): body is Problem =>
  typeof body === 'object' && body !== null && 'error' in body && typeof body.error === 'string';

/** Sends a CSV file as it is, and anything else as JSON. */
export async function request<T>(method: string, path: string, body?: unknown): Promise<T> {
  const isFile = body instanceof File;
  const response = await fetch(`${apiUrl()}${path}`, {
    method,
    credentials: 'include',
    ...(body !== undefined && {
      headers: { 'content-type': isFile ? 'text/csv' : 'application/json' },
      body: isFile ? body : JSON.stringify(body),
    }),
  });
  const parsed: unknown = await response.json().catch(() => null);
  if (response.ok) return parsed as T;
  throw isProblem(parsed)
    ? new ApiError(response.status, parsed)
    : new Error(`${method} ${path} failed: ${response.status}`);
}

export const get = <T>(path: string) => request<T>('GET', path);

/** Shows the API's message when it explains what to fix, or a general one for anything else. */
export const messageFor = (error: unknown) =>
  error instanceof ApiError && error.status < 500
    ? error.message
    : 'Something went wrong on our side. Please try again.';
