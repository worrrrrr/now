<script lang="ts">
	import {
		ArrowUp,
		Calculator,
		Compass,
		Grid2X2,
		MapPin,
		Orbit,
		PanelLeft,
		PanelRight,
		Sparkles,
		SquareFunction
	} from '@lucide/svelte';
	import { tick } from 'svelte';
	import Trajectory from './Trajectory.svelte';
	import TurnCard from './TurnCard.svelte';
	import type { Turn } from '../types';

	let {
		turns = [],
		session,
		busy = false,
		error,
		profile,
		view = 'chat',
		sidebarOpen = true,
		inspectorOpen = true,
		onView,
		onToggleSidebar,
		onToggleInspector,
		onPlaces,
		onSend
	}: {
		turns?: Turn[];
		session: string;
		busy?: boolean;
		error?: string | null;
		profile?: { place: string } | null;
		view?: 'chat' | 'trajectory';
		sidebarOpen?: boolean;
		inspectorOpen?: boolean;
		onView: (view: 'chat' | 'trajectory') => void;
		onToggleSidebar: () => void;
		onToggleInspector: () => void;
		onPlaces: () => void;
		onSend: (text: string) => Promise<void> | void;
	} = $props();

	let draft = $state('');
	let scroller = $state<HTMLDivElement>();

	let starters = [
		{ label: 'Solve an equation', text: 'แก้สมการ x^2 - 5*x + 6 = 0', icon: SquareFunction },
		{ label: 'Factor a polynomial', text: 'แยกตัวประกอบ x^3 - 6*x^2 + 11*x - 6', icon: Grid2X2 },
		{ label: 'Read a chart', text: 'ดูดวง 1992-08-08 16:49', icon: Orbit },
		{ label: 'Exact arithmetic', text: '9.8 - 9.11', icon: Calculator }
	];

	$effect(() => {
		if (view !== 'chat' || turns.length === 0) return;
		void tick().then(() => {
			const last = scroller?.querySelector('[data-turn]:last-of-type') as HTMLElement | null;
			if (last && scroller) {
				const top =
					last.getBoundingClientRect().top -
					scroller.getBoundingClientRect().top +
					scroller.scrollTop -
					8;
				scroller.scrollTo({ top: Math.max(0, top), behavior: 'smooth' });
			}
		});
	});

	async function submit(text?: string) {
		const value = (text ?? draft).trim();
		if (!value || busy) return;
		draft = '';
		await onSend(value);
	}

	function keydown(event: KeyboardEvent) {
		if (event.key === 'Enter' && !event.shiftKey) {
			event.preventDefault();
			void submit();
		}
	}
</script>

<section class="flex min-w-0 flex-1 flex-col bg-canvas">
	<header class="shrink-0 border-b border-line bg-panel/40">
		<div class="flex h-12 items-center justify-between gap-3 px-4">
			<div class="flex min-w-0 items-center gap-2">
				{#if !sidebarOpen}
					<button
						class="focus-ring grid size-7 place-items-center rounded-md text-muted hover:bg-white/5 hover:text-ink"
						onclick={onToggleSidebar}
						title="Open sidebar"
						aria-label="Open sidebar"
					>
						<PanelLeft class="size-4" strokeWidth={1.8} />
					</button>
				{/if}
				<span class="truncate text-[13px] font-medium text-ink">{session}</span>
				<span class="rounded border border-line bg-card px-1.5 py-0.5 text-[9px] text-faint">
					{turns.length} turns
				</span>
			</div>
			<div class="flex items-center gap-2">
				<span class="hidden items-center gap-1.5 rounded border border-line bg-card px-2 py-1 text-[9.5px] text-muted sm:inline-flex">
					<span class="size-1.5 rounded-full bg-mint"></span>
					zero-token
				</span>
				<button
					class="focus-ring grid size-7 place-items-center rounded-md text-muted hover:bg-white/5 hover:text-ink"
					onclick={onToggleInspector}
					title={inspectorOpen ? 'Hide inspector' : 'Show inspector'}
					aria-label={inspectorOpen ? 'Hide inspector' : 'Show inspector'}
				>
					<PanelRight class="size-4" strokeWidth={1.8} />
				</button>
			</div>
		</div>

		<div class="flex items-center gap-1 px-3">
			{#each [{ id: 'chat', label: 'Chat' }, { id: 'trajectory', label: 'Trajectory' }] as tab}
				<button
					class="relative px-2.5 py-2 text-[11.5px] transition {view === tab.id
						? 'text-ink'
						: 'text-muted hover:text-ink'}"
					onclick={() => onView(tab.id as 'chat' | 'trajectory')}
				>
					{tab.label}
					{#if view === tab.id}
						<span class="absolute inset-x-2 -bottom-px h-px bg-mint"></span>
					{/if}
				</button>
			{/each}
		</div>
	</header>

	{#if view === 'trajectory'}
		<div class="min-h-0 flex-1 overflow-y-auto">
			<Trajectory {turns} />
		</div>
	{:else}
		<div bind:this={scroller} class="min-h-0 flex-1 overflow-y-auto px-6 py-5">
			<div class="mx-auto w-full max-w-[780px]">
				{#if error}
					<div class="mb-4 flex items-start gap-3 rounded-lg border border-rose/30 bg-rose/[.05] px-4 py-3 text-[12px] text-rose-100">
						<Compass class="mt-0.5 size-4 shrink-0" strokeWidth={1.8} />
						<div>
							<div class="font-medium">API is not reachable</div>
							<div class="mt-0.5 text-[11px] text-rose-200/70">{error}</div>
							<div class="mt-1 text-[10.5px] text-rose-200/50">Start it with <code>cargo run -p now-server</code>.</div>
						</div>
					</div>
				{/if}

				{#if turns.length === 0}
					<div class="flex min-h-[48vh] flex-col items-center justify-center text-center">
						<div class="grid size-11 place-items-center rounded-lg border border-line bg-card">
							<Sparkles class="size-5 text-muted" strokeWidth={1.7} />
						</div>
						<h2 class="mt-4 text-[17px] font-medium text-ink">Start a deterministic session</h2>
						<p class="mt-1.5 max-w-[52ch] text-[12px] leading-relaxed text-muted">
							Exact math, number theory, and four chart systems. No model in the routing path.
						</p>
						<div class="mt-5 grid w-full max-w-[560px] gap-1.5 sm:grid-cols-2">
							{#each starters as starter}
								<button
									class="focus-ring flex items-center gap-2.5 rounded-md border border-line bg-panel px-3 py-2 text-left transition hover:border-line-soft hover:bg-card"
									onclick={() => submit(starter.text)}
								>
									<starter.icon class="size-3.5 shrink-0 text-faint" strokeWidth={1.8} />
									<span class="min-w-0">
										<span class="block text-[11px] text-ink">{starter.label}</span>
										<span class="block truncate text-[10px] text-faint">{starter.text}</span>
									</span>
								</button>
							{/each}
						</div>
					</div>
				{:else}
					<div class="space-y-6">
						{#each turns as turn (turn.seq)}
							<div data-turn>
								<TurnCard {turn} />
							</div>
						{/each}
						{#if busy}
							<div class="flex items-center gap-2 pl-1 text-[11px] text-muted">
								<span class="size-1.5 animate-pulse-soft rounded-full bg-mint"></span>
								routing and computing…
							</div>
						{/if}
					</div>
				{/if}
			</div>
		</div>

		<div class="shrink-0 border-t border-line bg-canvas px-4 py-3">
			<div class="mx-auto w-full max-w-[780px]">
				<div class="rounded-xl border border-line bg-panel p-2 transition focus-within:border-line-soft">
					<textarea
						class="max-h-40 min-h-[52px] w-full resize-none bg-transparent px-2 py-1.5 text-[12.5px] leading-relaxed text-ink outline-none placeholder:text-faint"
						rows="2"
						placeholder="Message or run a task. / commands, @ files or sessions"
						bind:value={draft}
						onkeydown={keydown}
						disabled={busy}
					></textarea>
					<div class="flex items-center justify-between gap-2 px-1 pt-1">
						<div class="flex items-center gap-1">
							<button
								class="flex max-w-[220px] items-center gap-1.5 rounded-md px-2 py-1 text-[10px] text-muted transition hover:bg-white/5 hover:text-ink"
								onclick={onPlaces}
								title="Change birthplace"
							>
								<MapPin class="size-3 text-amber-400" strokeWidth={1.9} />
								<span class="truncate">{profile?.place ?? 'Set birthplace'}</span>
							</button>
						</div>
						<div class="flex items-center gap-2">
							<span class="hidden text-[9.5px] text-faint sm:inline">Enter to send</span>
							<button
								class="focus-ring grid size-8 place-items-center rounded-full bg-sky-500 text-white transition hover:bg-sky-400 disabled:cursor-not-allowed disabled:opacity-30"
								onclick={() => submit()}
								disabled={busy || draft.trim().length === 0}
								title="Send"
								aria-label="Send"
							>
								<ArrowUp class="size-4" strokeWidth={2.2} />
							</button>
						</div>
					</div>
				</div>
				<div class="mt-1 flex items-center justify-between px-1 text-[9px] text-faint">
					<span>Shift+Enter for a new line</span>
					<span class="flex items-center gap-3">
						<span>{turns.length} turns</span>
						<span class="inline-flex items-center gap-1"><span class="size-1 rounded-full bg-mint"></span>local</span>
					</span>
				</div>
			</div>
		</div>
	{/if}
</section>
