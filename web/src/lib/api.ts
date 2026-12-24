export const API_BASE = process.env.NEXT_PUBLIC_API_URL || 'http://localhost:8080';

export interface Member {
  id: number;
  email: string;
  full_name: string;
  nickname: string | null;
  image_url: string | null;
  committee_id: string | null;
  committee_name: string | null;
  division_id: string | null;
  division_name: string | null;
  position_id: string | null;
  position_name: string | null;
  house_name: string | null;
  contact_number: string | null;
  college: string | null;
  program: string | null;
  interests: string | null;
  discord: string | null;
  fb_link: string | null;
  telegram: string | null;
}

export interface ApiKey {
  api_key_id: number;
  member_email: string;
  project?: string;
  allowed_origin?: string;
  is_dev: boolean;
  is_admin: boolean;
  created_at: string;
  expires_at?: string;
}

export interface NewApiKey {
  email: string;
  api_key: string;
  expires_at?: string;
}

interface Problem {
  error: string;
  details?: { field: string; message: string }[];
}

export class ApiError extends Error {
  readonly status: number;
  readonly details: string[];
  constructor(status: number, problem: Problem) {
    super(problem.error);
    this.status = status;
    this.details = problem.details?.map((d) => d.message) ?? [];
  }
}

const isProblem = (body: unknown): body is Problem =>
  typeof body === 'object' && body !== null && 'error' in body && typeof body.error === 'string';

export async function request<T>(method: string, path: string, body?: unknown): Promise<T> {
  const response = await fetch(`${API_BASE}${path}`, {
    method,
    credentials: 'include',
    ...(body !== undefined && {
      headers: { 'content-type': 'application/json' },
      body: JSON.stringify(body),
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
