<script lang="ts">
	import {
		Check,
		CircleDot,
		MapPin,
		PanelRightClose,
		Route as RouteIcon,
		Search,
		Waypoints,
		Wrench
	} from '@lucide/svelte';
	import CopyButton from './CopyButton.svelte';
	import { domainIcon, toolIcon } from '../tool-meta';
	import type { Profile, RouteDecision, ToolInfo } from '../types';

	let {
		route,
		profile,
		tools = [],
		tab = 'route',
		onTab,
		onPlace,
		onClose,
		placeBusy = false
	}: {
		route?: RouteDecision | null;
		profile?: Profile | null;
		tools?: ToolInfo[];
		tab?: 'route' | 'place' | 'tools';
		onTab: (tab: 'route' | 'place' | 'tools') => void;
		onPlace: (query: string) => Promise<void> | void;
		onClose?: () => void;
		placeBusy?: boolean;
	} = $props();

	let query = $state('');
	let placeError = $state<string | null>(null);

	$effect(() => {
		if (profile?.place && !query) query = profile.place;
	});

	let groups = $derived.by(() => {
		const map = new Map<string, ToolInfo[]>();
		for (const tool of tools) {
			const list = map.get(tool.domain) ?? [];
			list.push(tool);
			map.set(tool.domain, list);
		}
		return Array.from(map.entries());
	});

	let ToolIcon = $derived(toolIcon(route?.tool));
	let DomainIcon = $derived(domainIcon(route?.domain));
	let confidence = $derived(route?.confidence ?? 0);
	let routeJson = $derived(route ? JSON.stringify(route, null, 2) : '');

	async function resolvePlace() {
		if (!query.trim() || placeBusy) return;
		placeError = null;
		try {
			await onPlace(query.trim());
		} catch (error) {
			placeError = error instanceof Error ? error.message : String(error);
		}
	}
</script>

<aside
	class="flex w-[356px] shrink-0 flex-col border-l border-line-soft/80 bg-panel/55 backdrop-blur"
>
	<div class="flex h-[54px] shrink-0 items-center justify-between border-b border-line-soft/80 px-4">
		<div class="flex items-center gap-2 text-[11px] font-semibold tracking-[0.16em] text-faint">
			<Waypoints class="size-3.5" strokeWidth={2} />
			INSPECTOR
		</div>
		<div class="flex items-center gap-2">
			<span class="inline-flex items-center gap-1 rounded-md border border-line/60 bg-card/50 px-1.5 py-0.5 text-[9px] text-faint">
				<CircleDot class="size-2.5 text-mint" />
				local
			</span>
			<button
				class="focus-ring grid size-7 place-items-center rounded-md text-muted hover:bg-white/5 hover:text-ink"
				onclick={onClose}
				title="Close inspector"
				aria-label="Close inspector"
			>
				<PanelRightClose class="size-4" strokeWidth={1.8} />
			</button>
		</div>
	</div>

	<div class="flex shrink-0 gap-1 border-b border-line-soft/80 p-2">
		{#each [{ id: 'route', label: 'Route', icon: RouteIcon }, { id: 'place', label: 'Place', icon: MapPin }, { id: 'tools', label: 'Tools', icon: Wrench }] as item}
			<button
				class="focus-ring flex flex-1 items-center justify-center gap-1.5 rounded-lg px-2 py-1.5 text-[10.5px] font-medium transition {tab === item.id
					? 'bg-white/[.07] text-ink'
					: 'text-muted hover:bg-white/[.04] hover:text-ink'}"
				onclick={() => onTab(item.id as 'route' | 'place' | 'tools')}
			>
				<item.icon class="size-3.5" strokeWidth={1.9} />
				{item.label}
			</button>
		{/each}
	</div>

	<div class="min-h-0 flex-1 overflow-y-auto p-4">
		{#if tab === 'route'}
			{#if !route}
				<div class="rounded-lg border border-dashed border-line bg-card/25 p-6 text-center">
					<RouteIcon class="mx-auto size-5 text-faint" strokeWidth={1.6} />
					<p class="mt-2 text-[12px] text-muted">No route yet.</p>
					<p class="mt-1 text-[10.5px] text-faint">Ask a question to inspect the decision.</p>
				</div>
			{:else}
				<div class="rounded-lg border border-line/70 bg-card/45 p-4">
					<div class="flex items-start justify-between gap-2">
						<div class="flex items-center gap-2.5">
							<span class="grid size-9 place-items-center rounded-xl bg-mint/10 text-mint">
								<ToolIcon class="size-4" strokeWidth={1.9} />
							</span>
							<div>
								<div class="font-mono text-[11.5px] text-ink">{route.tool ?? route.decision ?? 'decision'}</div>
								<div class="mt-0.5 flex items-center gap-1.5 text-[9.5px] text-faint">
									<DomainIcon class="size-3" />
									{route.domain ?? route.decision ?? 'router'}
									{#if route.source}· {route.source}{/if}
									{#if route.execution}· {route.execution}{/if}
								</div>
							</div>
						</div>
						<CopyButton text={routeJson} subtle />
					</div>

					{#if route.confidence !== undefined}
						<div class="mt-4">
							<div class="flex items-center justify-between text-[9.5px] text-faint">
								<span>CONFIDENCE</span>
								<span class="font-mono text-muted">{confidence}</span>
							</div>
							<div class="mt-1.5 h-1.5 overflow-hidden rounded-full bg-white/[.05]">
								<div
									class="h-full rounded-full bg-gradient-to-r from-mint to-emerald-300"
									style={`width: ${Math.min(100, Math.max(0, confidence))}%`}
								></div>
							</div>
						</div>
					{/if}

					{#if route.reason}
						<p class="mt-3 text-[11px] leading-relaxed text-muted">{route.reason}</p>
					{/if}

					{#if route.decision}
						<div class="mt-3 inline-flex items-center gap-1.5 rounded-md border border-amber-400/25 bg-amber-400/[.07] px-2 py-1 text-[10px] text-amber-200">
							{route.decision}
							{#if route.missing?.length}
								· {route.missing.join(', ')}
							{/if}
						</div>
					{/if}
				</div>

				{#if route.args && Object.keys(route.args).length > 0}
					<div class="mt-3 rounded-lg border border-line/60 bg-card/25 p-3.5">
						<div class="text-[9.5px] font-semibold tracking-[0.16em] text-faint">ARGUMENTS</div>
						<div class="mt-2 space-y-1.5">
							{#each Object.entries(route.args) as [key, value]}
								<div class="grid grid-cols-[84px_1fr] gap-2 text-[10.5px]">
									<span class="font-mono text-faint">{key}</span>
									<span class="break-words text-muted">{value}</span>
								</div>
							{/each}
						</div>
					</div>
				{/if}

				<details class="mt-3 rounded-lg border border-line/60 bg-card/25 p-3.5">
					<summary class="cursor-pointer list-none text-[9.5px] font-semibold tracking-[0.16em] text-faint transition hover:text-muted">
						RAW DECISION
					</summary>
					<pre class="mt-2 max-h-64 overflow-auto font-mono text-[9.5px] leading-relaxed text-muted">{routeJson}</pre>
				</details>
			{/if}
		{:else if tab === 'place'}
			<div class="rounded-lg border border-line/70 bg-card/40 p-4">
				<div class="text-[9.5px] font-semibold tracking-[0.16em] text-faint">BIRTHPLACE</div>
				<div class="mt-1 text-[11px] leading-relaxed text-muted">
					Resolve a city to latitude, longitude, and IANA timezone. Offline dataset.
				</div>
				<div class="mt-3 flex items-center gap-2 rounded-xl border border-line bg-canvas/60 px-2.5 py-2">
					<Search class="size-3.5 shrink-0 text-faint" />
					<input
						class="w-full bg-transparent text-[12px] text-ink outline-none placeholder:text-faint"
						placeholder="Bangkok, Chiang Mai, Yala…"
						bind:value={query}
						onkeydown={(event) => {
							if (event.key === 'Enter') void resolvePlace();
						}}
					/>
				</div>
				<button
					class="focus-ring mt-2 flex w-full items-center justify-center gap-2 rounded-xl bg-mint px-3 py-2 text-[11.5px] font-semibold text-canvas transition hover:bg-emerald-300 disabled:opacity-40"
					onclick={resolvePlace}
					disabled={placeBusy || !query.trim()}
				>
					{#if placeBusy}
						<CircleDot class="size-3.5 animate-pulse-soft" />
						Resolving…
					{:else}
						<Check class="size-3.5" strokeWidth={2.4} />
						Resolve offline
					{/if}
				</button>
				{#if placeError}
					<p class="mt-2 text-[10.5px] leading-relaxed text-rose-300">{placeError}</p>
				{/if}
			</div>

			{#if profile}
				<div class="mt-3 rounded-lg border border-line bg-panel p-4">
					<div class="flex items-center gap-2">
						<span class="grid size-8 place-items-center rounded-lg bg-amber-400/12 text-amber-300">
							<MapPin class="size-4" strokeWidth={1.9} />
						</span>
						<div class="min-w-0">
							<div class="truncate text-[12px] font-semibold text-ink">{profile.place}</div>
							<div class="text-[10px] text-faint">saved for this conversation</div>
						</div>
					</div>
					<div class="mt-3 grid grid-cols-3 gap-2 text-center">
						<div class="rounded-lg border border-line/50 bg-canvas/40 px-1 py-2">
							<div class="text-[9px] text-faint">LAT</div>
							<div class="mt-0.5 font-mono text-[10.5px] text-muted">{profile.latitude.toFixed(4)}</div>
						</div>
						<div class="rounded-lg border border-line/50 bg-canvas/40 px-1 py-2">
							<div class="text-[9px] text-faint">LON</div>
							<div class="mt-0.5 font-mono text-[10.5px] text-muted">{profile.longitude.toFixed(4)}</div>
						</div>
						<div class="rounded-lg border border-line/50 bg-canvas/40 px-1 py-2">
							<div class="text-[9px] text-faint">TZ</div>
							<div class="mt-0.5 truncate font-mono text-[10.5px] text-muted" title={profile.timezone}>{profile.timezone.replace('Asia/', '')}</div>
						</div>
					</div>
				</div>
			{:else}
				<div class="mt-3 rounded-lg border border-dashed border-line bg-card/20 p-4 text-center">
					<MapPin class="mx-auto size-4 text-faint" strokeWidth={1.6} />
					<p class="mt-1.5 text-[10.5px] text-faint">No place saved. Charts will ask for one.</p>
				</div>
			{/if}
		{:else}
			<div class="space-y-4">
				{#each groups as [domain, items]}
					<div>
						<div class="mb-1.5 flex items-center gap-1.5 text-[9.5px] font-semibold tracking-[0.16em] text-faint">
							{#if domain === 'astro'}
								<CircleDot class="size-3 text-violet" />
								ASTRO
							{:else}
								<CircleDot class="size-3 text-mint" />
								CALC
							{/if}
							<span class="ml-auto text-faint/70">{items.length}</span>
						</div>
						<div class="space-y-1">
							{#each items as tool}
								{@const Icon = toolIcon(tool.name)}
								<div class="flex items-start gap-2.5 rounded-xl border border-line/50 bg-card/30 px-3 py-2">
									<span class="mt-0.5 grid size-6 shrink-0 place-items-center rounded-md bg-white/[.04] text-muted">
										<Icon class="size-3" strokeWidth={1.9} />
									</span>
									<div class="min-w-0">
										<div class="font-mono text-[10.5px] text-ink">{tool.name}</div>
										<div class="mt-0.5 text-[9.5px] leading-relaxed text-faint">{tool.summary}</div>
									</div>
								</div>
							{/each}
						</div>
					</div>
				{/each}
			</div>
		{/if}
	</div>
</aside>
