<script lang="ts">
	import { Check, Copy } from '@lucide/svelte';

	let { text, subtle = false }: { text: string; subtle?: boolean } = $props();
	let copied = $state(false);

	async function copy() {
		try {
			await navigator.clipboard.writeText(text);
			copied = true;
			setTimeout(() => (copied = false), 1400);
		} catch {
			copied = false;
		}
	}
</script>

<button
	class="focus-ring grid size-8 place-items-center rounded-lg border border-line/80 transition hover:border-mint/40 hover:text-mint {subtle
		? 'bg-transparent text-muted'
		: 'bg-card/70 text-muted'}"
	onclick={copy}
	title={copied ? 'Copied' : 'Copy'}
	aria-label={copied ? 'Copied' : 'Copy'}
>
	{#if copied}
		<Check class="size-3.5 text-mint" strokeWidth={2.2} />
	{:else}
		<Copy class="size-3.5" strokeWidth={1.9} />
	{/if}
</button>
