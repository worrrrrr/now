<script lang="ts">
	import {
		ArrowUp,
		Calculator,
		Compass,
		FolderOpen,
		Grid2X2,
		Orbit,
		Sparkles,
		SquareFunction
	} from '@lucide/svelte';
	import TurnCard from './TurnCard.svelte';
	import type { Turn } from '../types';

	let {
		turns = [],
		session,
		busy = false,
		error,
		profile,
		onSend
	}: {
		turns?: Turn[];
		session: string;
		busy?: boolean;
		error?: string | null;
		profile?: { place: string } | null;
		onSend: (text: string) => Promise<void> | void;
	} = $props();

	let draft = $state('');
	let scroller = $state<HTMLDivElement>();

	let starters = [
		{ label: 'Solve an equation', text: 'แก้สมการ x^2 - 5*x + 6 = 0', icon: SquareFunction, tint: 'text-mint' },
		{ label: 'Factor a polynomial', text: 'แยกตัวประกอบ x^3 - 6*x^2 + 11*x - 6', icon: Grid2X2, tint: 'text-sky-300' },
		{ label: 'Read a chart', text: 'ดูดวง 1992-08-08 16:49', icon: Orbit, tint: 'text-violet' },
		{ label: 'Exact arithmetic', text: '9.8 - 9.11', icon: Calculator, tint: 'text-amber-300' }
	];

	$effect(() => {
		if (turns.length === 0) return;
		queueMicrotask(() => {
			const last = scroller?.querySelector('[data-turn]:last-of-type') as HTMLElement | null;
			if (last && scroller) {
				scroller.scrollTo({ top: Math.max(0, last.offsetTop - 16), behavior: 'smooth' });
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

<section class="flex min-w-0 flex-1 flex-col">
	<header class="flex h-[54px] shrink-0 items-center justify-between border-b border-line-soft/80 bg-panel/30 px-5 backdrop-blur">
		<div class="flex min-w-0 items-center gap-2.5">
			<span class="grid size-7 place-items-center rounded-lg bg-amber-400/12 text-amber-400">
				<FolderOpen class="size-4" strokeWidth={1.9} />
			</span>
			<div class="min-w-0">
				<div class="truncate text-[13px] font-semibold text-ink">{session}</div>
				<div class="truncate text-[10px] text-faint">{turns.length} turns · local SQLite</div>
			</div>
		</div>
		<div class="flex items-center gap-2">
			<span class="inline-flex items-center gap-1.5 rounded-lg border border-mint/20 bg-mint/[.07] px-2 py-1 text-[10px] font-medium text-mint">
				<span class="size-1.5 rounded-full bg-mint shadow-[0_0_8px_rgba(110,231,183,.9)]"></span>
				zero-token
			</span>
		</div>
	</header>

	<div bind:this={scroller} class="min-h-0 flex-1 overflow-y-auto px-6 py-5">
		<div class="mx-auto w-full max-w-[860px]">
			{#if error}
				<div class="mb-4 flex items-start gap-3 rounded-2xl border border-rose/30 bg-rose/[.07] px-4 py-3 text-[12px] text-rose-100">
					<Compass class="mt-0.5 size-4 shrink-0" strokeWidth={1.9} />
					<div>
						<div class="font-semibold">API is not reachable</div>
						<div class="mt-0.5 text-[11px] text-rose-200/80">{error}</div>
						<div class="mt-1 text-[10.5px] text-rose-200/60">Start it with <code>cargo run -p now-server</code>.</div>
					</div>
				</div>
			{/if}

			{#if turns.length === 0}
				<div class="grid-lines flex min-h-[52vh] flex-col items-center justify-center rounded-3xl border border-line/40 bg-panel/20 p-10 text-center">
					<div class="relative">
						<div class="absolute inset-0 rounded-2xl bg-mint/20 blur-2xl"></div>
						<div class="relative grid size-14 place-items-center rounded-2xl border border-mint/25 bg-mint/10 text-mint">
							<Sparkles class="size-6" strokeWidth={1.8} />
						</div>
					</div>
					<h2 class="mt-5 text-[22px] font-semibold tracking-[-0.03em] text-ink">What should we compute?</h2>
					<p class="mt-2 max-w-[48ch] text-[12.5px] leading-relaxed text-muted">
						Exact math, number theory, and four chart systems. Routing is deterministic and never calls a model.
					</p>
					<div class="mt-6 grid w-full max-w-[620px] gap-2 sm:grid-cols-2">
						{#each starters as starter}
							<button
								class="focus-ring group flex items-center gap-3 rounded-xl border border-line/70 bg-card/40 px-3.5 py-3 text-left transition hover:border-mint/30 hover:bg-card/70"
								onclick={() => submit(starter.text)}
							>
								<span class="grid size-8 shrink-0 place-items-center rounded-lg bg-white/[.04] {starter.tint}">
									<starter.icon class="size-4" strokeWidth={1.8} />
								</span>
								<span class="min-w-0">
									<span class="block text-[11.5px] font-medium text-ink">{starter.label}</span>
									<span class="block truncate text-[10.5px] text-faint">{starter.text}</span>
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

	<div class="shrink-0 border-t border-line-soft/80 bg-panel/40 px-6 py-3.5 backdrop-blur">
		<div class="mx-auto w-full max-w-[860px]">
			<div class="flex items-end gap-2 rounded-2xl border border-line bg-card/60 p-2 shadow-[0_18px_60px_-32px_rgba(0,0,0,.9)] focus-within:border-mint/35">
				<div class="grid size-8 shrink-0 place-items-center rounded-lg bg-white/[.03] text-faint">
					<Sparkles class="size-4" strokeWidth={1.8} />
				</div>
				<textarea
					class="max-h-32 min-h-[38px] flex-1 resize-none bg-transparent px-1.5 py-2 text-[13px] leading-relaxed text-ink outline-none placeholder:text-faint"
					rows="1"
					placeholder="Ask in Thai or English…"
					bind:value={draft}
					onkeydown={keydown}
					disabled={busy}
				></textarea>
				<button
					class="focus-ring grid size-9 shrink-0 place-items-center rounded-xl bg-mint text-canvas transition hover:bg-emerald-300 disabled:cursor-not-allowed disabled:opacity-40"
					onclick={() => submit()}
					disabled={busy || draft.trim().length === 0}
					title="Send"
					aria-label="Send"
				>
					<ArrowUp class="size-4" strokeWidth={2.4} />
				</button>
			</div>
			<div class="mt-1.5 flex items-center justify-between px-1 text-[9.5px] text-faint">
				<span>Enter to send · Shift+Enter for a new line</span>
				<span class="hidden items-center gap-1 sm:inline-flex"><Compass class="size-3" /> deterministic router</span>
			</div>
		</div>
	</div>
</section>
