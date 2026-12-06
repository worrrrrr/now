<script lang="ts">
	import { onMount } from 'svelte';
	import Chat from '../lib/components/Chat.svelte';
	import Inspector from '../lib/components/Inspector.svelte';
	import Sidebar from '../lib/components/Sidebar.svelte';
	import { api } from '../lib/api';
	import type { Profile, RouteDecision, Session, ToolInfo, Turn } from '../lib/types';

	let sessions = $state<Session[]>([]);
	let tools = $state<ToolInfo[]>([]);
	let turns = $state<Turn[]>([]);
	let active = $state('default');
	let profile = $state<Profile | null>(null);
	let lastRoute = $state<RouteDecision | null>(null);
	let busy = $state(false);
	let placeBusy = $state(false);
	let error = $state<string | null>(null);
	let sidebarOpen = $state(true);
	let inspectorOpen = $state(true);
	let inspectorTab = $state<'route' | 'place' | 'tools'>('route');
	let view = $state<'chat' | 'trajectory'>('chat');

	onMount(() => {
		sidebarOpen = window.innerWidth >= 900;
		inspectorOpen = window.innerWidth >= 1280;
		void bootstrap();
	});

	function routeOf(turn: Turn | undefined): RouteDecision | null {
		if (!turn) return null;
		try {
			return JSON.parse(turn.route) as RouteDecision;
		} catch {
			return null;
		}
	}

	async function loadSessions() {
		sessions = await api.sessions();
	}

	async function loadTurns(session: string) {
		const result = await api.turns(session);
		turns = result.turns;
		lastRoute = routeOf(turns.at(-1));
	}

	async function loadSession(id: string) {
		active = id;
		try {
			const [history, place] = await Promise.all([api.turns(id), api.profile(id)]);
			turns = history.turns;
			profile = place.profile;
			lastRoute = routeOf(turns.at(-1));
			error = null;
		} catch (caught) {
			error = caught instanceof Error ? caught.message : String(caught);
		}
	}

	async function bootstrap() {
		try {
			const [sessionList, toolList] = await Promise.all([api.sessions(), api.tools()]);
			sessions = sessionList;
			tools = toolList;
			const initial = sessionList.at(-1)?.id ?? 'default';
			await loadSession(initial);
		} catch (caught) {
			error = caught instanceof Error ? caught.message : String(caught);
		}
	}

	async function send(text: string) {
		if (busy) return;
		busy = true;
		error = null;
		try {
			const result = await api.ask(text, active);
			active = result.session;
			if (result.profile) profile = result.profile;
			lastRoute = result.route;
			await Promise.all([loadTurns(active), loadSessions()]);
		} catch (caught) {
			error = caught instanceof Error ? caught.message : String(caught);
		} finally {
			busy = false;
		}
	}

	async function createSession() {
		try {
			const created = await api.createSession();
			await loadSessions();
			active = created.id;
			turns = [];
			profile = null;
			lastRoute = null;
			inspectorTab = 'route';
			error = null;
		} catch (caught) {
			error = caught instanceof Error ? caught.message : String(caught);
		}
	}

	async function selectSession(id: string) {
		await loadSession(id);
	}

	async function resolvePlace(query: string) {
		placeBusy = true;
		try {
			profile = await api.setPlace(active, query);
			error = null;
		} finally {
			placeBusy = false;
		}
	}

	function showTools() {
		inspectorOpen = true;
		inspectorTab = 'tools';
	}

	function showPlaces() {
		inspectorOpen = true;
		inspectorTab = 'place';
	}
</script>

<svelte:head>
	<title>now · personal OS</title>
	<meta
		name="description"
		content="Deterministic personal OS with exact math and four astrology chart engines."
	/>
</svelte:head>

<div class="relative flex h-dvh w-screen overflow-hidden bg-canvas">
	{#if sidebarOpen}
		<div class="absolute inset-y-0 left-0 z-30 flex shadow-[24px_0_60px_-40px_rgba(0,0,0,.95)] md:static md:z-auto md:shadow-none">
			<Sidebar
				{sessions}
				{active}
				{profile}
				onSelect={selectSession}
				onNew={createSession}
				onClose={() => (sidebarOpen = false)}
				onTools={showTools}
				onPlaces={showPlaces}
			/>
		</div>
	{/if}

	<Chat
		{turns}
		session={active}
		{busy}
		{error}
		{profile}
		{view}
		{sidebarOpen}
		{inspectorOpen}
		onView={(next: 'chat' | 'trajectory') => (view = next)}
		onToggleSidebar={() => (sidebarOpen = !sidebarOpen)}
		onToggleInspector={() => (inspectorOpen = !inspectorOpen)}
		onPlaces={showPlaces}
		onSend={send}
	/>

	{#if inspectorOpen}
		<div class="absolute inset-y-0 right-0 z-30 flex w-[356px] max-w-[92vw] shadow-[-24px_0_60px_-40px_rgba(0,0,0,.95)] xl:static xl:z-auto xl:shadow-none">
			<Inspector
				route={lastRoute}
				{profile}
				{tools}
				tab={inspectorTab}
				onTab={(next: 'route' | 'place' | 'tools') => (inspectorTab = next)}
				onPlace={resolvePlace}
				onClose={() => (inspectorOpen = false)}
				{placeBusy}
			/>
		</div>
	{/if}
</div>
