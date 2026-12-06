<script lang="ts">
	import { FolderPlus, MessageSquare, Search } from '@lucide/svelte';
	import type { Session } from '../types';

	let {
		sessions = [],
		active,
		profile,
		onSelect,
		onNew
	}: {
		sessions?: Session[];
		active: string;
		profile?: { place: string } | null;
		onSelect: (id: string) => void;
		onNew: () => void;
	} = $props();

	let search = $state('');

	let filtered = $derived(
		sessions.filter((session) => session.id.toLowerCase().includes(search.toLowerCase()))
	);
</script>

<aside
	class="flex w-[276px] shrink-0 flex-col border-r border-line-soft/80 bg-panel/55 backdrop-blur"
>
	<div class="px-4 pt-5">
		<div class="flex items-center justify-between">
			<div>
				<div class="text-[11px] font-semibold tracking-[0.18em] text-faint">WORKSPACE</div>
				<h1 class="mt-1 text-[17px] font-semibold tracking-[-0.02em] text-ink">Conversations</h1>
			</div>
			<button
				class="focus-ring grid size-9 place-items-center rounded-xl border border-line bg-card/70 text-muted transition hover:border-mint/40 hover:text-mint"
				onclick={onNew}
				title="New conversation"
				aria-label="New conversation"
			>
				<FolderPlus class="size-[17px]" strokeWidth={1.8} />
			</button>
		</div>

		<label class="mt-4 flex items-center gap-2 rounded-xl border border-line-soft bg-canvas/60 px-3 py-2">
			<Search class="size-3.5 shrink-0 text-faint" strokeWidth={2} />
			<input
				class="w-full bg-transparent text-[12.5px] text-ink outline-none placeholder:text-faint"
				placeholder="Filter conversations"
				bind:value={search}
			/>
		</label>
	</div>

	<div class="mt-5 flex items-center justify-between px-4 text-[10px] font-semibold tracking-[0.16em] text-faint">
		<span>FOLDERS</span>
		<span class="rounded-md bg-white/[.04] px-1.5 py-0.5 text-[9px] text-muted">{sessions.length}</span>
	</div>

	<div class="mt-2 flex-1 overflow-y-auto px-2 pb-3">
		{#if filtered.length === 0}
			<div class="mx-2 mt-3 rounded-xl border border-dashed border-line bg-card/30 p-4 text-center">
				<MessageSquare class="mx-auto size-5 text-faint" strokeWidth={1.6} />
				<p class="mt-2 text-[12px] text-muted">No conversations yet.</p>
				<p class="mt-1 text-[11px] text-faint">The first turn creates a folder.</p>
			</div>
		{/if}
		{#each filtered as session (session.id)}
			{@const selected = session.id === active}
			<button
				class="group mb-0.5 flex w-full items-center gap-2.5 rounded-xl px-2.5 py-2 text-left transition {selected
					? 'bg-mint/[.08] text-ink'
					: 'text-muted hover:bg-white/[.04] hover:text-ink'}"
				onclick={() => onSelect(session.id)}
			>
				<span
					class="grid size-7 shrink-0 place-items-center rounded-lg {selected
						? 'bg-amber-400/10'
						: 'bg-white/[.03]'}"
				>
					<img
						src="/icons/folder-messages.svg"
						alt=""
						class="size-[18px] transition {selected
							? 'drop-shadow-[0_0_7px_rgba(255,152,0,.45)]'
							: 'opacity-75 group-hover:opacity-100'}"
					/>
				</span>
				<span class="min-w-0 flex-1">
					<span class="block truncate text-[12.5px] font-medium">{session.id}</span>
					<span class="block text-[10px] text-faint">{session.turns} turns</span>
				</span>
				{#if selected}
					<span class="size-1.5 rounded-full bg-mint"></span>
				{/if}
			</button>
		{/each}
	</div>

	<div class="border-t border-line-soft/80 p-3">
		<div class="rounded-xl border border-line bg-card/40 p-3">
			<div class="flex items-center gap-2 text-[10px] font-semibold tracking-[0.14em] text-faint">
				<span class="size-1.5 rounded-full bg-mint"></span>
				DETERMINISTIC
			</div>
			<p class="mt-1.5 truncate text-[11.5px] text-muted">
				{profile?.place ?? 'No birthplace saved'}
			</p>
		</div>
	</div>
</aside>
