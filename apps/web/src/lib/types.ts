export interface Session {
	id: string;
	created_at: string;
	turns: number;
}

export interface Turn {
	seq: number;
	input: string;
	route: string;
	output: string;
	created_at: string;
}

export interface Profile {
	place: string;
	timezone: string;
	latitude: number;
	longitude: number;
}

export interface ToolInfo {
	name: string;
	summary: string;
	domain: string;
}

export interface RouteDecision {
	execution?: 'direct' | 'agent';
	source?: string;
	domain?: string;
	tool?: string;
	intent?: string;
	confidence?: number;
	reason?: string;
	args?: Record<string, string>;
	decision?: 'clarify' | 'needs_input';
	missing?: string[];
	candidates?: unknown[];
}

export interface AskResponse {
	session: string;
	status: number;
	route: RouteDecision;
	answer: string;
	profile?: Profile;
}
