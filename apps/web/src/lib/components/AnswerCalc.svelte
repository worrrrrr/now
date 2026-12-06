<script lang="ts">
	import { Calculator } from '@lucide/svelte';
	import CopyButton from './CopyButton.svelte';

	let { text, tool }: { text: string; tool?: string } = $props();
</script>

<div class="rounded-lg border border-line bg-panel p-4">
	<div class="flex items-start justify-between gap-4">
		<div class="flex items-center gap-2 text-[10px] font-medium text-faint">
			<Calculator class="size-3.5" strokeWidth={1.8} />
			{tool ?? 'result'}
		</div>
		<CopyButton text={text} subtle />
	</div>
	<pre
		class="mt-3 whitespace-pre-wrap break-words font-mono text-[21px] leading-relaxed text-ink">{text}</pre>
</div>
