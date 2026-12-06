<script lang="ts">
	import { FolderPlus, MapPin, MessageSquare, PanelLeftClose, Search, Wrench } from '@lucide/svelte';
	import type { Session } from '../types';

	let {
		sessions = [],
		active,
		profile,
		onSelect,
		onNew,
		onClose,
		onTools,
		onPlaces
	}: {
		sessions?: Session[];
		active: string;
		profile?: { place: string } | null;
		onSelect: (id: string) => void;
		onNew: () => void;
		onClose: () => void;
		onTools: () => void;
		onPlaces: () => void;
	} = $props();

	let search = $state('');
	let filtered = $derived(
		sessions.filter((session) => session.id.toLowerCase().includes(search.toLowerCase()))
	);
</script>

<aside class="flex w-[264px] shrink-0 flex-col border-r border-line bg-panel">
	<div class="flex items-center justify-between px-3.5 pt-3.5">
		<div class="flex items-center gap-2">
			<div class="grid size-8 place-items-center rounded-lg bg-white text-[15px] font-black text-canvas">
				N
			</div>
			<div class="flex items-baseline gap-1.5">
				<span class="text-[15px] font-semibold tracking-[-0.02em] text-ink">now</span>
				<span class="rounded border border-line bg-card px-1 py-0.5 text-[8px] font-bold tracking-[0.1em] text-muted">OS</span>
			</div>
		</div>
		<button
			class="focus-ring grid size-8 place-items-center rounded-md text-muted transition hover:bg-white/5 hover:text-ink"
			onclick={onClose}
			title="Collapse sidebar"
			aria-label="Collapse sidebar"
		>
			<PanelLeftClose class="size-4" strokeWidth={1.8} />
		</button>
	</div>

	<button
		class="focus-ring mx-3 mt-4 flex items-center gap-2 rounded-lg border border-line bg-card px-3 py-2 text-left text-[12px] font-medium text-ink transition hover:border-line-soft hover:bg-card-2"
		onclick={onNew}
	>
		<FolderPlus class="size-4 text-amber-400" strokeWidth={1.8} />
		New session
	</button>

	<nav class="mt-1 px-2 py-2">
		<button class="flex w-full items-center gap-2.5 rounded-md px-2 py-1.5 text-[12px] text-muted transition hover:bg-white/[.04] hover:text-ink">
			<MessageSquare class="size-4" strokeWidth={1.8} />
			Conversations
		</button>
		<button
			class="flex w-full items-center gap-2.5 rounded-md px-2 py-1.5 text-[12px] text-muted transition hover:bg-white/[.04] hover:text-ink"
			onclick={onTools}
		>
			<Wrench class="size-4" strokeWidth={1.8} />
			Tools
		</button>
		<button
			class="flex w-full items-center gap-2.5 rounded-md px-2 py-1.5 text-[12px] text-muted transition hover:bg-white/[.04] hover:text-ink"
			onclick={onPlaces}
		>
			<MapPin class="size-4" strokeWidth={1.8} />
			Places
		</button>
	</nav>

	<div class="mt-2 flex items-center justify-between px-3.5 text-[10px] font-semibold tracking-[0.1em] text-faint">
		<span>WORKSPACES</span>
		<span class="rounded bg-white/[.04] px-1.5 py-0.5 text-[9px] text-muted">{sessions.length}</span>
	</div>

	<div class="mx-3 mt-2 flex items-center gap-2 rounded-md border border-line-soft bg-canvas/40 px-2 py-1.5">
		<Search class="size-3.5 text-faint" strokeWidth={2} />
		<input
			class="w-full bg-transparent text-[11.5px] text-ink outline-none placeholder:text-faint"
			placeholder="Search"
			bind:value={search}
		/>
	</div>

	<div class="mt-2 min-h-0 flex-1 overflow-y-auto px-2">
		<div class="flex items-center gap-2 rounded-md px-2 py-1.5">
			<img src="/icons/folder-messages.svg" alt="" class="size-4" />
			<span class="text-[12px] font-medium text-ink">now</span>
			<span class="ml-auto text-[10px] text-faint">{sessions.length}</span>
		</div>

		<div class="ml-3 space-y-0.5 border-l border-line-soft pl-2">
			{#if filtered.length === 0}
				<p class="px-2 py-3 text-[11px] text-faint">No sessions yet.</p>
			{/if}
			{#each filtered as session (session.id)}
				{@const selected = session.id === active}
				<button
					class="group flex w-full items-center gap-2 rounded-md px-2 py-1.5 text-left transition {selected
						? 'bg-white/[.06] text-ink'
						: 'text-muted hover:bg-white/[.03] hover:text-ink'}"
					onclick={() => onSelect(session.id)}
				>
					<MessageSquare class="size-3.5 shrink-0 {selected ? 'text-sky-300' : 'text-faint'}" strokeWidth={1.8} />
					<span class="min-w-0 flex-1 truncate text-[11.5px]">{session.id}</span>
					<span class="text-[9.5px] text-faint">{session.turns}</span>
				</button>
			{/each}
		</div>
	</div>

	<div class="border-t border-line p-3">
		<div class="flex items-center gap-2 rounded-lg bg-card/40 px-2.5 py-2">
			<span class="size-1.5 rounded-full bg-mint"></span>
			<div class="min-w-0">
				<div class="text-[10px] font-medium text-muted">Local workspace</div>
				<div class="truncate text-[9.5px] text-faint">{profile?.place ?? 'SQLite · zero-token'}</div>
			</div>
		</div>
	</div>
</aside>
