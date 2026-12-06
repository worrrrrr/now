<script lang="ts">
	import { AlertTriangle, ArrowUpRight, CircleHelp, CornerDownRight, User } from '@lucide/svelte';
	import AnswerAstro from './AnswerAstro.svelte';
	import AnswerCalc from './AnswerCalc.svelte';
	import { domainIcon, toolIcon } from '../tool-meta';
	import type { RouteDecision, Turn } from '../types';

	let { turn }: { turn: Turn } = $props();

	let route = $derived.by<RouteDecision>(() => {
		try {
			return JSON.parse(turn.route) as RouteDecision;
		} catch {
			return {};
		}
	});

	let chart = $derived.by<any>(() => {
		if (!route.tool?.startsWith('astro.')) return null;
		try {
			return JSON.parse(turn.output);
		} catch {
			return null;
		}
	});

	let DomainIcon = $derived(domainIcon(route.domain));
	let ToolIcon = $derived(toolIcon(route.tool));
	let isDecision = $derived(Boolean(route.decision));
	let confidence = $derived(route.confidence ?? 0);
</script>

<article class="animate-rise space-y-2.5">
	<div class="flex justify-end">
		<div class="flex max-w-[86%] items-start gap-2.5">
			<div class="rounded-2xl rounded-tr-md border border-line/70 bg-card-2/90 px-4 py-2.5 shadow-[0_8px_24px_-18px_rgba(0,0,0,.9)]">
				<p class="whitespace-pre-wrap text-[13px] leading-relaxed text-ink">{turn.input}</p>
			</div>
			<span class="mt-0.5 grid size-7 shrink-0 place-items-center rounded-full border border-line bg-panel text-faint">
				<User class="size-3.5" strokeWidth={1.8} />
			</span>
		</div>
	</div>

	<div class="flex items-center gap-2 pl-1">
		<span class="grid size-5 place-items-center rounded-md bg-mint/10 text-mint">
			<DomainIcon class="size-3" strokeWidth={2} />
		</span>
		<span class="rounded-md border border-line/60 bg-card/50 px-1.5 py-0.5 font-mono text-[9.5px] text-muted">
			{route.tool ?? route.decision ?? 'route'}
		</span>
		{#if !isDecision}
			<span class="text-[9.5px] text-faint">confidence {confidence}</span>
		{/if}
		{#if route.source}
			<span class="text-[9.5px] text-faint">· {route.source}</span>
		{/if}
		{#if route.reason}
			<span class="max-w-[46ch] truncate text-[9.5px] text-faint" title={route.reason}>· {route.reason}</span>
		{/if}
	</div>

	{#if route.decision === 'needs_input'}
		<div class="flex items-start gap-3 rounded-2xl border border-amber-400/25 bg-amber-400/[.06] px-4 py-3.5">
			<CircleHelp class="mt-0.5 size-4 shrink-0 text-amber-300" strokeWidth={1.9} />
			<div class="min-w-0 text-[12.5px] leading-relaxed text-amber-100/90">
				Missing birth details. Set a birthplace in the inspector, or add:
				<div class="mt-1.5 flex flex-wrap gap-1">
					{#each route.missing ?? [] as field}
						<span class="rounded-md border border-amber-400/20 bg-amber-400/10 px-1.5 py-0.5 font-mono text-[10px] text-amber-200">{field}</span>
					{/each}
				</div>
			</div>
		</div>
	{:else if route.decision === 'clarify'}
		<div class="flex items-start gap-3 rounded-2xl border border-amber-400/25 bg-amber-400/[.06] px-4 py-3.5">
			<AlertTriangle class="mt-0.5 size-4 shrink-0 text-amber-300" strokeWidth={1.9} />
			<div class="text-[12.5px] leading-relaxed text-amber-100/90">
				{route.reason ?? 'The input is ambiguous.'}
				<div class="mt-1 text-[10.5px] text-amber-200/60">Try a slash command or be more specific.</div>
			</div>
		</div>
	{:else if chart}
		<AnswerAstro {chart} {route} />
	{:else if route.tool?.startsWith('calc.')}
		<AnswerCalc text={turn.output} tool={route.tool} />
	{:else}
		<div class="rounded-2xl border border-line/60 bg-card/60 p-4">
			<div class="mb-2 flex items-center gap-2 text-[10px] font-semibold tracking-[0.16em] text-faint">
				<CornerDownRight class="size-3.5" strokeWidth={2} />
				ANSWER
			</div>
			<pre class="whitespace-pre-wrap break-words font-mono text-[12px] leading-relaxed text-ink">{turn.output}</pre>
		</div>
	{/if}
</article>
