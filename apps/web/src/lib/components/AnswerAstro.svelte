<script lang="ts">
	import { CalendarDays, Compass, MapPin, Sparkles } from '@lucide/svelte';
	import CopyButton from './CopyButton.svelte';
	import { planetGlyph, trackLabel } from '../tool-meta';
	import type { RouteDecision } from '../types';

	let { chart, route }: { chart: any; route: RouteDecision } = $props();

	const signs = [
		'Aries',
		'Taurus',
		'Gemini',
		'Cancer',
		'Leo',
		'Virgo',
		'Libra',
		'Scorpio',
		'Sagittarius',
		'Capricorn',
		'Aquarius',
		'Pisces'
	];

	let positions = $derived((chart?.positions ?? []) as any[]);
	let sun = $derived(positions.find((position) => position.body === 'Sun'));
	let moon = $derived(positions.find((position) => position.body === 'Moon'));
	let ascendant = $derived(Number(chart?.angles?.ascendant ?? 0));
	let details = $derived(chart?.details ?? {});
	let raw = $derived(JSON.stringify(chart, null, 2));
	let aspects = $derived(((chart?.aspects ?? []) as any[]).slice(0, 5));

	function signName(degree: number): string {
		return signs[Math.floor(((degree % 360) + 360) % 360 / 30)] ?? '';
	}

	function degree(value: number | undefined): string {
		return typeof value === 'number' ? value.toFixed(2) : '0.00';
	}
</script>

<div class="overflow-hidden rounded-2xl border border-violet/20 bg-gradient-to-br from-violet/[.08] via-card/70 to-card/30">
	<div class="flex flex-wrap items-center justify-between gap-3 border-b border-line/60 px-5 py-3.5">
		<div class="flex items-center gap-2">
			<span class="grid size-7 place-items-center rounded-lg bg-violet/15 text-violet">
				<Sparkles class="size-3.5" strokeWidth={2} />
			</span>
			<div>
				<div class="text-[12px] font-semibold text-ink">{trackLabel(chart?.track)}</div>
				<div class="text-[10px] text-faint">{chart?.engine ?? 'analytic ephemeris'}</div>
			</div>
		</div>
		<div class="flex items-center gap-3 text-[10.5px] text-muted">
			{#if route.args?.date}
				<span class="inline-flex items-center gap-1.5">
					<CalendarDays class="size-3.5 text-faint" strokeWidth={1.8} />
					{route.args.date} {route.args.time ?? ''}
				</span>
			{/if}
			{#if route.args?.place}
				<span class="inline-flex items-center gap-1.5">
					<MapPin class="size-3.5 text-faint" strokeWidth={1.8} />
					{route.args.place}
				</span>
			{/if}
			<CopyButton text={raw} subtle />
		</div>
	</div>

	<div class="grid gap-px bg-line/40 sm:grid-cols-3">
		<div class="bg-panel/70 px-5 py-3">
			<div class="text-[9.5px] font-semibold tracking-[0.16em] text-faint">SUN</div>
			<div class="mt-1 flex items-baseline gap-2">
				<span class="text-[20px] leading-none text-amber-300">☉</span>
				<span class="text-[14px] font-semibold text-ink">{sun?.sign ?? '—'}</span>
				<span class="text-[11px] text-muted">{degree(sun?.degree_in_sign)}°</span>
			</div>
		</div>
		<div class="bg-panel/70 px-5 py-3">
			<div class="text-[9.5px] font-semibold tracking-[0.16em] text-faint">MOON</div>
			<div class="mt-1 flex items-baseline gap-2">
				<span class="text-[20px] leading-none text-sky-300">☽</span>
				<span class="text-[14px] font-semibold text-ink">{moon?.sign ?? '—'}</span>
				<span class="text-[11px] text-muted">{degree(moon?.degree_in_sign)}°</span>
			</div>
		</div>
		<div class="bg-panel/70 px-5 py-3">
			<div class="text-[9.5px] font-semibold tracking-[0.16em] text-faint">ASCENDANT</div>
			<div class="mt-1 flex items-baseline gap-2">
				<Compass class="size-4 text-mint" strokeWidth={1.9} />
				<span class="text-[14px] font-semibold text-ink">{signName(ascendant)}</span>
				<span class="text-[11px] text-muted">{degree(ascendant % 30)}°</span>
			</div>
		</div>
	</div>

	<div class="grid grid-cols-[repeat(auto-fit,minmax(420px,1fr))] gap-4 p-5">
		<div>
			<div class="mb-2 text-[10px] font-semibold tracking-[0.16em] text-faint">POSITIONS</div>
			<div class="grid grid-cols-[repeat(auto-fit,minmax(158px,1fr))] gap-1">
				{#each positions as position (position.body)}
					<div class="flex items-center gap-2 rounded-lg border border-line/50 bg-canvas/35 px-2.5 py-1.5">
						<span class="w-5 shrink-0 text-center text-[15px] text-muted">{planetGlyph(position.body)}</span>
						<div class="min-w-0 flex-1">
							<div class="flex items-center gap-1.5">
								<span class="min-w-0 flex-1 truncate text-[11.5px] font-medium text-ink">{position.body}</span>
								<span class="shrink-0 rounded bg-white/[.04] px-1 py-0.5 text-[8.5px] text-faint">H{position.house}</span>
								{#if position.retrograde}
									<span class="shrink-0 text-[8.5px] font-bold text-rose">R</span>
								{/if}
							</div>
							<div class="mt-0.5 flex items-center justify-between gap-1 text-[9.5px] text-faint">
								<span class="truncate">{position.sign}</span>
								<span class="shrink-0 font-mono">{degree(position.degree_in_sign)}°</span>
							</div>
						</div>
					</div>
				{/each}
			</div>
		</div>

		<div class="space-y-3">
			<div class="rounded-xl border border-line/60 bg-canvas/30 p-3.5">
				<div class="text-[10px] font-semibold tracking-[0.16em] text-faint">
					{route.tool === 'astro.bazi' ? 'FOUR PILLARS' : route.tool === 'astro.hd' ? 'BODYGRAPH' : route.tool === 'astro.vedic' ? 'PANCHANGA' : 'CHART NOTES'}
				</div>
				<div class="mt-2 grid grid-cols-2 gap-2 text-[11px]">
					{#if route.tool === 'astro.bazi'}
						<div><span class="text-faint">Year</span><div class="mt-0.5 text-ink">{details.year_pillar ?? '—'}</div></div>
						<div><span class="text-faint">Month</span><div class="mt-0.5 text-ink">{details.month_pillar ?? '—'}</div></div>
						<div><span class="text-faint">Day</span><div class="mt-0.5 text-ink">{details.day_pillar ?? '—'}</div></div>
						<div><span class="text-faint">Hour</span><div class="mt-0.5 text-ink">{details.hour_pillar ?? '—'}</div></div>
						<div class="col-span-2 mt-1 text-[10px] text-muted">{details.useful_god ?? ''}</div>
					{:else if route.tool === 'astro.hd'}
						<div><span class="text-faint">Type</span><div class="mt-0.5 text-ink">{details.hd_type ?? '—'}</div></div>
						<div><span class="text-faint">Profile</span><div class="mt-0.5 text-ink">{details.profile ?? '—'}</div></div>
						<div><span class="text-faint">Authority</span><div class="mt-0.5 text-ink">{details.authority ?? '—'}</div></div>
						<div><span class="text-faint">Channels</span><div class="mt-0.5 text-ink">{details.channels?.length ?? 0}</div></div>
					{:else if route.tool === 'astro.vedic'}
						<div><span class="text-faint">Tithi</span><div class="mt-0.5 text-ink">{details.panchanga?.tithi ?? '—'}</div></div>
						<div><span class="text-faint">Nakshatra</span><div class="mt-0.5 text-ink">{details.moon_nakshatra ?? '—'}</div></div>
						<div><span class="text-faint">Ayanamsha</span><div class="mt-0.5 text-ink">{chart?.meta?.ayanamsha?.toFixed?.(3) ?? '—'}</div></div>
						<div><span class="text-faint">Dasha</span><div class="mt-0.5 text-ink">{details.vimshottari?.[0]?.lord ?? '—'}</div></div>
					{:else}
						<div><span class="text-faint">Sect</span><div class="text-ink capitalize">{details.sect ?? '—'}</div></div>
						<div><span class="text-faint">Phase</span><div class="mt-0.5 text-ink">{details.lunar_phase?.name ?? '—'}</div></div>
						<div><span class="text-faint">Dignities</span><div class="mt-0.5 text-ink">{details.dignities?.length ?? 0}</div></div>
						<div><span class="text-faint">Patterns</span><div class="mt-0.5 text-ink">{details.patterns?.length ?? 0}</div></div>
					{/if}
				</div>
			</div>

			<div class="rounded-xl border border-line/60 bg-canvas/30 p-3.5">
				<div class="flex items-center justify-between text-[10px] font-semibold tracking-[0.16em] text-faint">
					<span>ASPECTS</span>
					<span class="text-muted">{chart?.aspects?.length ?? 0}</span>
				</div>
				<div class="mt-2 space-y-1">
					{#each aspects as aspect}
						<div class="flex items-center justify-between text-[10.5px]">
							<span class="text-muted">{aspect.a} {aspect.kind} {aspect.b}</span>
							<span class="font-mono text-faint">{Number(aspect.orb ?? 0).toFixed(1)}°</span>
						</div>
					{:else}
						<div class="text-[10.5px] text-faint">No aspects in orb.</div>
					{/each}
				</div>
			</div>
		</div>
	</div>

	<details class="group border-t border-line/50 px-5 py-3">
		<summary class="cursor-pointer list-none text-[10.5px] text-faint transition hover:text-muted">
			Raw chart JSON
		</summary>
		<pre class="mt-2 max-h-72 overflow-auto rounded-lg bg-canvas/60 p-3 font-mono text-[10px] leading-relaxed text-muted">{raw}</pre>
	</details>
</div>
