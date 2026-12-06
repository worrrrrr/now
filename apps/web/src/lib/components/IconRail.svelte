<script lang="ts">
	import {
		FolderTree,
		MessageSquare,
		PanelRight,
		Terminal,
		Wrench
	} from '@lucide/svelte';

	let {
		sidebarOpen = true,
		inspectorOpen = true,
		onToggleSidebar,
		onToggleInspector,
		onShowTools
	}: {
		sidebarOpen?: boolean;
		inspectorOpen?: boolean;
		onToggleSidebar: () => void;
		onToggleInspector: () => void;
		onShowTools: () => void;
	} = $props();
</script>

<aside
	class="flex w-[64px] shrink-0 flex-col items-center border-r border-line-soft/80 bg-panel/70 py-3 backdrop-blur"
>
	<div
		class="grid size-10 place-items-center rounded-xl bg-gradient-to-br from-mint/90 to-emerald-400 text-[17px] font-black text-canvas shadow-[0_8px_24px_-8px_rgba(110,231,183,.8)]"
		title="now"
	>
		N
	</div>

	<div class="mt-5 flex w-full flex-col items-center gap-1.5">
		<button
			class="group relative grid size-10 place-items-center rounded-xl text-mint transition hover:bg-white/5"
			title="Conversations"
			aria-label="Conversations"
		>
			<span class="absolute left-0 h-5 w-[2px] rounded-r bg-mint"></span>
			<MessageSquare class="size-[19px]" strokeWidth={1.9} />
		</button>
		<button
			class="grid size-10 place-items-center rounded-xl transition {sidebarOpen
				? 'bg-white/[.06] text-ink'
				: 'text-muted hover:bg-white/5 hover:text-ink'}"
			onclick={onToggleSidebar}
			title="Toggle folders"
			aria-label="Toggle folders"
		>
			<FolderTree class="size-[19px]" strokeWidth={1.8} />
		</button>
		<button
			class="grid size-10 place-items-center rounded-xl text-muted transition hover:bg-white/5 hover:text-ink"
			onclick={onShowTools}
			title="Tools"
			aria-label="Tools"
		>
			<Wrench class="size-[18px]" strokeWidth={1.8} />
		</button>
		<button
			class="grid size-10 place-items-center rounded-xl transition {inspectorOpen
				? 'bg-white/[.06] text-ink'
				: 'text-muted hover:bg-white/5 hover:text-ink'}"
			onclick={onToggleInspector}
			title="Toggle inspector"
			aria-label="Toggle inspector"
		>
			<PanelRight class="size-[19px]" strokeWidth={1.8} />
		</button>
	</div>

	<div class="mt-auto flex flex-col items-center gap-3">
		<div class="grid size-9 place-items-center rounded-xl border border-line bg-card/60 text-muted">
			<Terminal class="size-4" strokeWidth={1.8} />
		</div>
		<div class="text-[9px] font-semibold tracking-[0.18em] text-faint">LOCAL</div>
	</div>
</aside>
