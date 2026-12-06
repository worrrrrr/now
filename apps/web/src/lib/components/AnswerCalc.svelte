<script lang="ts">
	import { Calculator } from '@lucide/svelte';
	import CopyButton from './CopyButton.svelte';

	let { text, tool }: { text: string; tool?: string } = $props();
</script>

<div class="rounded-2xl border border-mint/15 bg-gradient-to-br from-mint/[.07] via-card/60 to-card/30 p-5">
	<div class="flex items-start justify-between gap-4">
		<div class="flex items-center gap-2 text-[10px] font-semibold tracking-[0.16em] text-mint/80">
			<Calculator class="size-3.5" strokeWidth={2} />
			{tool ?? 'result'}
		</div>
		<CopyButton text={text} />
	</div>
	<pre
		class="mt-3 whitespace-pre-wrap break-words font-mono text-[22px] leading-relaxed font-medium tracking-[-0.02em] text-ink">{text}</pre>
</div>
