import type { AskResponse, Profile, Session, ToolInfo, Turn } from './types';

async function request<T>(path: string, init?: RequestInit): Promise<T> {
	const response = await fetch(path, {
		...init,
		headers: {
			'content-type': 'application/json',
			...(init?.headers ?? {})
		}
	});
	if (!response.ok) {
		let message = response.statusText;
		try {
			const body = (await response.json()) as { error?: string };
			message = body.error ?? message;
		} catch {
			// keep the status text
		}
		throw new Error(message || `request failed with ${response.status}`);
	}
	return (await response.json()) as T;
}

export const api = {
	health: () => request<{ ok: boolean; engine: string }>('/api/health'),

	sessions: () => request<Session[]>('/api/sessions'),

	turns: (session: string, limit = 100) =>
		request<{ session: string; turns: Turn[] }>(
			`/api/sessions/${encodeURIComponent(session)}/turns?limit=${limit}`
		),

	createSession: () => request<{ id: string }>('/api/sessions', { method: 'POST' }),

	profile: (session: string) =>
		request<{ session: string; profile: Profile | null }>(
			`/api/profile?session=${encodeURIComponent(session)}`
		),

	setPlace: (session: string, query: string) =>
		request<Profile>('/api/place', {
			method: 'POST',
			body: JSON.stringify({ session, query })
		}),

	ask: (input: string, session: string, place?: string) =>
		request<AskResponse>('/api/ask', {
			method: 'POST',
			body: JSON.stringify({ input, session, place })
		}),

	tools: () => request<ToolInfo[]>('/api/tools')
};
