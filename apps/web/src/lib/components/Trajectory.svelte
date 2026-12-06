<script lang="ts">
	import { CircleDot } from '@lucide/svelte';
	import type { RouteDecision, Turn } from '../types';

	let { turns = [] }: { turns?: Turn[] } = $props();

	function routeOf(turn: Turn): RouteDecision {
		try {
			return JSON.parse(turn.route) as RouteDecision;
		} catch {
			return {};
		}
	}
</script>

<div class="mx-auto w-full max-w-[780px] px-6 py-5">
	<div class="mb-3 flex items-center gap-2 text-[10px] font-semibold tracking-[0.12em] text-faint">
		<CircleDot class="size-3 text-mint" />
		TRAJECTORY
	</div>

	{#if turns.length === 0}
		<div class="rounded-lg border border-dashed border-line px-4 py-10 text-center text-[12px] text-faint">
			No turns yet.
		</div>
	{:else}
		<div class="overflow-hidden rounded-lg border border-line">
			<div class="grid grid-cols-[52px_92px_1fr_64px] gap-3 border-b border-line bg-panel px-3 py-2 text-[9px] font-semibold tracking-[0.1em] text-faint">
				<span>TURN</span>
				<span>ROLE</span>
				<span>ROUTE</span>
				<span class="text-right">CONF</span>
			</div>
			{#each turns as turn (turn.seq)}
				{@const route = routeOf(turn)}
				{@const domain = route.domain === 'astro' ? 'ASTRO' : 'CALC'}
				<div class="grid grid-cols-[52px_92px_1fr_64px] gap-3 border-b border-line-soft px-3 py-2.5 last:border-b-0 hover:bg-white/[.02]">
					<span class="font-mono text-[10.5px] text-faint">{String(turn.seq).padStart(2, '0')}</span>
					<span class="justify-self-start rounded border border-line bg-card px-1.5 py-0.5 text-[9px] font-semibold tracking-[0.06em] {domain === 'ASTRO' ? 'text-violet' : 'text-sky-300'}">{domain}</span>
					<div class="min-w-0">
						<div class="truncate font-mono text-[11px] text-ink">{route.tool ?? route.decision ?? '—'}</div>
						<div class="mt-0.5 truncate text-[10px] text-faint">{turn.input}</div>
					</div>
					<span class="text-right font-mono text-[10.5px] text-muted">{route.confidence ?? '—'}</span>
				</div>
			{/each}
		</div>
	{/if}
</div>
